// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use toml::Table;
use toml::Value;
use toml::de::Error;

const EXCLUDE: &str = "exclude";

// The paths mudball4rust.toml excludes, and nothing else: a key it does not
// know is refused, so a misspelt one cannot pass for an empty list.
pub struct Exclusions {
    text: Option<String>,
}

impl Exclusions {
    pub fn new(text: Option<String>) -> Self {
        Self { text }
    }

    pub fn patterns(&self) -> Result<Vec<String>, RunFailure> {
        let Some(text) = &self.text else {
            return Ok(Vec::new());
        };
        let table: Table = text.parse().map_err(|error: Error| RunFailure::Config {
            reason: error.to_string(),
        })?;
        match table.keys().find(|key| *key != EXCLUDE) {
            Some(key) => Err(RunFailure::Config {
                reason: format!("unknown key {key}: the only key is {EXCLUDE}"),
            }),
            None => Ok(table
                .get(EXCLUDE)
                .and_then(Value::as_array)
                .map(|patterns| {
                    patterns
                        .iter()
                        .filter_map(Value::as_str)
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default()),
        }
    }
}
