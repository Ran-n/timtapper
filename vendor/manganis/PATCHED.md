<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 15:30:35.809756
+ Revised: 	2026/12/06 15:30:35.809756
-->

# manganis 0.7.10, patched for 32-bit Android

A copy of [manganis](https://github.com/DioxusLabs/dioxus/tree/main/packages/manganis/manganis) 0.7.10 from
crates.io (Dioxus's asset crate, MIT OR Apache-2.0, by the Dioxus authors), used through `[patch.crates-io]` in the
workspace's `Cargo.toml`.

One change, in `src/android/callback.rs`: upstream stops every 32-bit Android build with
`compile_error!("Only 64-bit Android targets are supported")` inside `rust_callback`, a generic Java-to-Rust
callback for plugins that neither Timtapper nor Dioxus 0.7.10 calls. Its pointer rebuild is exact on 32-bit too (the
high half is zero; the cast keeps the low 32 bits), so the patch removes only the refusal. With it, `armeabi-v7a`
builds, and 32-bit phones that ran the Python app keep getting Timtapper.

On a Dioxus upgrade: copy the new manganis from `~/.cargo/registry/src/*/manganis-<version>/`, reapply the change if
the refusal is still there, and drop this folder and the patch entry if upstream allows 32-bit.
