// SPDX-License-Identifier: MIT
// Original source only. The standalone linked executable is GPL-2.0-or-later.
#define _GNU_SOURCE
#include <alpm.h>
#include <pacutils.h>
#include <fcntl.h>
#include <poll.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/random.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#define CHANNEL 3
#define NAME "caeloset-preview"
#define RING "/etc/caeloset/preview/alpm"
#define LIMIT 256

struct offer {
    uint32_t from, to;
    char digest[65], oldver[32], newver[32], file[160];
};

static bool equal(const char *a, const char *b) {
    return a && b && strcmp(a, b) == 0;
}

// Deadlines include suspend. Any interruption, disconnect or pipelining cancels.
static int64_t now_ms(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_BOOTTIME, &t)) return -1;
    return (int64_t)t.tv_sec * 1000 + t.tv_nsec / 1000000;
}

static bool quiet(void) {
    struct pollfd fd = {CHANNEL, POLLIN | POLLRDHUP, 0};
    return poll(&fd, 1, 0) == 0;
}

static bool line(char out[LIMIT], int64_t deadline) {
    for (size_t n = 0; n < LIMIT - 1; n++) {
        struct pollfd fd = {CHANNEL, POLLIN | POLLRDHUP, 0};
        int64_t t = now_ms();
        if (t < 0 || t >= deadline || poll(&fd, 1, (int)(deadline - t)) != 1
                || fd.revents != POLLIN
                || recv(CHANNEL, out + n, 1, MSG_DONTWAIT) != 1) return false;
        if (out[n] == '\n') {
            out[n] = 0;
            return quiet();
        }
        if (out[n] < ' ' || out[n] > '~') return false;
    }
    return false;
}

static bool setup(void) {
    struct ucred peer;
    socklen_t len = sizeof peer;
    int type;
    socklen_t size = sizeof type;
    struct stat cwd, ring;
    return getuid() == 0 && geteuid() == 0
        && getsockopt(CHANNEL, SOL_SOCKET, SO_TYPE, &type, &size) == 0
        && type == SOCK_STREAM && getsockopt(CHANNEL, SOL_SOCKET, SO_PEERCRED, &peer, &len) == 0
        && len == sizeof peer && peer.uid == 0 && peer.pid > 1 && peer.pid == getppid()
        && fcntl(CHANNEL, F_SETFD, FD_CLOEXEC) == 0
        && !stat(".", &cwd) && cwd.st_uid == 0 && (cwd.st_mode & 0777) == 0700
        && !lstat(RING, &ring) && S_ISDIR(ring.st_mode) && ring.st_uid == 0
        && (ring.st_mode & 0777) == 0700
        && !clearenv() && !setenv("PATH", "/usr/bin", 1) && !setenv("LC_ALL", "C", 1);
}

static bool revision(const char *s, uint32_t *v) {
    if (!s || *s == '0' || !*s || strlen(s) > 10 || strspn(s, "0123456789") != strlen(s))
        return false;
    unsigned long n = strtoul(s, NULL, 10);
    if (!n || n > UINT32_MAX) return false; // x86_64
    *v = (uint32_t)n;
    return true;
}

static bool parse(char *s, struct offer *o) {
    if (!equal(strsep(&s, " "), "PREPARE1") || !revision(strsep(&s, " "), &o->from)
            || !revision(strsep(&s, " "), &o->to) || o->to <= o->from
            || !s || strlen(s) != 64 || strspn(s, "0123456789abcdef") != 64) return false;
    memcpy(o->digest, s, 65);
    snprintf(o->oldver, sizeof o->oldver, "0.1.0preview.%u-1", o->from);
    snprintf(o->newver, sizeof o->newver, "0.1.0preview.%u-1", o->to);
    char dir[64];
    if (!getcwd(dir, sizeof dir) || strncmp(dir, "/tmp/caeloset-", 14)
            || strlen(dir + 14) != 32 || strspn(dir + 14, "0123456789abcdef") != 32)
        return false;
    int n = snprintf(o->file, sizeof o->file, "%s/" NAME "-%s-x86_64.pkg.tar.zst", dir, o->newver);
    if (n <= 0 || (size_t)n >= sizeof o->file || chdir("/")) return false;
    return true;
}

static bool owned_file(const char *path, off_t max) {
    struct stat info;
    return !lstat(path, &info) && S_ISREG(info.st_mode) && info.st_uid == 0
        && info.st_nlink == 1 && !(info.st_mode & 0022)
        && info.st_size > 0 && info.st_size <= max;
}

static bool intact(const struct offer *o) {
    char sig[168];
    snprintf(sig, sizeof sig, "%s.sig", o->file);
    if (!owned_file(o->file, 268435456) || !owned_file(sig, 8192)) return false;
    char *hash = alpm_compute_sha256sum(o->file);
    bool ok = equal(hash, o->digest);
    free(hash);
    return ok;
}

static void reject(void *ctx, alpm_question_t *q) {
    *(bool *)ctx = true;
    q->any.answer = q->type == ALPM_QUESTION_SELECT_PROVIDER ? -1 : 0;
}

// Read the system configuration, including its includes. Only support the local
// database: no sync repositories, dependency downloads or implicit imports.
static bool read_policy(pu_config_t *cfg) {
    pu_config_reader_t *r = pu_config_reader_new(cfg, "/etc/pacman.conf");
    if (!r) return false;
    bool ok = true;
    while (pu_config_reader_next(r) != -1) {
        if (r->status != PU_CONFIG_READER_STATUS_OK) {
            ok = false;
            break;
        }
    }
    ok = ok && r->eof && !r->error;
    pu_config_reader_free(r);
    return ok && pu_config_resolve(cfg) == 0 && equal(cfg->rootdir, "/")
        && (equal(cfg->dbpath, "/var/lib/pacman/") || equal(cfg->dbpath, "/var/lib/pacman"))
        && cfg->architectures && cfg->logfile && cfg->hookdirs
        && !cfg->noextract && !cfg->noupgrade;
}

static bool configure(alpm_handle_t *h, pu_config_t *cfg, bool *asked) {
    for (alpm_list_t *p = cfg->hookdirs; p; p = p->next)
        if (alpm_option_add_hookdir(h, p->data)) return false;
    return !alpm_option_set_questioncb(h, reject, asked)
        && !alpm_option_set_logfile(h, cfg->logfile)
        && !alpm_option_set_usesyslog(h, cfg->usesyslog == PU_CONFIG_BOOL_TRUE)
        && !alpm_option_set_checkspace(h, 1)
        && !alpm_option_set_architectures(h, cfg->architectures)
        && !alpm_option_set_ignorepkgs(h, cfg->ignorepkgs)
        && !alpm_option_set_ignoregroups(h, cfg->ignoregroups)
        && !alpm_option_set_cachedirs(h, cfg->cachedirs)
        && !alpm_option_set_default_siglevel(h, cfg->siglevel)
        && !alpm_option_set_gpgdir(h, RING)
        && !alpm_option_set_local_file_siglevel(h, ALPM_SIG_PACKAGE);
}

static bool identity(alpm_pkg_t *p, const char *version, alpm_pkgfrom_t origin) {
    return p && alpm_pkg_get_origin(p) == origin && equal(alpm_pkg_get_name(p), NAME)
        && equal(alpm_pkg_get_arch(p), "x86_64") && equal(alpm_pkg_get_version(p), version)
        && alpm_pkg_has_scriptlet(p) == 0;
}

static bool exact(alpm_handle_t *h, alpm_pkg_t *input, const struct offer *o) {
    alpm_list_t *add = alpm_trans_get_add(h);
    alpm_db_t *db = alpm_get_localdb(h);
    alpm_pkg_t *old = db ? alpm_db_get_pkg(db, NAME) : NULL;
    return alpm_trans_get_flags(h) == 0 && add && !add->next && add->data == input
        && !alpm_trans_get_remove(h)
        && identity(old, o->oldver, ALPM_PKG_FROM_LOCALDB)
        && identity(input, o->newver, ALPM_PKG_FROM_FILE)
        && !alpm_pkg_get_replaces(input) && !alpm_pkg_get_provides(input)
        && !alpm_pkg_should_ignore(h, input) && !alpm_pkg_should_ignore(h, old)
        && alpm_pkg_vercmp(o->oldver, o->newver) < 0 && intact(o);
}

static bool consent(const struct offer *o, int64_t deadline) {
    unsigned char random[16];
    if (getrandom(random, sizeof random, 0) != (ssize_t)sizeof random) return false;
    char nonce[33], plan[LIMIT], reply[LIMIT], expected[LIMIT];
    for (size_t i = 0; i < sizeof random; i++)
        snprintf(nonce + 2*i, 3, "%02x", (unsigned)random[i]);
    int n = snprintf(plan, sizeof plan, "PLAN1 %s " NAME " x86_64 %s %s %s 0\n",
                     nonce, o->oldver, o->newver, o->digest);
    if (n <= 0 || n >= LIMIT-3 || !quiet()
            || send(CHANNEL, plan, n, MSG_NOSIGNAL | MSG_DONTWAIT) != n) return false;
    plan[n-1] = 0;
    memcpy(expected, "COMMIT1 ", 8);
    memcpy(expected + 8, plan + 6, (size_t)n - 6); // includes the terminator
    return line(reply, deadline) && equal(reply, expected);
}

// The lock is acquired before any local DB lookup and retained across consent.
static bool lock_matches(int fd) {
    struct stat held, path;
    return !fstat(fd, &held) && S_ISREG(held.st_mode) && held.st_uid == 0
        && !lstat("/var/lib/pacman/db.lck", &path)
        && held.st_dev == path.st_dev && held.st_ino == path.st_ino;
}

static bool transact(alpm_handle_t *h, const struct offer *o, const bool *asked, int lock) {
    alpm_pkg_t *pkg = NULL;
    alpm_list_t *errors = NULL;
    if (!lock_matches(lock) || !intact(o) || alpm_pkg_load(h, o->file, 1, ALPM_SIG_PACKAGE, &pkg)) return false;
    if (*asked || !identity(pkg, o->newver, ALPM_PKG_FROM_FILE)
            || alpm_add_pkg(h, pkg)) {
        alpm_pkg_free(pkg);
        return false;
    }
    // libalpm now owns pkg. This one-shot process exits on any prepare error.
    if (*asked || alpm_trans_prepare(h, &errors) || *asked || !exact(h, pkg, o) || !lock_matches(lock)) return false;
    int64_t start = now_ms();
    if (start < 0 || !consent(o, start + 60000) || !exact(h, pkg, o) || *asked) return false;
    int64_t end = now_ms();
    if (end < start || end >= start + 60000 || !lock_matches(lock) || !quiet()) return false;
    return !alpm_trans_commit(h, &errors) && !*asked;
}

int main(int argc, char **argv) {
    (void)argv;
    umask(0022); // do not mask permissions of package files installed by libalpm
    if (argc != 1 || !setup()) return 1;
    struct offer o;
    char request[LIMIT];
    int64_t start = now_ms();
    if (start < 0 || !line(request, start + 5000) || !parse(request, &o)) return 1;
    pu_config_t *cfg = pu_config_new();
    if (!cfg) return 1;
    bool asked = false, ok = false;
    alpm_handle_t *h = read_policy(cfg) ? alpm_initialize("/", cfg->dbpath, NULL) : NULL;
    if (h) {
        if (configure(h, cfg, &asked) && !alpm_trans_init(h, 0)) {
            int lock = open("/var/lib/pacman/db.lck", O_PATH | O_NOFOLLOW | O_CLOEXEC);
            if (lock >= 0) {
                ok = transact(h, &o, &asked, lock);
                close(lock);
            }
            if (alpm_trans_release(h)) ok = false;
        }
        if (alpm_release(h)) ok = false;
    }
    pu_config_free(cfg);
    return ok ? 0 : 1;
}
