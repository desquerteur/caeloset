// Inactive client: pure transitions only. No transport, authority or installer.
// route comes from the adapter, never a message body. Milliseconds must come
// from a trusted elapsed clock that includes suspend, not a calendar clock.
function shape(value, fields) {
    return value !== null && typeof value === "object" && !Array.isArray(value)
        && Object.keys(value).length === fields.length
        && fields.every(function (k) { return Object.prototype.hasOwnProperty.call(value, k) })
}

function hex(text, length) {
    return typeof text === "string" && text.length === length && !/[^0-9a-f]/.test(text)
}

function revision(version) {
    if (typeof version !== "string" || version.length > 25) return 0
    const parts = /^0\.1\.0preview\.([1-9][0-9]{0,9})-1$/.exec(version)
    if (!parts || parts[0] !== version || Number(parts[1]) > 4294967295) return 0
    return Number(parts[1])
}

function uniqueName(name) {
    return typeof name === "string" && name.length <= 255 && /^:[0-9]+\.[0-9]+$/.test(name)
        && !/[^0-9.:]/.test(name)
}

// Each request has a new local correlation ID and a new non-reusable client.
// The caller supplies only an independently verified staged offer.
function create(offer, route, started, abandon) {
    if (typeof abandon !== "function") return null
    if (!shape(offer, ["previous", "target", "sha256"]) || !revision(offer.previous)
            || revision(offer.target) <= revision(offer.previous) || !hex(offer.sha256, 64)
            || !route || !route.connection || typeof route.connection !== "object"
            || !uniqueName(route.sender) || !uniqueName(route.owner) || !uniqueName(route.authority)
            || route.sender === route.owner || route.sender === route.authority
            || route.owner === route.authority || !hex(route.request, 32)
            || !Number.isSafeInteger(started) || started < 0) return null

    const expected = Object.freeze({previous: offer.previous, target: offer.target, sha256: offer.sha256})
    const link = Object.freeze({connection: route.connection, sender: route.sender, owner: route.owner,
                                authority: route.authority, request: route.request})
    let state = "ready"
    let last = started
    let plan = null

    let decisionNonce = null

    function stop() {
        if (state === "NotSent" || state === "Uncertain" || state === "SentAwaitingVerification")
            return null
        const pending = state === "authorizing" || state === "review"
        if (state === "confirmationRequested") state = "Uncertain"
        else state = "cancelled"
        plan = null
        if (pending) abandon(link.request)
        return null
    }

    function bound(current) {
        return current && current.connection === link.connection && current.sender === link.sender
            && current.owner === link.owner && current.authority === link.authority
            && current.request === link.request
    }

    function valid(current, now) {
        if (!bound(current) || !Number.isSafeInteger(now)
                || now < last || now - started >= 60000) return false
        last = now
        return true
    }

    function begin(current, now) {
        if (state !== "ready" || !valid(current, now)) return stop()
        state = "authorizing"
        return Object.freeze({kind: "prepare", request: link.request, offer: expected})
    }

    function prepared(current, reply, now) {
        if (state !== "authorizing" || !valid(current, now)
                || !shape(reply, ["kind", "request", "nonce", "name", "arch", "previous",
                                   "target", "sha256", "removals"])
                || reply.kind !== "plan" || reply.request !== link.request || !hex(reply.nonce, 32)
                || reply.name !== "caeloset-preview" || reply.arch !== "x86_64"
                || reply.previous !== expected.previous || reply.target !== expected.target
                || reply.sha256 !== expected.sha256 || reply.removals !== 0) return stop()
        // Never keep a mutable transport object for display or confirmation.
        plan = Object.freeze({request: link.request, nonce: reply.nonce, name: "caeloset-preview",
                              arch: "x86_64", previous: expected.previous, target: expected.target,
                              sha256: expected.sha256, removals: 0})
        state = "review"
        return plan
    }

    function decide(current, shown, explicit, now) {
        if (state !== "review" || !valid(current, now) || explicit !== true
                || !plan || shown !== plan) return stop()
        // Consume before giving control back to the adapter. A lost reply
        // after this boundary is never permission to re-send.
        state = "confirmationRequested"
        decisionNonce = plan.nonce
        plan = null
        return Object.freeze({kind: "confirm", request: link.request, plan: shown})
    }

    // The adapter retains the session after the sheet closes. An accepted
    // decision is never an installation receipt. Unknown delivery is terminal.
    function complete(current, result) {
        if (state !== "confirmationRequested" || !bound(current)
                || !shape(result, ["request", "nonce", "delivery"])
                || result.request !== link.request || result.nonce !== decisionNonce
                || ["NotSent", "Uncertain", "SentAwaitingVerification"].indexOf(result.delivery) < 0)
            return stop()
        state = result.delivery
        return state
    }

    function tick(current, now) {
        if (!valid(current, now)) stop()
        return state
    }

    return Object.freeze({begin: begin, prepared: prepared, decide: decide, tick: tick, complete: complete,
                          cancel: stop, lost: stop, status: function () { return state }})
}
