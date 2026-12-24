// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use core::f64::consts::LN_2;

const SERIES_TERMS: u32 = 40;

// The CCD of a balanced binary tree of as many nodes, (n + 1) log2(n + 1) - n,
// the yardstick NCCD divides by. The core has no logarithm of its own, so
// log2 is the exponent of the highest bit plus ln of the rest, from the atanh
// series, which converges fast for a mantissa between 1 and 2.
pub struct BalancedTree {
    size: u64,
}

impl BalancedTree {
    pub fn new(size: u64) -> Self {
        Self { size }
    }

    pub fn ccd(&self) -> f64 {
        let count = self.size + 1;
        count as f64 * Self::log2(count) - self.size as f64
    }

    fn log2(value: u64) -> f64 {
        let exponent = u64::BITS - 1 - value.leading_zeros();
        let mantissa = value as f64 / (1u64 << exponent) as f64;
        let ratio = (mantissa - 1.0) / (mantissa + 1.0);
        let square = ratio * ratio;
        let series = (0..SERIES_TERMS).rev().fold(0.0, |sum, term| {
            sum * square + 1.0 / f64::from(2 * term + 1)
        });
        f64::from(exponent) + 2.0 * ratio * series / LN_2
    }
}
