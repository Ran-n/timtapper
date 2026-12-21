/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:08.589696
+ Revised: 	2026/12/21 14:43:18.532948
*/

//! The Windows Credential Manager vault, against a test-only target name that is removed at the end.

use timtapper_tcg_plus_session::TokenVault;

#[test]
fn a_secret_is_saved_replaced_read_and_forgotten() {
    let name = format!(
        "test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    );
    let vault = TokenVault::named(&name);
    let outcome = exercise(&vault);
    // the test's own credential goes whatever the outcome
    let removed = vault.forget();
    outcome.expect("the vault round trip");
    removed.expect("the test credential is removed");
}

fn exercise(vault: &TokenVault) -> Result<(), String> {
    if vault.load().map_err(|e| e.to_string())?.is_some() {
        return Err("a fresh name already holds a secret".to_owned());
    }
    vault.save("first-secret").map_err(|e| e.to_string())?;
    let read = vault.load().map_err(|e| e.to_string())?;
    if read.as_ref().map(timtapper_tcg_plus_session::Token::as_str) != Some("first-secret") {
        return Err("the saved secret didn't read back".to_owned());
    }
    vault.save("second-secret").map_err(|e| e.to_string())?;
    if vault
        .load()
        .map_err(|e| e.to_string())?
        .map(|t| t.as_str().to_owned())
        .as_deref()
        != Some("second-secret")
    {
        return Err("saving again didn't replace the secret".to_owned());
    }
    vault.forget().map_err(|e| e.to_string())?;
    if vault.load().map_err(|e| e.to_string())?.is_some() {
        return Err("forget didn't remove the secret".to_owned());
    }
    vault
        .forget()
        .map_err(|e| format!("forgetting nothing must not fail: {e}"))
}
