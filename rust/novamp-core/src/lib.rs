// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! Core host-testable library for Novamp OS.
//!
//! This crate intentionally depends only on the Rust standard library and forbids `unsafe` code
//! so it compiles cleanly under both Cargo (host CI) and AOSP Android 13 Soong (`rustc 1.64.0`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod camera;
pub mod device;
pub mod diagnostics;
pub mod policy;
pub mod system_info;
