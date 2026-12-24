// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use proc_macro2::TokenStream;
use proc_macro2::TokenTree;

// The words of a macro's tokens, in order, however deep its groups nest.
pub struct MacroIdents {
    tokens: TokenStream,
}

impl MacroIdents {
    pub fn new(tokens: TokenStream) -> Self {
        Self { tokens }
    }

    pub fn idents(&self) -> Vec<String> {
        self.tokens
            .clone()
            .into_iter()
            .flat_map(|tree| match tree {
                TokenTree::Ident(ident) => vec![ident.to_string()],
                TokenTree::Group(group) => Self::new(group.stream()).idents(),
                TokenTree::Punct(_) | TokenTree::Literal(_) => Vec::new(),
            })
            .collect()
    }
}
