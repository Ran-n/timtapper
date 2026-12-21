/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:17.987969
+ Revised: 	2026/12/21 15:24:54.029068
*/

//! The sign-in token: connecting needs a saved one, and a client can be made from it.

use timtapper_tcg_importer::connect;
use timtapper_tcg_plus::TcgPlusError;

use crate::Vault;

#[test]
fn connecting_without_a_saved_token_is_signed_out() {
    let vault = Vault::default();
    let error = connect(&vault, "https://api.bandai-tcg-plus.com", None).err();
    assert!(matches!(
        error,
        Some(timtapper_tcg_importer::ImportError::Tcg(TcgPlusError::SignedOut))
    ));
}

#[test]
fn connecting_with_a_saved_token_gives_a_client_that_hides_it() {
    let vault = Vault::default();
    *vault.0.borrow_mut() = Some(crate::TOKEN.into());
    let client = connect(&vault, "https://api.bandai-tcg-plus.com", None).expect("a client");
    assert_eq!(client.token(), crate::TOKEN);
    assert!(!format!("{client:?}").contains(crate::TOKEN));
}
