//! Stage only the native provider selected by Cargo for this target.
#[path = "src/image_digest.rs"]
mod image_digest;
mod image_pins;

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

struct Image {
    key: &'static str,
    path: &'static str,
    bytes: u64,
    sha256: &'static str,
}

fn leaf(dir: &Path) -> &str {
    dir.file_name()
        .and_then(|name| name.to_str())
        .expect("expected a UTF-8 Cargo build directory name")
}

// Rebuilds can encounter a prior output. Refuse an unexpected indirection
// and replace the file itself rather than writing through an existing link.
fn stage(out: &Path, source: &Path, pin: &Image) -> io::Result<()> {
    let mut dir = out.canonicalize()?;
    let relative = Path::new(pin.path);
    for component in relative.parent().expect("image directory").iter() {
        dir.push(component);
        match fs::create_dir(&dir) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            result => result?,
        }
        if dir.canonicalize()? != dir {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "indirect build output",
            ));
        }
    }
    let path = dir.join(leaf(relative));
    match fs::remove_file(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        result => result?,
    }
    let mut from = fs::File::open(source)?.take(pin.bytes + 1);
    let mut to = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    io::copy(&mut from, &mut to)?;
    drop(to);
    image_digest::verify(&path, pin.bytes, pin.sha256)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=image_pins.rs");
    println!("cargo:rerun-if-changed=src/image_digest.rs");
    let target = env::var("TARGET").expect("Cargo build target");
    let pin = image_pins::select(&target);
    let provider = env::var_os(pin.key).expect("missing target-specific runtime package");
    let source = PathBuf::from(provider).join(pin.path);
    assert!(source.is_absolute(), "expected absolute provider directory");
    println!("cargo:rerun-if-changed={}", source.display());
    image_digest::verify(&source, pin.bytes, pin.sha256).expect("invalid packaged runtime");

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build output directory"));
    let unit = out.parent().expect("Cargo unit directory");
    let build = unit.parent().expect("Cargo build directory");
    let profile = build.parent().expect("Cargo profile directory");
    assert_eq!(leaf(&out), "out");
    assert_eq!(leaf(build), "build");
    let suffix = leaf(unit)
        .strip_prefix("coakka-runtime-rust-")
        .expect("unexpected Cargo unit name");
    assert!(suffix.len() == 16 && suffix.bytes().all(|b| b.is_ascii_hexdigit()));

    // Only Cargo-owned output is writable. Never copy into a shared profile directory.
    stage(&out, &source, &pin).expect("stage packaged runtime");
    println!("cargo:rustc-env=COAKKA_RUNTIME_PROFILE={}", leaf(profile));
    println!("cargo:rustc-env=COAKKA_RUNTIME_UNIT={}", leaf(unit));
    println!("cargo:rustc-env=COAKKA_RUNTIME_IMAGE={}", pin.path);
    println!("cargo:rustc-env=COAKKA_RUNTIME_IMAGE_BYTES={}", pin.bytes);
    println!("cargo:rustc-env=COAKKA_RUNTIME_IMAGE_SHA256={}", pin.sha256);
}
