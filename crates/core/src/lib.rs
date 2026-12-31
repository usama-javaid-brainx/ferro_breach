//! The heart of Ferrobreach.
//!
//! It decides what may be tested, how fast, and what is written down.
//! It never touches the network, which keeps it easy to test.

pub mod activity;
pub mod exercises;
pub mod scope;
pub mod secret;
pub mod speed;
