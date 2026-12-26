#include "pulse.h"
#include <pulse/pulseaudio.h>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QString>
#include <chrono>
#include <cstdlib>
#include <string>
#include <thread>

namespace {
using Clock = std::chrono::steady_clock;

QString label(const char *text) {
    return text ? QString::fromUtf8(text).simplified().left(160) : QString();
}

int percent(const pa_cvolume &volume) {
    if (!pa_cvolume_valid(&volume))
        return -1;
    return static_cast<int>((pa_cvolume_max(&volume) * 100ULL + PA_VOLUME_NORM / 2) / PA_VOLUME_NORM);
}

struct Inventory {
    pa_mainloop *loop = pa_mainloop_new();
    pa_context *context = loop ? pa_context_new(pa_mainloop_get_api(loop), "CaeloSet") : nullptr;
    Clock::time_point deadline = Clock::now() + std::chrono::seconds(3);
    QJsonArray outputs, inputs, streams;
    QByteArray outputName, inputName;
    bool complete = false;

    Inventory() = default;
    Inventory(const Inventory &) = delete;
    Inventory &operator=(const Inventory &) = delete;
    ~Inventory() {
        if (context) {
            pa_context_disconnect(context);
            pa_context_unref(context);
        }
        if (loop)
            pa_mainloop_free(loop);
    }

    bool step() {
        if (Clock::now() >= deadline || pa_mainloop_iterate(loop, 0, nullptr) < 0)
            return false;
        if (!PA_CONTEXT_IS_GOOD(pa_context_get_state(context)))
            return false;
        std::this_thread::sleep_for(std::chrono::milliseconds(2));
        return true;
    }

    bool finish(pa_operation *operation) {
        if (!operation)
            return false;
        while (pa_operation_get_state(operation) == PA_OPERATION_RUNNING) {
            if (!step()) {
                pa_operation_cancel(operation);
                break;
            }
        }
        bool ok = complete && pa_operation_get_state(operation) == PA_OPERATION_DONE;
        pa_operation_unref(operation);
        complete = false;
        return ok;
    }

    static void server(pa_context *, const pa_server_info *info, void *data) {
        auto &self = *static_cast<Inventory *>(data);
        if (!info)
            return;
        self.outputName = info->default_sink_name;
        self.inputName = info->default_source_name;
        self.complete = true;
    }

    static void sink(pa_context *, const pa_sink_info *info, int end, void *data) {
        auto &self = *static_cast<Inventory *>(data);
        if (end || !info) { self.complete = end > 0; return; }
        self.outputs.append(QJsonObject{
            {"label", label(info->description ? info->description : info->name)},
            {"primary", info->name && self.outputName == info->name},
            {"level", percent(info->volume)}, {"muted", bool(info->mute)}});
    }

    static void source(pa_context *, const pa_source_info *info, int end, void *data) {
        auto &self = *static_cast<Inventory *>(data);
        if (end || !info) { self.complete = end > 0; return; }
        if (info->monitor_of_sink != PA_INVALID_INDEX)
            return;
        self.inputs.append(QJsonObject{
            {"label", label(info->description ? info->description : info->name)},
            {"primary", info->name && self.inputName == info->name},
            {"level", percent(info->volume)}, {"muted", bool(info->mute)}});
    }

    static void playback(pa_context *, const pa_sink_input_info *info, int end, void *data) {
        auto &self = *static_cast<Inventory *>(data);
        if (end || !info) { self.complete = end > 0; return; }
        // Do not export media titles, process metadata or arbitrary property dictionaries.
        const char *app = info->proplist
            ? pa_proplist_gets(info->proplist, PA_PROP_APPLICATION_NAME) : nullptr;
        self.streams.append(QJsonObject{
            {"label", label(app)}, {"paused", bool(info->corked)},
            {"level", info->has_volume ? percent(info->volume) : -1},
            {"muted", bool(info->mute)}});
    }

    bool collect() {
        const char *runtime = std::getenv("XDG_RUNTIME_DIR");
        if (!context || !runtime || runtime[0] != '/')
            return false;
        const std::string socket = std::string("unix:") + runtime + "/pulse/native";
        if (socket.find_first_of(" \t\r\n") != std::string::npos)
            return false;
        if (pa_context_connect(context, socket.c_str(), PA_CONTEXT_NOAUTOSPAWN, nullptr) < 0)
            return false;
        while (pa_context_get_state(context) != PA_CONTEXT_READY)
            if (!step())
                return false;
        return finish(pa_context_get_server_info(context, server, this))
            && finish(pa_context_get_sink_info_list(context, sink, this))
            && finish(pa_context_get_source_info_list(context, source, this))
            && finish(pa_context_get_sink_input_info_list(context, playback, this));
    }
};
} // namespace

rust::String pulse_snapshot() noexcept {
    Inventory inventory;
    if (!inventory.collect())
        return rust::String("{}");
    const QJsonObject result{{"outputs", inventory.outputs}, {"inputs", inventory.inputs},
                             {"streams", inventory.streams}, {"ready", true}};
    return rust::String(QJsonDocument(result).toJson(QJsonDocument::Compact).toStdString());
}
