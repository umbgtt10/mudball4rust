// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::file_uses::FileUses;
use crate::reading::function_use::FunctionUse;
use crate::reading::macro_idents::MacroIdents;
use std::collections::BTreeSet;
use syn::Fields;
use syn::File;
use syn::Ident;
use syn::ImplItemFn;
use syn::ItemConst;
use syn::ItemEnum;
use syn::ItemFn;
use syn::ItemStatic;
use syn::ItemStruct;
use syn::ItemTrait;
use syn::ItemType;
use syn::ItemUnion;
use syn::ItemUse;
use syn::Macro;
use syn::Receiver;
use syn::TraitItemFn;
use syn::visit::Visit;
use syn::visit::visit_file;
use syn::visit::visit_impl_item_fn;
use syn::visit::visit_item_const;
use syn::visit::visit_item_enum;
use syn::visit::visit_item_fn;
use syn::visit::visit_item_static;
use syn::visit::visit_item_struct;
use syn::visit::visit_item_trait;
use syn::visit::visit_item_type;
use syn::visit::visit_item_union;
use syn::visit::visit_macro;
use syn::visit::visit_trait_item_fn;

// The names a file's parts mention: each function's, a function nested in
// another counting as part of it, and the rest's but its imports, with the
// items and the fields the file defines.
#[derive(Default)]
pub struct IdentCollector {
    current: Option<FunctionUse>,
    functions: Vec<FunctionUse>,
    others: BTreeSet<String>,
    items: BTreeSet<String>,
    fields: BTreeSet<String>,
}

impl IdentCollector {
    pub fn uses(self, file: &File) -> FileUses {
        let mut collector = self;
        visit_file(&mut collector, file);
        FileUses {
            functions: collector.functions,
            others: collector.others,
            items: collector.items,
            fields: collector.fields,
            imports: Vec::new(),
        }
    }

    fn fields_of(&mut self, fields: &Fields) {
        if let Fields::Named(named) = fields {
            self.fields.extend(
                named
                    .named
                    .iter()
                    .filter_map(|field| field.ident.as_ref().map(Ident::to_string)),
            );
        }
    }

    fn function<'ast, T>(&mut self, name: &Ident, item: &'ast T, visit: fn(&mut Self, &'ast T)) {
        let outermost = self.current.is_none();
        if outermost {
            self.current = Some(FunctionUse {
                name: name.to_string(),
                idents: BTreeSet::new(),
            });
        }
        visit(self, item);
        if let Some(function) = self.current.take_if(|_| outermost) {
            self.functions.push(function);
        }
    }

    fn noted(&mut self, name: String) {
        match &mut self.current {
            Some(function) => function.idents.insert(name),
            None => self.others.insert(name),
        };
    }
}

impl<'ast> Visit<'ast> for IdentCollector {
    fn visit_ident(&mut self, ident: &'ast Ident) {
        self.noted(ident.to_string());
    }

    fn visit_impl_item_fn(&mut self, item: &'ast ImplItemFn) {
        self.function(&item.sig.ident, item, visit_impl_item_fn);
    }

    fn visit_item_const(&mut self, item: &'ast ItemConst) {
        self.items.insert(item.ident.to_string());
        visit_item_const(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast ItemEnum) {
        self.items.insert(item.ident.to_string());
        visit_item_enum(self, item);
    }

    fn visit_item_fn(&mut self, item: &'ast ItemFn) {
        self.function(&item.sig.ident, item, visit_item_fn);
    }

    fn visit_item_static(&mut self, item: &'ast ItemStatic) {
        self.items.insert(item.ident.to_string());
        visit_item_static(self, item);
    }

    fn visit_item_struct(&mut self, item: &'ast ItemStruct) {
        self.items.insert(item.ident.to_string());
        self.fields_of(&item.fields);
        visit_item_struct(self, item);
    }

    fn visit_item_trait(&mut self, item: &'ast ItemTrait) {
        self.items.insert(item.ident.to_string());
        visit_item_trait(self, item);
    }

    fn visit_item_type(&mut self, item: &'ast ItemType) {
        self.items.insert(item.ident.to_string());
        visit_item_type(self, item);
    }

    fn visit_item_union(&mut self, item: &'ast ItemUnion) {
        self.items.insert(item.ident.to_string());
        self.fields.extend(
            item.fields
                .named
                .iter()
                .filter_map(|field| field.ident.as_ref().map(Ident::to_string)),
        );
        visit_item_union(self, item);
    }

    fn visit_item_use(&mut self, _item: &'ast ItemUse) {}

    fn visit_macro(&mut self, mac: &'ast Macro) {
        visit_macro(self, mac);
        for name in MacroIdents::new(mac.tokens.clone()).idents() {
            self.noted(name);
        }
    }

    fn visit_receiver(&mut self, _receiver: &'ast Receiver) {}

    fn visit_trait_item_fn(&mut self, item: &'ast TraitItemFn) {
        self.function(&item.sig.ident, item, visit_trait_item_fn);
    }
}
