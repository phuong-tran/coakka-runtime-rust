//! Cold-path selection for the registry package. No directory enumeration or search path.
use crate::{CoAkkaError, Result};
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[path = "image_digest.rs"]
mod image_digest;

/// Resolves an explicit Core image or the native image bundled for this target.
pub struct RuntimeLibraryResolver;

pub(crate) struct Selection {
    pub(crate) path: PathBuf,
    pub(crate) automatic: bool,
}

impl Selection {
    pub(crate) fn verify(&self) -> Result<()> {
        if self.automatic {
            let size = env!("COAKKA_RUNTIME_IMAGE_BYTES")
                .parse::<u64>()
                .expect("build-time image size");
            image_digest::verify(&self.path, size, env!("COAKKA_RUNTIME_IMAGE_SHA256"))
                .map_err(|error| CoAkkaError::Native(format!("verify runtime image: {error}")))?;
        }
        Ok(())
    }
}

impl RuntimeLibraryResolver {
    /// Resolve an existing file and verify its SDK digest for automatic selections.
    ///
    /// A nonempty argument takes precedence over `COAKKA_RUNTIME_LIB`. Invalid
    /// selections fail without fallback. With neither override, the application
    /// may supply `native/<target>/<filename>` beside its executable. Only an
    /// absent resource allows the specific Cargo build output for this binary.
    /// Keep the installation directory trusted and stable throughout loading.
    pub fn resolve(explicit_path: &str) -> Result<PathBuf> {
        let image = Self::select(explicit_path)?;
        image.verify()?;
        Ok(image.path)
    }

    pub(crate) fn select(explicit_path: &str) -> Result<Selection> {
        if !explicit_path.is_empty() {
            return explicit(Path::new(explicit_path));
        }
        if let Some(path) = env::var_os("COAKKA_RUNTIME_LIB") {
            if path.is_empty() {
                return Err(CoAkkaError::InvalidArgument(
                    "COAKKA_RUNTIME_LIB is empty".into(),
                ));
            }
            return explicit(Path::new(&path));
        }
        let executable = env::current_exe()
            .and_then(fs::canonicalize)
            .map_err(|_| CoAkkaError::Io("application executable is unavailable".into()))?;
        let directory = executable
            .parent()
            .ok_or_else(|| CoAkkaError::Io("application directory is unavailable".into()))?;
        Ok(Selection {
            path: automatic(directory)?,
            automatic: true,
        })
    }
}

fn explicit(path: &Path) -> Result<Selection> {
    Ok(Selection {
        path: super::require_existing_library(path)?,
        automatic: false,
    })
}

fn automatic(directory: &Path) -> Result<PathBuf> {
    let resource = Path::new(env!("COAKKA_RUNTIME_IMAGE"));
    if let Some(installed) = contained_file(directory, resource)? {
        return Ok(installed);
    }

    // Cargo runs regular binaries from the profile root and test or example
    // programs one level below it. Do not scan other hashes or walk ancestors.
    let profile = match directory.file_name().and_then(|n| n.to_str()) {
        Some("deps" | "examples") => directory.parent(),
        _ => Some(directory),
    }
    .filter(|p| p.ends_with(env!("COAKKA_RUNTIME_PROFILE")))
    .ok_or_else(missing)?;
    let output = Path::new("build")
        .join(env!("COAKKA_RUNTIME_UNIT"))
        .join("out")
        .join(resource);
    let candidate = contained_file(profile, &output)?.ok_or_else(missing)?;
    if candidate != profile.join(output) {
        return Err(CoAkkaError::Native("indirect Cargo runtime image".into()));
    }
    Ok(candidate)
}

fn missing() -> CoAkkaError {
    CoAkkaError::Native("selected runtime image is not an existing file".into())
}

fn contained_file(root: &Path, relative: &Path) -> Result<Option<PathBuf>> {
    let mut path = root.to_owned();
    for name in relative.iter() {
        path.push(name);
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(CoAkkaError::Io(format!("inspect runtime image: {error}"))),
            Ok(_) => {}
        }
        // A broken or escaping link is an invalid selection, never an absent file.
        let resolved = fs::canonicalize(&path)
            .map_err(|error| CoAkkaError::Io(format!("resolve runtime image: {error}")))?;
        if !resolved.starts_with(root) {
            return Err(CoAkkaError::Native(
                "packaged runtime image escapes its application directory".into(),
            ));
        }
        path = resolved;
    }
    if !path.is_file() {
        return Err(missing());
    }
    Ok(Some(path))
}
