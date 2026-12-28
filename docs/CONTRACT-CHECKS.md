# Contract checks

## Purpose

`spec/foundation-v1.md` states the deterministic execution contract in
prose. The `attos-spec` crate encodes the checkable parts of that prose as
data and as a validator, so downstream tools (CI gates, conformance
reports, the simulator and replay crates) can validate traces against the
same rules instead of re-interpreting the document.

## What is encoded

- **Rule catalogue** (`contract.rs`): `EVENT_ORDER_RULES` — one
  `ContractRule { id, text }` per normative sentence (EO-1 … EO-7), plus
  `EVIDENCE_CLASSES` (host-only, bounded-model, qemu-guest,
  physical-hardware). The prose document remains the authority; the data
  mirrors it and is tested for uniqueness and completeness.
- **Receipt classes** (`receipt.rs`): `ReceiptClass::{Pass, Fail,
  Unsupported, NotExecuted}` with exact-match `parse` and canonical
  `as_str`. The set is closed: four classes, no aliases, no case folding.
- **Event-order validator** (`event_order.rs`):
  - `validate(events, policy) -> Result<(), Vec<OrderViolation>>` checks a
    trace against: non-decreasing ticks (past events rejected), unique and
    strictly increasing admission sequences, and `seq < seq_space`
    (exhausted space rejected, never wrapped). All violations are
    collected, not just the first.
  - `admit_next(policy, last_seq)` returns the next admission sequence or
    `AdmissionError::Exhausted` at the space boundary — including the
    `u64::MAX` overflow case (reject, not wrap; no panic).
  - `canonical(events)` sorts by `(tick, seq)`; stable and idempotent.

## What is tested

Unit tests per module plus `tests/integration.rs`: conformant traces,
swapped equal-tick pairs, past events, duplicate/decreasing seqs, space
boundary rejection for both `validate` and `admit_next`, receipt
round-trips and rejection of unknown spellings, rule-catalogue
uniqueness, and a record-vs-replay divergence case (mismatch is failure,
not regeneration).

## What is not yet proven

- The validator checks *order and admission* only. Terminal-state
  comparison, device assumptions and scheduling preconditions from
  foundation-v1 are not modelled here; they belong to replay/simulator
  crates.
- `seq_space` is a policy input; no default is chosen for the fleet yet.
- The rule catalogue is hand-mirrored from the spec prose. A drift check
  (spec text vs. data) is future work — see the TJSV parity issue.