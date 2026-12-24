// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::item_counts::ItemCounts;
use syn::File;
use syn::ImplItemFn;
use syn::ItemEnum;
use syn::ItemFn;
use syn::ItemStruct;
use syn::ItemTrait;
use syn::ItemType;
use syn::ItemUnion;
use syn::TraitItemFn;
use syn::visit::Visit;
use syn::visit::visit_impl_item_fn;
use syn::visit::visit_item_fn;
use syn::visit::visit_item_trait;
use syn::visit::visit_trait_item_fn;

// Counts a file's functions -- free, methods, associated, declared in a trait
// -- its traits and its other types, at any depth.
#[derive(Default)]
pub struct ItemCounter {
    counts: ItemCounts,
}

impl ItemCounter {
    pub fn counts(self, file: &File) -> ItemCounts {
        let mut counter = self;
        counter.visit_file(file);
        counter.counts
    }
}

impl<'ast> Visit<'ast> for ItemCounter {
    fn visit_impl_item_fn(&mut self, item: &'ast ImplItemFn) {
        self.counts.functions += 1;
        visit_impl_item_fn(self, item);
    }

    fn visit_item_enum(&mut self, _item: &'ast ItemEnum) {
        self.counts.types += 1;
    }

    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        self.counts.functions += 1;
        visit_item_fn(self, item);
    }

    fn visit_item_struct(&mut self, _item: &'ast ItemStruct) {
        self.counts.types += 1;
    }

    fn visit_item_trait(&mut self, item: &'ast ItemTrait) {
        self.counts.traits += 1;
        visit_item_trait(self, item);
    }

    fn visit_item_type(&mut self, _item: &'ast ItemType) {
        self.counts.types += 1;
    }

    fn visit_item_union(&mut self, _item: &'ast ItemUnion) {
        self.counts.types += 1;
    }

    fn visit_trait_item_fn(&mut self, item: &'ast TraitItemFn) {
        self.counts.functions += 1;
        visit_trait_item_fn(self, item);
    }
}
