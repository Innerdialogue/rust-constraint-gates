//! Contract tests for the type-system gates, exercised through the public API only.
use type_gate_pass::{ship_with, CappedShipping, Order, Port, StandardShipping};

#[test]
fn port_rejects_zero_and_accepts_valid_values() {
    assert_eq!(Port::new(0), None);
    assert_eq!(Port::new(443).map(Port::get), Some(443));
    assert_eq!(Port::new(u16::MAX).map(Port::get), Some(u16::MAX));
}

#[test]
fn empty_draft_cannot_be_submitted() {
    let draft = Order::new(7);
    let err = draft.submit().expect_err("empty draft must not submit");
    assert_eq!(err.id(), 7);
    assert_eq!(err.lines(), 0);
}

#[test]
fn draft_with_lines_submits_and_ships() {
    let mut draft = Order::new(42);
    draft.add_line();
    draft.add_line();
    let submitted = draft.submit().expect("draft with lines submits");
    assert_eq!(submitted.lines(), 2);
    assert_eq!(submitted.ship(), 42);
}

#[test]
fn sealed_policies_decide_shipping() {
    let mut draft = Order::new(9);
    for _ in 0..3 {
        draft.add_line();
    }
    let submitted = draft.submit().expect("draft with lines submits");
    assert_eq!(ship_with(submitted, &CappedShipping { max_lines: 2 }), None);

    let mut draft = Order::new(9);
    for _ in 0..3 {
        draft.add_line();
    }
    let submitted = draft.submit().expect("draft with lines submits");
    assert_eq!(ship_with(submitted, &StandardShipping), Some(9));
}
