//! Type-system gate fixture: invalid states are unrepresentable outside this crate.
//!
//! - [`Port`] is a validated newtype: `0` is never a valid port, and the inner
//!   field is private, so callers must go through [`Port::new`].
//! - [`Order<S>`] is a typestate: only [`Order<Draft>`] can be submitted, only
//!   [`Order<Submitted>`] can be shipped, and its fields are private, so a
//!   submitted order cannot be built without passing through a draft.
//! - [`ShippingPolicy`] is sealed: downstream crates can use the provided
//!   policies but cannot add their own.

use std::marker::PhantomData;

/// A TCP/UDP port that is guaranteed to be non-zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Port(u16);

impl Port {
    /// Builds a port, returning `None` for the reserved value `0`.
    pub fn new(raw: u16) -> Option<Port> {
        if raw == 0 {
            None
        } else {
            Some(Port(raw))
        }
    }

    /// Returns the underlying port number (always non-zero).
    pub fn get(self) -> u16 {
        self.0
    }
}

/// State marker: the order is still editable.
#[derive(Debug)]
pub struct Draft;

/// State marker: the order has been submitted and can be shipped.
#[derive(Debug)]
pub struct Submitted;

/// An order whose allowed operations depend on its state `S`.
#[derive(Debug)]
pub struct Order<S> {
    id: u32,
    lines: u32,
    _state: PhantomData<S>,
}

impl<S> Order<S> {
    /// Returns the order id.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Returns the number of lines on the order.
    pub fn lines(&self) -> u32 {
        self.lines
    }
}

impl Order<Draft> {
    /// Starts a new draft with no lines.
    pub fn new(id: u32) -> Order<Draft> {
        Order {
            id,
            lines: 0,
            _state: PhantomData,
        }
    }

    /// Adds one line to the draft.
    pub fn add_line(&mut self) {
        self.lines += 1;
    }

    /// Submits the draft. Returns the unchanged draft if it has no lines.
    pub fn submit(self) -> Result<Order<Submitted>, Order<Draft>> {
        if self.lines == 0 {
            Err(self)
        } else {
            Ok(Order {
                id: self.id,
                lines: self.lines,
                _state: PhantomData,
            })
        }
    }
}

impl Order<Submitted> {
    /// Marks the submitted order as shipped and returns its id.
    #[must_use]
    pub fn ship(self) -> u32 {
        self.id
    }
}

mod sealed {
    pub trait Sealed {}
}

/// A shipping policy. Sealed: only this crate can implement it.
pub trait ShippingPolicy: sealed::Sealed {
    /// Returns the policy name.
    fn name(&self) -> &'static str;

    /// Returns `true` if an order with `lines` lines may ship under this policy.
    fn allows(&self, lines: u32) -> bool;
}

/// Ships any order with at least one line.
#[derive(Debug, Clone, Copy)]
pub struct StandardShipping;

/// Ships only orders with at most `max_lines` lines.
#[derive(Debug, Clone, Copy)]
pub struct CappedShipping {
    /// Maximum number of lines this policy ships.
    pub max_lines: u32,
}

impl sealed::Sealed for StandardShipping {}
impl sealed::Sealed for CappedShipping {}

impl ShippingPolicy for StandardShipping {
    fn name(&self) -> &'static str {
        "standard"
    }

    fn allows(&self, lines: u32) -> bool {
        lines >= 1
    }
}

impl ShippingPolicy for CappedShipping {
    fn name(&self) -> &'static str {
        "capped"
    }

    fn allows(&self, lines: u32) -> bool {
        lines >= 1 && lines <= self.max_lines
    }
}

/// Ships `order` under `policy`, returning `None` if the policy refuses it.
pub fn ship_with<P: ShippingPolicy>(order: Order<Submitted>, policy: &P) -> Option<u32> {
    if policy.allows(order.lines()) {
        Some(order.ship())
    } else {
        None
    }
}
