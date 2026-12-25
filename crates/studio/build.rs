//! What the systems ask of a program itself, before it runs.

use std::env::var;
use std::fs;

fn main() {
    let top = format!("{}/../..", var("CARGO_MANIFEST_DIR").unwrap());
    let system = var("CARGO_CFG_TARGET_OS").unwrap();
    // `Lumen` in the menu bar, and not the name of the program. A bundle has a file that says it,
    // so this is for a program without one.
    let names = format!("{top}/resources/app/Info.plist");
    println!("cargo:rerun-if-changed={names}");
    if system == "macos" {
        println!("cargo:rustc-link-arg=-Wl,-sectcreate,__TEXT,__info_plist,{names}");
    }
    // The icon that Windows shows for the file.
    let icon = format!("{top}/resources/app/lumen.ico");
    println!("cargo:rerun-if-changed={icon}");
    if system == "windows" && var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let made = format!("{}/icon.res", var("OUT_DIR").unwrap());
        fs::write(&made, resources(&fs::read(&icon).unwrap())).unwrap();
        println!("cargo:rustc-link-arg-bins={made}");
    }
}

/// An `.ico` as the linker takes it, which is what a resource compiler would make of it: each of
/// its pictures, and a list of them. The two list the pictures alike, but that one says where in
/// the file a picture is, and the other which number it has.
fn resources(icon: &[u8]) -> Vec<u8> {
    const PICTURE: u16 = 3;
    const LIST: u16 = 14;
    let number = |at: usize| u32::from_le_bytes(icon[at..at + 4].try_into().unwrap()) as usize;
    let mut made = Vec::new();
    // It begins with an empty one.
    add(&mut made, 0, 0, &[]);
    let mut list = icon[..6].to_vec();
    for at in 0..u16::from_le_bytes([icon[4], icon[5]]) {
        let entry = 6 + 16 * usize::from(at);
        let (size, start) = (number(entry + 8), number(entry + 12));
        add(&mut made, PICTURE, at + 1, &icon[start..start + size]);
        list.extend_from_slice(&icon[entry..entry + 12]);
        list.extend_from_slice(&(at + 1).to_le_bytes());
    }
    add(&mut made, LIST, 1, &list);
    made
}

fn add(made: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    const HEADER: u32 = 32;
    let size = u32::try_from(data.len()).unwrap();
    made.extend(size.to_le_bytes());
    made.extend(HEADER.to_le_bytes());
    // What is a number and not a name has this before it.
    made.extend([0xff, 0xff]);
    made.extend(kind.to_le_bytes());
    made.extend([0xff, 0xff]);
    made.extend(name.to_le_bytes());
    // Of its version, its language and what may be done with it, nothing is said.
    made.extend([0; 16]);
    made.extend(data);
    made.resize(made.len().next_multiple_of(4), 0);
}
