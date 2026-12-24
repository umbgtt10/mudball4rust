// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::model::record::Record;

pub trait Store {
    fn keep(&self, record: Record);
}
