use std::{io, path::PathBuf};

use clap::ValueEnum;

use crate::{
    LivraisonResult, common::FileRef, deb::DebLivraisonPacker, msi::MsiLivraisonPacker,
    pkg::PkgLivraisonPacker, rpm::RpmLivraisonPacker,
};

#[derive(Debug, Default, Clone)]
pub struct CommonOptions {
    /// Name of the bundle
    pub name: String,

    /// Output file path
    pub out: PathBuf,

    /// Product version
    pub version: Option<String>,

    /// Product description
    pub description: Option<String>,

    /// Architecture of the binaries (required for DEB and RPM)
    pub arch: Option<LinuxArch>,

    /// Debian revision or RPM release (defaults to 1)
    pub revision: Option<String>,

    /// RPM package license
    pub license: Option<String>,

    /// Product author
    pub author: Option<User>,

    /// Binary files
    pub bin_files: Vec<FileRef>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum LinuxArch {
    X64,
    Arm64,
    All,
}

impl CommonOptions {
    pub(crate) fn linux_arch(&self) -> LivraisonResult<LinuxArch> {
        self.arch.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "--arch is required for DEB and RPM packages (x64, arm64, or all)",
            )
            .into()
        })
    }

    pub(crate) fn package_revision(&self) -> LivraisonResult<&str> {
        validate_revision(self.revision.as_deref().unwrap_or("1"))
            .map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message).into())
    }
}

pub(crate) fn validate_revision(revision: &str) -> Result<&str, &'static str> {
    if revision.is_empty()
        || !revision
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'~'))
    {
        return Err("revision must contain only ASCII letters, digits, '.', '+', or '~'");
    }
    Ok(revision)
}

#[derive(Debug, Default, Clone)]
pub struct User {
    pub name: String,
    pub email: String,
}

pub trait LivraisonPacker {
    fn pack(&self, options: CommonOptions) -> LivraisonResult<()>;
}

fn get_packer(target: String) -> Box<dyn LivraisonPacker> {
    match target.as_str() {
        "msi" => Box::new(MsiLivraisonPacker {}),
        "deb" => Box::new(DebLivraisonPacker {}),
        "rpm" => Box::new(RpmLivraisonPacker {}),
        "pkg" => Box::new(PkgLivraisonPacker {}),
        _ => panic!("Unsupported packer for target: {}", target),
    }
}

pub fn pack_for_target(target: String, options: CommonOptions) -> LivraisonResult<()> {
    let packer = get_packer(target);
    packer.pack(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_linux_arch_error_lists_all_supported_options() {
        let error = CommonOptions::default().linux_arch().unwrap_err();

        assert!(
            error.to_string().contains("x64, arm64, or all"),
            "unexpected error: {error}"
        );
    }
}
