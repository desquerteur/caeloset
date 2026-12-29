// Standalone restart model. Run directly with node tests/test_restart_recovery.cjs.
// No application imports, persistent storage, IPC, or package operations.
const assert = require("node:assert/strict")
const {test} = require("node:test")

const phases = ["prepared", "handoff", "committed"]
const identity = {id: "transaction-B", plan: "plan-B"}
const encode = JSON.stringify

// Two independently serialized snapshots stand in for retained evidence.
// The fixture can dispatch; the recovery observer receives only a status channel.
function scenario(stop) {
    const disk = {}
    const calls = []
    function dispatch() { calls.push("dispatch") }
    for (const phase of phases) {
        const seq = phases.indexOf(phase) + 1
        disk.journal = encode({...identity, phase, seq})
        disk.ticket = encode({...identity, checkpoint: seq})
        if (phase === "handoff") dispatch()
        if (phase === "committed") calls.push("commit")
        if (phase === stop) break
    }

    let app, helper, generation = 0
    function restart(component) {
        // Only the crashed side loses its in-memory state. Rebinding the
        // channel invalidates any outstanding request on the surviving side.
        if (!app || component === "app") app = observer(disk.ticket)
        if (!helper || component === "helper") helper = statusService(disk.journal)
        app.bind(++generation, request => {
            calls.push("status")
            return helper(request)
        })
    }
    restart("both")
    return {disk, calls, restart, get app() { return app }}
}

function expectOnlyStatus(t, state) {
    assert.deepEqual(t.app.view(), {state, actions: ["checkStatus"]})
}

for (const component of ["app", "helper"]) {
    for (const phase of phases) {
        test(component + " crash at " + phase + " never resumes a write", () => {
            const t = scenario(phase)
            const delayed = t.app.checkStatus()
            const before = t.calls.slice()
            t.restart(component)
            assert.deepEqual(t.calls, before)
            expectOnlyStatus(t, "unknown")
            const fresh = t.app.checkStatus()
            assert.equal(t.app.receive(delayed), false)
            expectOnlyStatus(t, "unknown")
            assert.equal(t.app.receive(fresh), true)
            expectOnlyStatus(t, "open")
            assert.equal(t.app.receive(fresh), false)
            for (let i = 0; i < 10; i++) {
                assert.equal(t.app.receive(t.app.checkStatus()), true)
                expectOnlyStatus(t, "open")
            }
            assert.deepEqual(t.calls.slice(before.length), Array(11).fill("status"))
            assert.equal(t.calls.filter(c => c === "dispatch").length, phase === "prepared" ? 0 : 1)
            assert.equal(t.calls.filter(c => c === "commit").length, phase === "committed" ? 1 : 0)
        })
    }
}

test("obsolete request in the same session cannot answer a newer query", () => {
    const t = scenario("handoff")
    const first = t.app.checkStatus()
    const second = t.app.checkStatus()
    assert.equal(t.app.receive(first), false)
    expectOnlyStatus(t, "unknown")
    assert.equal(t.app.receive(second), true)
    assert.equal(t.app.receive(first), false)
    expectOnlyStatus(t, "open")
})

test("wrong identity, sequence regression and unsupported conclusions are rejected", () => {
    const t = scenario("committed")
    assert.equal(t.app.receive(t.app.checkStatus()), true)
    for (const change of [{id: "transaction-A"}, {plan: "plan-A"}, {seq: 2, phase: "handoff"},
        {seq: "3"}, {seq: 0}, {phase: "installed"}, {phase: "cancelled"}, {retry: true}]) {
        const reply = t.app.checkStatus()
        assert.equal(t.app.receive({...reply, ...change}), false)
        expectOnlyStatus(t, "unknown")
    }
    assert.equal(t.app.receive(t.app.checkStatus()), true)
    expectOnlyStatus(t, "open")
})

for (const field of ["ticket", "journal"]) {
    test("missing, truncated or inconsistent " + field + " is not permission to retry", () => {
        const inconsistent = field === "ticket" ? [
            {...identity, checkpoint: -1}, {...identity, checkpoint: 2},
            {...identity, id: "transaction-A", checkpoint: 3}
        ] : [
            {...identity, seq: 1, phase: "prepared"}, {...identity, seq: 3, phase: "handoff"},
            {...identity, id: "transaction-A", seq: 3, phase: "committed"}
        ]
        for (const value of [undefined, "{", "null", "[]", "{}", ...inconsistent.map(v => encode(v))]) {
            const t = scenario("committed")
            const prior = t.app.checkStatus()
            t.disk[field] = value
            t.restart(field === "ticket" ? "app" : "helper")
            assert.equal(t.app.receive(prior), false)
            for (let i = 0; i < 3; i++) {
                assert.equal(t.app.receive(t.app.checkStatus()), false)
                expectOnlyStatus(t, "unknown")
            }
            assert.deepEqual(t.calls.filter(c => c !== "status"), ["dispatch", "commit"])
        }
    })
}

test("losing both snapshots across successive crashes never creates a new transaction", () => {
    const t = scenario("handoff")
    delete t.disk.ticket
    delete t.disk.journal
    t.restart("helper")
    t.restart("app")
    assert.equal(t.app.receive(t.app.checkStatus()), false)
    expectOnlyStatus(t, "unknown")
    assert.deepEqual(t.calls, ["dispatch"])
})

test("lost response after an open status cannot preserve the old conclusion", () => {
    const t = scenario("prepared")
    assert.equal(t.app.receive(t.app.checkStatus()), true)
    const lost = t.app.checkStatus()
    assert.equal(t.app.receive(null), false)
    expectOnlyStatus(t, "unknown")
    assert.equal(t.app.receive(lost), false)
    expectOnlyStatus(t, "unknown")
    const next = t.app.checkStatus()
    assert.equal(t.app.receive(lost), false)
    assert.equal(t.app.receive(next), true)
    assert.deepEqual(t.calls, ["status", "status", "status"])
})

// A toy protocol, not a persistence or authentication design. The harness
// supplies a fresh channel generation on every reconnect. Matching records
// cannot prove freshness if both snapshots roll back together.
function fields(value, keys) {
    return value !== null && typeof value === "object" && !Array.isArray(value)
        && Object.keys(value).length === keys.length && keys.every(k => Object.hasOwn(value, k))
}

function decode(raw) {
    try { return JSON.parse(raw) } catch { return null }
}

function validIdentity(value) {
    return typeof value.id === "string" && value.id.length > 0
        && typeof value.plan === "string" && value.plan.length > 0
}

function validSequence(seq) {
    return Number.isSafeInteger(seq) && seq >= 1 && seq <= phases.length
}

function statusService(raw) {
    const record = decode(raw)
    return request => {
        if (!fields(record, ["id", "plan", "phase", "seq"]) || !validIdentity(record)
            || record.id !== request.id || record.plan !== request.plan
            || !validSequence(record.seq) || phases[record.seq - 1] !== record.phase) return null
        return {...record, generation: request.generation, query: request.query}
    }
}

function observer(raw) {
    const ticket = decode(raw)
    let generation, read, pending
    let query = 0
    let state = "unknown"

    function bind(channel, status) {
        generation = channel
        query = 0
        read = status
        pending = null
        state = "unknown"
    }

    function checkStatus() {
        state = "unknown"
        pending = null
        if (!fields(ticket, ["id", "plan", "checkpoint"]) || !validIdentity(ticket)
            || !validSequence(ticket.checkpoint)) return null
        pending = ++query
        return read({id: ticket.id, plan: ticket.plan, generation, query: pending})
    }

    function receive(reply) {
        // null represents the current query's terminal timeout or missing
        // evidence, not an uncorrelated notification from a prior channel.
        if (reply === null) {
            pending = null
            return false
        }
        if (pending === null || !fields(reply, ["id", "plan", "phase", "seq", "generation", "query"])
            || reply.generation !== generation || reply.query !== pending) return false
        pending = null
        // Disagreement in either direction requires independent reconciliation.
        if (reply.id !== ticket.id || reply.plan !== ticket.plan
            || reply.seq !== ticket.checkpoint || phases[reply.seq - 1] !== reply.phase) return false
        // Even a commit record is not an independent installation receipt.
        state = "open"
        return true
    }

    return {bind, checkStatus, receive, view: () => ({state, actions: ["checkStatus"]})}
}
