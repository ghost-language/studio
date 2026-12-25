//! Tells a Mac what the program is called when it isn't in a bundle, which has a file for that
//! itself: `Lumen` in the menu bar, and not the name of the program.

use std::env::var;

fn main() {
    let names = format!("{}/../../resources/app/Info.plist", var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rerun-if-changed={names}");
    if var("CARGO_CFG_TARGET_OS").is_ok_and(|it| it == "macos") {
        println!("cargo:rustc-link-arg=-Wl,-sectcreate,__TEXT,__info_plist,{names}");
    }
}
