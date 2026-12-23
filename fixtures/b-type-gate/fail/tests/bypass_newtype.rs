//! Bypass 1: construct the validated newtype directly, skipping `Port::new`.
use type_gate_fail::Port;

#[test]
fn bypass_validated_newtype() {
    let port = Port(0);
    assert_eq!(port.get(), 0);
}
