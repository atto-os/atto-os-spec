# Foundation v1 (proposed)

Headless actor-native RTOS; Atto first, Rust fallback, C++ secondary. Atto language semantics are owned by atto-lang/atto-spec; Volucro tenant contracts by volucro/tenant-spec. No Linux dependency in the guest.

## Deterministic execution contract

A test configuration pins guest binary, initial state, virtual devices, event schema and simulator build. A logical tick is a nonnegative integer, not a physical duration. Events are ordered by (tick, admission sequence); an admission sequence is unique and increasing. Reject past events and exhausted sequence space, rather than wrap. Equal-tick events execute in admission order. Empty queues make no implicit time progress. Replay compares canonical event sequence and terminal state; a mismatch is failure, not an invitation to regenerate inputs.

Production clocks, randomness and I/O are explicit boundary dependencies. Simulated time and physical deadlines are separate evidence classes. Define supported device and scheduling assumptions before claiming replay completeness. No hidden host entropy in deterministic tests.

## Real-time boundary

Hard real-time admission requires explicit execution, period, deadline, blocking and interference bounds and a qualified target. Best-effort work cannot consume reserved capacity. Fail closed for unsupported guarantees. Actor identity is not protection-domain identity. Kernel authority and runtime ownership are distinct.
