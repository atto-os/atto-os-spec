//! Foundation-v1 encoded as data: the rule catalogue and evidence classes.
//!
//! These constants are the machine-readable summary of
//! `spec/foundation-v1.md`. They exist so tools (CI gates, conformance
//! reports, docs generators) can enumerate the contract without parsing
//! prose. The prose remains the authority; this data mirrors it.

/// Version tag of the encoded contract.
pub const FOUNDATION_VERSION: &str = "foundation-v1";

/// One contract rule: a stable id plus its normative text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContractRule {
    pub id: &'static str,
    pub text: &'static str,
}

/// The deterministic execution contract, one rule per entry.
pub const EVENT_ORDER_RULES: &[ContractRule] = &[
    ContractRule {
        id: "EO-1",
        text: "Events are ordered by (tick, admission sequence).",
    },
    ContractRule {
        id: "EO-2",
        text: "An admission sequence is unique and increasing.",
    },
    ContractRule {
        id: "EO-3",
        text: "Reject past events rather than wrap.",
    },
    ContractRule {
        id: "EO-4",
        text: "Reject exhausted sequence space rather than wrap.",
    },
    ContractRule {
        id: "EO-5",
        text: "Equal-tick events execute in admission order.",
    },
    ContractRule {
        id: "EO-6",
        text: "Empty queues make no implicit time progress.",
    },
    ContractRule {
        id: "EO-7",
        text: "Replay compares canonical event sequence and terminal state; \
               a mismatch is failure, not an invitation to regenerate inputs.",
    },
];

/// Evidence classes from admission.md: results of these classes are not
/// interchangeable.
pub const EVIDENCE_CLASSES: &[&str] = &[
    "host-only",
    "bounded-model",
    "qemu-guest",
    "physical-hardware",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_ids_are_unique_and_nonempty() {
        let mut seen: Vec<&str> = Vec::new();
        for rule in EVENT_ORDER_RULES {
            assert!(!rule.id.is_empty());
            assert!(!rule.text.is_empty());
            assert!(!seen.contains(&rule.id), "duplicate rule id {}", rule.id);
            seen.push(rule.id);
        }
        assert!(EVENT_ORDER_RULES.len() >= 5);
    }

    #[test]
    fn evidence_classes_are_the_four_admission_classes() {
        assert_eq!(
            EVIDENCE_CLASSES,
            &["host-only", "bounded-model", "qemu-guest", "physical-hardware"]
        );
    }

    #[test]
    fn version_tag_is_stable() {
        assert_eq!(FOUNDATION_VERSION, "foundation-v1");
    }
}