//! Integration tests for `attos-spec`: the public API as a downstream tool
//! would use it (CI gate validating a conformance trace).

use attos_spec::{
    admit_next, canonical, validate, AdmissionError, Event, EventOrderPolicy, OrderViolation,
    ReceiptClass, EVENT_ORDER_RULES, FOUNDATION_VERSION,
};

fn ev(tick: u64, seq: u64) -> Event {
    Event { tick, seq }
}

/// A small sequence space to force exhaustion quickly.
const POLICY: EventOrderPolicy = EventOrderPolicy { seq_space: 4 };

#[test]
fn a_conformant_trace_validates_clean() {
    let trace = vec![ev(0, 0), ev(1, 1), ev(1, 2), ev(9, 3)];
    assert!(validate(&trace, POLICY).is_ok());
}

#[test]
fn a_swapped_equal_tick_pair_fails_the_order_rule() {
    // Two admissions at tick 1 presented out of admission order.
    let trace = vec![ev(0, 0), ev(1, 2), ev(1, 1)];
    let errs = validate(&trace, POLICY).unwrap_err();
    assert!(errs.iter().any(
        |e| matches!(
            e,
            OrderViolation::SeqNotIncreasing {
                previous: 2,
                at: 2,
                ..
            }
        )
    ));
    // Canonicalising repairs the order, and the repaired trace validates.
    let fixed = canonical(&trace);
    assert!(validate(&fixed, POLICY).is_ok());
}

#[test]
fn wrap_is_rejected_at_the_space_boundary() {
    // seq 0..2 fit in a space of 4; seq 4 does not.
    assert!(validate(&[ev(0, 0), ev(0, 3)], POLICY).is_ok());
    let errs = validate(&[ev(0, 4)], POLICY).unwrap_err();
    assert!(errs
        .iter()
        .any(|e| matches!(e, OrderViolation::SeqExhausted { seq: 4, space: 4, .. })));

    // Admission control agrees with the validator: the next admission after
    // the last in-space seq is rejected, not wrapped to 0.
    assert_eq!(admit_next(POLICY, 2), Ok(3));
    assert_eq!(
        admit_next(POLICY, 3),
        Err(AdmissionError::Exhausted { seq: 3, space: 4 })
    );
}

#[test]
fn receipts_are_the_closed_four_class_set() {
    let rendered: Vec<String> = ReceiptClass::ALL
        .iter()
        .map(|c| c.as_str().to_string())
        .collect();
    assert_eq!(
        rendered,
        vec!["PASS", "FAIL", "UNSUPPORTED", "NOT_EXECUTED"]
    );
    for class in ReceiptClass::ALL {
        assert_eq!(ReceiptClass::parse(class.as_str()), Some(class));
    }
    assert_eq!(ReceiptClass::parse("maybe"), None);
}

#[test]
fn rule_catalogue_is_complete_and_usable_as_data() {
    assert!(!EVENT_ORDER_RULES.is_empty());
    let ids: Vec<&str> = EVENT_ORDER_RULES.iter().map(|r| r.id).collect();
    assert!(ids.contains(&"EO-1"));
    assert!(ids.contains(&"EO-4"));
    assert_eq!(FOUNDATION_VERSION, "foundation-v1");
}

#[test]
fn mismatch_is_failure_not_regeneration() {
    // The recorded trace and the replayed trace diverge at one event;
    // canonical order must expose it rather than paper over it.
    let recorded = vec![ev(0, 0), ev(1, 1), ev(2, 2)];
    let replayed = vec![ev(0, 0), ev(1, 1), ev(3, 2)];
    assert!(validate(&recorded, POLICY).is_ok());
    assert!(validate(&replayed, POLICY).is_ok()); // both internally valid
    assert_ne!(canonical(&recorded), canonical(&replayed));
    // ...and the divergence is visible element-wise at index 2.
    let (a, b) = (canonical(&recorded), canonical(&replayed));
    let diff = (0..a.len()).position(|i| a[i] != b[i]);
    assert_eq!(diff, Some(2));
}