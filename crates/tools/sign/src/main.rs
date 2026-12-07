/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:09.016837
+ Revised: 	2026/12/06 02:32:20.774061
*/

//! `timtapper-sign`: see the library's documentation for the commands.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match timtapper_sign::run(&args) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            eprintln!("{refusal}");
            ExitCode::FAILURE
        }
    }
}
