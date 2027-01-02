//! Hardware information module for `Konfigkoll`
//!
//! This is a collection of functions that no other library seemed to provide.
//! You are free to use this, and this follows semver, but it isn't primarily
//! intended for third party consumption.
//!
//! Everything here is Linux only and should work without root access.

#![allow(semicolon_in_expressions_from_macros)]

pub mod pci;

use paketkoll_workspace_hack as _;
