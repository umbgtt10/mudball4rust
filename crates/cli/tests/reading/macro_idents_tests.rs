// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use mudball4rust_cli::reading::macro_idents::MacroIdents;
use syn::Macro;
use syn::parse_str;

#[test]
fn idents_of_a_macro_s_tokens_name_every_word_however_deep() {
    // Arrange
    let mac: Macro =
        parse_str("helper!(Wasp, inner(1, [deep]), \"text\")").expect("the text is a macro");

    // Act
    let idents = MacroIdents::new(mac.tokens).idents();

    // Assert
    assert_eq!(
        idents,
        vec![
            String::from("Wasp"),
            String::from("inner"),
            String::from("deep")
        ]
    );
}
