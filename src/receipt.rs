//! Receipt classes from foundation-v1 / admission.md, encoded as data.
//!
//! Outcomes are exhaustive and closed: exactly four classes exist. A receipt
//! that does not name one of them is not a receipt.

/// The four closed receipt classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReceiptClass {
    /// Nonzero executed assertions on the named artifact.
    Pass,
    /// Executed but an assertion failed.
    Fail,
    /// The gate cannot run on this target/evidence class.
    Unsupported,
    /// Nothing executed (e.g. an empty CI job).
    NotExecuted,
}

impl ReceiptClass {
    /// All receipt classes, in canonical order.
    pub const ALL: [ReceiptClass; 4] = [
        ReceiptClass::Pass,
        ReceiptClass::Fail,
        ReceiptClass::Unsupported,
        ReceiptClass::NotExecuted,
    ];

    /// The canonical spelling used in reports.
    pub fn as_str(self) -> &'static str {
        match self {
            ReceiptClass::Pass => "PASS",
            ReceiptClass::Fail => "FAIL",
            ReceiptClass::Unsupported => "UNSUPPORTED",
            ReceiptClass::NotExecuted => "NOT_EXECUTED",
        }
    }

    /// Parse a canonical spelling. Exact match only; no case folding, no
    /// aliases — the class set is closed and shared across the fleet.
    pub fn parse(text: &str) -> Option<ReceiptClass> {
        ReceiptClass::ALL.iter().copied().find(|c| c.as_str() == text)
    }
}

impl std::fmt::Display for ReceiptClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_round_trips_through_parse() {
        for class in ReceiptClass::ALL {
            assert_eq!(ReceiptClass::parse(class.as_str()), Some(class));
        }
    }

    #[test]
    fn the_class_set_is_closed_and_ordered() {
        assert_eq!(ReceiptClass::ALL.len(), 4);
        assert_eq!(
            ReceiptClass::ALL
                .iter()
                .map(|c| c.as_str())
                .collect::<Vec<_>>(),
            vec!["PASS", "FAIL", "UNSUPPORTED", "NOT_EXECUTED"]
        );
    }

    #[test]
    fn unknown_spellings_are_rejected() {
        for bad in ["pass", "Pass", "PASS ", "OK", "SKIPPED", ""] {
            assert_eq!(ReceiptClass::parse(bad), None, "must reject {bad:?}");
        }
    }
}