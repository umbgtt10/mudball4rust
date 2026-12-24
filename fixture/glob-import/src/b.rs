// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::a::A;

pub struct B;

pub fn unwrap(a: A) -> B {
    a.b
}
