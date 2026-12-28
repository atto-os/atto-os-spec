//! `attos-spec` — foundation-v1 encoded as data.
//!
//! The deterministic execution contract from `spec/foundation-v1.md`:
//!
//! - events are ordered by `(tick, admission sequence)`;
//! - the admission sequence is unique and increasing;
//! - past events and exhausted sequence space are **rejected, not wrapped**;
//! - equal-tick events execute in admission order;
//! - receipts are one of PASS / FAIL / UNSUPPORTED / NOT_EXECUTED.
//!
//! This crate turns those sentences into checkable data: [`event_order`]
//! validates a concrete event trace against a sequence-space policy, and
//! [`receipt`] / [`contract`] encode the receipt classes and rule catalogue.
//!
//! Zero external dependencies; std only.

pub mod contract;
pub mod event_order;
pub mod receipt;

pub use contract::{ContractRule, EVENT_ORDER_RULES, EVIDENCE_CLASSES, FOUNDATION_VERSION};
pub use event_order::{
    admit_next, canonical, validate, AdmissionError, Event, EventOrderPolicy, OrderViolation,
};
pub use receipt::ReceiptClass;