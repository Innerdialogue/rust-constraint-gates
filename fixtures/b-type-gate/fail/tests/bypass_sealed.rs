//! Bypass 3: implement the sealed `ShippingPolicy` trait for a foreign type.
use type_gate_fail::ShippingPolicy;

struct AlwaysShips;

impl ShippingPolicy for AlwaysShips {
    fn name(&self) -> &'static str {
        "always"
    }

    fn allows(&self, _lines: u32) -> bool {
        true
    }
}

#[test]
fn bypass_sealed_trait() {
    assert!(AlwaysShips.allows(0));
}
