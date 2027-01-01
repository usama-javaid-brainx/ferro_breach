//! The heart of Ferrobreach.
//!
//! It will decide what may be tested, how fast, and what is written down.
//! It never touches the network, which keeps it easy to test.

/// The one rule that every part of the tool follows.
pub const SAFETY_RULE: &str = "Test only what you own or have written permission to test.";
