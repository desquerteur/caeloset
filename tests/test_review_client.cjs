// Execute the same inactive JavaScript imported by Qt Quick. No live services.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const vm = require("node:vm")
const { test } = require("node:test")

function source(file) {
    return fs.readFileSync(path.join(__dirname, "..", file), "utf8")
}

function load(file, name) {
    return vm.runInNewContext(source(file) + "\n" + name, {}, {filename: file})
}

const create = load("app/qml/ReviewFlow.js", "create")
const mock = load("tests/quick/MockReview.js", "fixture")
const allow = {authorized: true, challenge: false}
const denied = [null, {}, false, {authorized: false, challenge: false},
    {authorized: true, challenge: true}, {authorized: 1, challenge: false},
    {...allow, unexpected: true}]

function start() {
    const bus = mock()
    const flow = create(bus.offer, bus.route, 10, bus.cancel)
    const request = flow.begin(bus.route, 11)
    assert.equal(flow.status(), "authorizing")
    assert.equal(bus.accepted(), 0)
    return {bus, flow, request}
}

function ready() {
    const {bus, flow, request} = start()
    const reply = bus.prepare(request, allow, true)
    const plan = flow.prepared(bus.route, reply, 12)
    assert.equal(flow.status(), "review")
    assert.ok(Object.isFrozen(plan))
    return {bus, flow, reply, plan}
}

test("authorization and an exact prepared plan alone never dispatch", () => {
    const {bus, flow, reply, plan} = ready()
    assert.equal(bus.accepted(), 0)
    assert.equal(bus.hasLock(), true)
    assert.equal(plan.nonce, reply.nonce)
    reply.sha256 = "11".repeat(32)
    assert.equal(plan.sha256, "ab".repeat(32))
    const decision = flow.decide(bus.route, plan, true, 13)
    const result = bus.confirm(decision, allow, 3)
    assert.equal(flow.status(), "confirmationRequested")
    assert.equal(flow.complete(bus.route, result), "SentAwaitingVerification")
    assert.equal(bus.calls.length, 2)
    assert.ok(bus.calls.every(call => call.subject === bus.route.sender))
    assert.equal(flow.decide(bus.route, plan, true, 14), null)
    assert.equal(bus.confirm(decision, allow, 4), null)
    assert.equal(bus.accepted(), 1)
    assert.equal(flow.status(), "SentAwaitingVerification")
})

test("missing, ambiguous or denied authority at either boundary", () => {
    for (const result of denied) {
        const {bus, flow, request} = start()
        assert.equal(flow.prepared(bus.route, bus.prepare(request, result, true), 12), null)
        assert.equal(flow.status(), "cancelled")
        const b = ready()
        const response = b.bus.confirm(b.flow.decide(b.bus.route, b.plan, true, 13), result, 3)
        assert.equal(b.flow.complete(b.bus.route, response), "NotSent")
        assert.equal(b.flow.status(), "NotSent")
        assert.equal(b.bus.accepted(), 0)
        assert.equal(b.bus.hasLock(), false)
    }
})

test("unverified input cannot be approved by a grant", () => {
    const {bus, flow, request} = start()
    assert.equal(flow.prepared(bus.route, bus.prepare(request, allow, false), 12), null)
    assert.equal(bus.accepted(), 0)
})

test("malformed offers never start", () => {
    const b = mock()
    for (const bad of [null, {}, {...b.offer, target: b.offer.previous},
        {...b.offer, previous: "0.1.0preview.01-1"}, {...b.offer, target: "0.1.0preview.4294967296-1"},
        {...b.offer, sha256: b.offer.sha256.toUpperCase()}, {...b.offer, unsigned: true}])
        assert.equal(create(bad, b.route, 0, b.cancel), null)
})

test("reject malformed or expanded plan and unexpected replies", () => {
    for (const patch of [{request: "11".repeat(16)}, {nonce: "x"}, {name: "other"},
        {arch: "any"}, {previous: "different"}, {target: "0.1.0preview.3-1"},
        {removals: 1}, {removals: false}, {sha256: "01".repeat(32)}, {kind: "ok"},
        {authorized: true}, {add: ["other"]}, {sender: ":1.31"}, null]) {
        const {bus, flow, request} = start()
        const reply = bus.prepare(request, allow, true)
        assert.equal(flow.prepared(bus.route, patch && {...reply, ...patch}, 12), null)
        assert.equal(bus.hasLock(), false)
        assert.equal(flow.prepared(bus.route, reply, 13), null)
    }
})

test("caller, service, authority, connection and request are pinned", () => {
    for (const key of ["sender", "owner", "authority", "connection", "request"]) {
        for (const step of ["reply", "confirm", "broker"]) {
            const {bus, flow, request} = start()
            const reply = bus.prepare(request, allow, true)
            const change = () => { bus.route[key] = key === "connection" ? {} : ":1.55" }
            if (step === "reply") change()
            const view = flow.prepared(bus.route, reply, 12)
            if (step === "confirm") change()
            const decision = flow.decide(bus.route, view, true, 13)
            if (step === "broker") change()
            else assert.equal(decision, null)
            assert.equal(bus.confirm(decision, allow, 3), null)
            assert.equal(bus.accepted(), 0)
        }
    }
})

test("missing action, copied plan or stale consent cancels the prepared handle", () => {
    for (const [yes, now, copy] of [[false, 13], [1, 13], [null, 13], [true, 60010],
        [true, 11], [true, NaN], [true, 13, true]]) {
        const {bus, flow, plan} = ready()
        assert.equal(flow.decide(bus.route, copy ? {...plan} : plan, yes, now), null)
        assert.equal(flow.status(), "cancelled")
        assert.equal(bus.hasLock(), false)
    }
})

test("timeout, cancellation, repeated plan or service loss before dispatch invalidates the plan", () => {
    for (const how of ["cancel", "lost", "tick", "duplicate"]) {
        const {bus, flow, plan, reply} = ready()
        if (how === "tick") flow.tick(bus.route, 60010)
        else if (how === "duplicate") flow.prepared(bus.route, reply, 13)
        else flow[how]()
        assert.equal(flow.decide(bus.route, plan, true, 14), null)
        assert.equal(bus.hasLock(), false)
        assert.equal(bus.accepted(), 0)
    }
})

test("loss after decision requires reconciliation rather than automatic retry", () => {
    const {bus, flow, plan} = ready()
    const decision = flow.decide(bus.route, plan, true, 13)
    assert.equal(bus.confirm(decision, allow, 3).delivery, "SentAwaitingVerification")
    flow.lost()
    flow.cancel()
    assert.equal(flow.status(), "Uncertain")
    assert.equal(flow.begin(bus.route, 20), null)
    assert.equal(bus.accepted(), 1)
})

test("no inclusion in app, preview freezer or production helper", () => {
    for (const file of ["app/build.rs", "app/qml/main.qml", "tools/prepare_preview.py",
        "helper/src/main.rs", "helper/policy/io.github.desquerteur.caeloset.policy"])
        assert.doesNotMatch(source(file), /ReviewFlow|ReviewSheet|MockReview|mock\.preview\.transaction/)
})

test("successive transactions cannot consume each other's delayed replies or confirmations", () => {
    const first = ready()
    const old = first.flow.decide(first.bus.route, first.plan, true, 13)
    const second = start()
    const current = second.bus.prepare(second.request, allow, true)
    assert.notEqual(current.request, first.reply.request)
    assert.notEqual(current.nonce, first.reply.nonce)
    assert.equal(second.flow.prepared(second.bus.route, first.reply, 14), null)
    assert.equal(second.bus.releases(), 1)
    const third = ready()
    assert.equal(third.bus.confirm(old, allow, 4), null)
    assert.equal(third.bus.accepted(), 0)
    assert.equal(third.bus.releases(), 1)
})

test("outcomes bind the original request, nonce and transport even after the sheet closes", () => {
    for (const patch of [null, {delivery: "success"}, {delivery: "Uncertain"},
                         {nonce: "42".repeat(16)}, {request: "11".repeat(16)}, {extra: true}]) {
        const {bus, flow, plan} = ready()
        const message = flow.decide(bus.route, plan, true, 15)
        const reply = bus.confirm(message, allow, 5)
        flow.complete(bus.route, patch && {...reply, ...patch})
        assert.equal(flow.status(), "Uncertain")
        assert.equal(flow.complete(bus.route, reply), null)
        assert.equal(flow.status(), "Uncertain")
    }
    const {bus, flow, plan} = ready()
    const message = flow.decide(bus.route, plan, true, 15)
    const reply = bus.confirm(message, allow, 5)
    flow.complete({...bus.route, owner: ":1.91"}, reply)
    assert.equal(flow.status(), "Uncertain")
})

test("authority timeout or owner loss during preparation cannot be revived", () => {
    const {bus, flow, request} = start()
    const late = bus.prepare(request, allow, true)
    flow.lost()
    assert.equal(flow.prepared(bus.route, late, 13), null)
    assert.equal(flow.status(), "cancelled")
    assert.equal(bus.releases(), 1)
    assert.equal(bus.accepted(), 0)
})

test("broker freezes its own independent offer and consumes the lock only once", () => {
    const bus = mock()
    bus.offer.sha256 = "11".repeat(32)
    const flow = create(bus.offer, bus.route, 10, bus.cancel)
    assert.equal(bus.prepare(flow.begin(bus.route, 10), allow, true), null)
    assert.equal(bus.hasLock(), false)
    const b = ready()
    b.flow.cancel()
    b.flow.lost()
    b.flow.tick(b.bus.route, 70000)
    assert.equal(b.bus.releases(), 1)
})
