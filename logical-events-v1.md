# AttoOS logical events v1 (proposed)

This host integration schedules a new task for a trusted domain. It does not resume an existing continuation or execute an Atto binary. Language semantics remain with AttoLang and tenant authority with Volucro.

## One timeline per trusted dispatcher

1. Bind one fresh queue and delivery cursor to one VM session. A trusted host supplies live domain handles. Never accept an ordinal, domain or clock from a guest as authority. Use synchronous delivery. After a reset discard all previous in-flight events before starting a new session. This protocol supplies no durable deduplication or authentication.
2. Start at logical tick zero. Admit into a fixed pending capacity N. Reject a past tick, a full queue or exhausted sequence space in that order without changing state. Successful admissions receive contiguous u64 sequences starting at zero. Reserve u64::MAX for exhaustion.
3. Pop the minimum (tick, sequence), advancing the clock to tick. Empty dispatch leaves time unchanged. Assign a separate contiguous u64 dispatch ordinal starting at zero. A later tick can have a smaller admission sequence.
4. The VM checks the next ordinal, a strictly increasing key and a non-reserved sequence before calling spawn_task. Invalid order consumes nothing. Stop replay on an ordering error. A valid delivery consumes its ordinal even if a retired domain or quota prevents spawning. Record the denial and continue. The host owns sequencing and uniqueness across ticks.
5. Keep ordinary VM tenant fairness, accounting and completion. Logical delivery order specifies enqueue attempts. Worker execution can interleave tenants. Bound pending events separately from task quotas. The global queue has no per-tenant reservation.

## Acceptance

Pin both implementations, capacity, initial tenant policies, domain aliases, actions and poll/completion schedule. Compare ordinal, tick, sequence, domain alias, outcome, poll order and final accounting. Never regenerate expectations on mismatch.

The reference trace admits A at 9, A at 4, A at 4 and B at 4 with capacity four and two tasks per tenant. Deliver sequences 1, 2, 3, 0. Deny the final A on quota. Poll and complete A, B, A. Both active counts end at zero.

Evidence covers deterministic host scheduling. Physical deadlines, kernel isolation, hardware replay and crash recovery require separate qualification.
