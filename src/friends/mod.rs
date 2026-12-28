//! What people see of each other once both agreed (docs/product/decisions.md M).
//!
//! `access` is the only place that decides who is a friend. Everything that reads another person's things takes a
//! `Friend` from there, never a `User`.

pub mod access;
pub mod blocks;
pub mod feed;
pub mod lock;
pub mod on_bourbon;
pub mod requests;
pub mod stash;

pub use access::{Friend, friend, friends};
