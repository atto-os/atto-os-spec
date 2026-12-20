//! Deterministic event order: the foundation-v1 event model as a validator.
//!
//! Contract (foundation-v1.md):
//!
//! 1. Events are ordered by `(tick, admission sequence)`.
//! 2. An admission sequence is unique and increasing.
//! 3. Past events are rejected rather than wrapped.
//! 4. Exhausted sequence space is rejected rather than wrapped.
//! 5. Equal-tick events execute in admission order.

use std::fmt;

/// One event in the deterministic stream: a logical tick and an admission
/// sequence. A tick is a nonnegative integer, not a physical duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Event {
    pub tick: u64,
    pub seq: u64,
}

/// Policy bounds for an event stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventOrderPolicy {
    /// Size of the admission sequence space: valid seqs are `0..seq_space`.
    /// A seq of `seq_space` (or beyond) is exhausted and rejected, not wrapped.
    pub seq_space: u64,
}

/// Why a trace violates the event-order contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderViolation {
    /// An event ticked backwards relative to the clock seen so far.
    PastEvent { current: u64, event: Event },
    /// The same admission sequence was used twice.
    DuplicateSeq { seq: u64, at: usize },
    /// An admission sequence did not increase relative to its predecessor.
    SeqNotIncreasing { previous: u64, event: Event, at: usize },
    /// The admission sequence left the sequence space (reject, not wrap).
    SeqExhausted { seq: u64, space: u64, at: usize },
}

impl fmt::Display for OrderViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderViolation::PastEvent { current, event } => write!(
                f,
                "past event: tick {} < current tick {}",
                event.tick, current
            ),
            OrderViolation::DuplicateSeq { seq, at } => {
                write!(f, "duplicate admission seq {seq} at index {at}")
            }
            OrderViolation::SeqNotIncreasing {
                previous,
                event,
                at,
            } => write!(
                f,
                "seq {} not increasing after {previous} at index {at}",
                event.seq
            ),
            OrderViolation::SeqExhausted { seq, space, at } => {
                write!(f, "seq {seq} outside sequence space {space} at index {at}")
            }
        }
    }
}

/// Validate an event trace against the event-order contract.
///
/// Collects *all* violations (not just the first) so a CI report can list
/// every defect. An empty trace is valid; a single event is valid iff its
/// seq is inside the sequence space.
pub fn validate(events: &[Event], policy: EventOrderPolicy) -> Result<(), Vec<OrderViolation>> {
    let mut violations = Vec::new();
    let mut clock: u64 = 0;
    let mut last_seq: Option<u64> = None;

    for (at, event) in events.iter().enumerate() {
        if event.tick < clock {
            violations.push(OrderViolation::PastEvent {
                current: clock,
                event: *event,
            });
        }
        if event.seq >= policy.seq_space {
            violations.push(OrderViolation::SeqExhausted {
                seq: event.seq,
                space: policy.seq_space,
                at,
            });
        }
        match last_seq {
            None => {}
            Some(prev) => {
                if event.seq == prev {
                    violations.push(OrderViolation::DuplicateSeq { seq: event.seq, at });
                } else if event.seq < prev {
                    violations.push(OrderViolation::SeqNotIncreasing {
                        previous: prev,
                        event: *event,
                        at,
                    });
                }
            }
        }
        if event.tick > clock {
            clock = event.tick;
        }
        last_seq = Some(event.seq);
    }

    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

/// The next admission sequence after `last_seq`, or [`AdmissionError`] when
/// the sequence space is exhausted.
///
/// Reject-not-wrap: when `last_seq + 1` leaves the space (including the
/// `u64::MAX` overflow case), the admission is rejected rather than wrapped
/// to 0.
pub fn admit_next(policy: EventOrderPolicy, last_seq: u64) -> Result<u64, AdmissionError> {
    match last_seq.checked_add(1) {
        None => Err(AdmissionError::Exhausted {
            seq: last_seq,
            space: policy.seq_space,
        }),
        Some(next) if next < policy.seq_space => Ok(next),
        Some(_) => Err(AdmissionError::Exhausted {
            seq: last_seq,
            space: policy.seq_space,
        }),
    }
}

/// Why an admission was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionError {
    /// The sequence space is exhausted; the next admission is rejected, not
    /// wrapped.
    Exhausted { seq: u64, space: u64 },
}

impl fmt::Display for AdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdmissionError::Exhausted { seq, space } => {
                write!(f, "sequence space {space} exhausted at seq {seq}")
            }
        }
    }
}

/// Canonical order: sort by `(tick, seq)`.
///
/// Stable, so equal `(tick, seq)` keys keep their relative input order.
/// `canonical(canonical(x)) == canonical(x)`.
pub fn canonical(events: &[Event]) -> Vec<Event> {
    let mut out = events.to_vec();
    out.sort_by_key(|e| (e.tick, e.seq));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(tick: u64, seq: u64) -> Event {
        Event { tick, seq }
    }

    #[test]
    fn valid_ascending_trace_passes() {
        let policy = EventOrderPolicy { seq_space: 8 };
        let trace = vec![ev(0, 0), ev(0, 1), ev(1, 2), ev(5, 7)];
        assert!(validate(&trace, policy).is_ok());
    }

    #[test]
    fn empty_and_single_event_traces_pass() {
        let policy = EventOrderPolicy { seq_space: 8 };
        assert!(validate(&[], policy).is_ok());
        assert!(validate(&[ev(0, 0)], policy).is_ok());
    }

    #[test]
    fn past_event_is_rejected() {
        let policy = EventOrderPolicy { seq_space: 8 };
        let trace = vec![ev(3, 0), ev(1, 1)];
        let errs = validate(&trace, policy).unwrap_err();
        assert!(errs
            .iter()
            .any(|e| matches!(e, OrderViolation::PastEvent { current: 3, .. })));
    }

    #[test]
    fn duplicate_and_decreasing_seqs_are_rejected() {
        let policy = EventOrderPolicy { seq_space: 8 };
        let dup = validate(&[ev(0, 2), ev(1, 2)], policy).unwrap_err();
        assert!(dup
            .iter()
            .any(|e| matches!(e, OrderViolation::DuplicateSeq { seq: 2, at: 1 })));

        let dec = validate(&[ev(0, 5), ev(1, 3)], policy).unwrap_err();
        assert!(dec.iter().any(|e| matches!(
            e,
            OrderViolation::SeqNotIncreasing { previous: 5, .. }
        )));
    }

    #[test]
    fn exhausted_sequence_space_is_rejected_not_wrapped() {
        let policy = EventOrderPolicy { seq_space: 3 };
        let errs = validate(&[ev(0, 0), ev(0, 1), ev(0, 2), ev(0, 3)], policy).unwrap_err();
        assert!(errs
            .iter()
            .any(|e| matches!(e, OrderViolation::SeqExhausted { seq: 3, space: 3, at: 3 })));
        // The in-space prefix is still fine.
        assert!(validate(&[ev(0, 0), ev(0, 1), ev(0, 2)], policy).is_ok());
    }

    #[test]
    fn admit_next_rejects_at_space_boundary_and_overflow() {
        let policy = EventOrderPolicy { seq_space: 3 };
        assert_eq!(admit_next(policy, 0), Ok(1));
        assert_eq!(admit_next(policy, 1), Ok(2));
        assert_eq!(
            admit_next(policy, 2),
            Err(AdmissionError::Exhausted { seq: 2, space: 3 })
        );
        // u64::MAX must not wrap or panic.
        assert_eq!(
            admit_next(policy, u64::MAX),
            Err(AdmissionError::Exhausted {
                seq: u64::MAX,
                space: 3
            })
        );
    }

    #[test]
    fn canonical_orders_by_tick_then_seq_and_is_idempotent() {
        let messy = vec![ev(2, 1), ev(0, 3), ev(2, 0), ev(0, 1)];
        let sorted = canonical(&messy);
        assert_eq!(
            sorted,
            vec![ev(0, 1), ev(0, 3), ev(2, 0), ev(2, 1)]
        );
        assert_eq!(canonical(&sorted), sorted);
    }

    #[test]
    fn violations_collect_every_defect() {
        let policy = EventOrderPolicy { seq_space: 2 };
        let errs = validate(&[ev(0, 0), ev(0, 0), ev(0, 5)], policy).unwrap_err();
        assert_eq!(errs.len(), 2); // duplicate + exhausted
    }
}