// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#[cfg(feature = "never")]
use crate::a::A;

pub struct B;

#[cfg(feature = "never")]
pub fn unwrap(a: A) -> B {
    a.b
}
