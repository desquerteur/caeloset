// In-memory only. Neither a real bus nor a test mode in the application.
let sequence = 0

function fixture() {
    sequence++
    const serial = sequence.toString(16).padStart(30, "0")
    const route = {connection: {}, sender: ":1.31", owner: ":1.32", authority: ":1.33",
                   request: "15" + serial}
    const offer = {previous: "0.1.0preview.1-1", target: "0.1.0preview.2-1",
                   sha256: "ab".repeat(32)}
    const expected = Object.freeze(Object.assign({}, offer))
    let released = 0
    const binding = {connection: route.connection, sender: route.sender, owner: route.owner,
                     authority: route.authority, request: route.request}
    const calls = []
    let locked = null
    let used = false
    let live = true
    let accepted = 0

    function sameLink() {
        return live && Object.keys(binding).every(function (key) { return route[key] === binding[key] })
    }

    // Only the fake broker consults the fake authority. Neither a reply body
    // nor client UI state can grant permission. No grant survives a request.
    function granted(result) {
        calls.push({subject: route.sender, action: "mock.preview.transaction",
                    request: route.request, authority: route.authority})
        return !!result && Object.keys(result).length === 2
            && result.authorized === true && result.challenge === false
    }

    function cancel() {
        if (locked) released++
        live = false
        locked = null
        return null
    }

    function prepare(message, result, verified) {
        if (used || !sameLink() || !message || message.kind !== "prepare"
                || message.request !== binding.request || !granted(result) || verified !== true
                || !message.offer || message.offer.previous !== expected.previous
                || message.offer.target !== expected.target || message.offer.sha256 !== expected.sha256)
            return cancel()
        used = true
        locked = Object.freeze({request: binding.request, nonce: "42" + serial,
            name: "caeloset-preview", arch: "x86_64", removals: 0,
            previous: expected.previous, target: expected.target, sha256: expected.sha256})
        return Object.assign({kind: "plan"}, locked)
    }

    function confirm(message, result, elapsed) {
        const original = locked
        if (original) released++
        locked = null
        if (!original || !sameLink() || !message || message.kind !== "confirm"
                || message.request !== binding.request || !message.plan
                || Object.keys(message.plan).length !== Object.keys(original).length
                || !Object.keys(original).every(function (key) {
                    return original[key] === message.plan[key]
                }) || !Number.isSafeInteger(elapsed) || elapsed < 0 || elapsed >= 60000) return cancel()
        live = false
        const ok = granted(result)
        if (ok) accepted++
        return {request: binding.request, nonce: original.nonce,
                delivery: ok ? "SentAwaitingVerification" : "NotSent"}
    }

    return {route: route, offer: offer, calls: calls, prepare: prepare, confirm: confirm,
            cancel: cancel, accepted: function () { return accepted },
            releases: function () { return released }, hasLock: function () { return locked !== null }}
}
