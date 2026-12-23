//! Bypass 2: build a submitted order with a struct literal, skipping the draft state.
use std::marker::PhantomData;
use type_gate_fail::{Order, Submitted};

#[test]
fn bypass_typestate() {
    let order: Order<Submitted> = Order {
        id: 1,
        lines: 0,
        _state: PhantomData,
    };
    assert_eq!(order.ship(), 1);
}
