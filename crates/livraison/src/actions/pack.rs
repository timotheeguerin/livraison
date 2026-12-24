use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

use clap::ValueEnum;

use crate::{
    LivraisonError, LivraisonResult, common::FileRef, deb::DebLivraisonPacker,
    msi::MsiLivraisonPacker, rpm::RpmLivraisonPacker,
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

    /// Files and directories to include in the package.
    pub payload_files: Vec<PayloadFile>,
}

/// The conventional purpose of files in a package payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PayloadRole {
    Bin,
    Data,
}

/// A local or in-memory file, or a local directory, to include in a package.
///
/// Data directories are included recursively with their relative paths
/// preserved. Each packer chooses the native install location for the role.
#[derive(Debug, Clone)]
pub struct PayloadFile {
    source: FileRef,
    role: PayloadRole,
    name: Option<PathBuf>,
}

impl PayloadFile {
    pub fn binary(source: FileRef) -> Self {
        Self {
            source,
            role: PayloadRole::Bin,
            name: None,
        }
    }

    pub fn data(source: FileRef) -> Self {
        Self {
            source,
            role: PayloadRole::Data,
            name: None,
        }
    }

    /// Set the installed name of a binary, or the relative path of a data file
    /// (a prefix when the source is a directory).
    pub fn with_name(mut self, name: impl Into<PathBuf>) -> Self {
        self.name = Some(name.into());
        self
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedPayloadFile {
    pub source: FileRef,
    pub role: PayloadRole,
    pub name: PathBuf,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum LinuxArch {
    X64,
    Arm64,
    All,
}

impl CommonOptions {
    pub(crate) fn resolve_payload_files(&self) -> LivraisonResult<Vec<ResolvedPayloadFile>> {
        let mut files = Vec::new();

        for item in &self.payload_files {
            if let Some(path) = item.source.local_path() {
                let metadata = fs::symlink_metadata(path)?;
                if metadata.file_type().is_symlink() {
                    return Err(invalid_payload(format!(
                        "Symbolic links are not supported in package payloads: {}",
                        path.display()
                    )));
                }
                if metadata.is_dir() {
                    if item.role != PayloadRole::Data {
                        return Err(invalid_payload(format!(
                            "Only data payloads can be directories: {}",
                            path.display()
                        )));
                    }
                    collect_data_directory(path, path, item.name.as_deref(), &mut files)?;
                    continue;
                }
                if !metadata.is_file() {
                    return Err(invalid_payload(format!(
                        "Package payload must be a regular file or data directory: {}",
                        path.display()
                    )));
                }
            }

            let name = match &item.name {
                Some(name) => name.clone(),
                None => item
                    .source
                    .file_name_os()
                    .and_then(|name| name.to_str())
                    .map(PathBuf::from)
                    .ok_or_else(|| {
                        invalid_payload("Package payload file must have a UTF-8 filename")
                    })?,
            };
            validate_payload_name(&name, item.role)?;
            files.push(ResolvedPayloadFile {
                source: item.source.clone(),
                role: item.role,
                name,
            });
        }

        let mut destinations = std::collections::HashSet::new();
        for file in &files {
            let key = (file.role, package_path(&file.name));
            if !destinations.insert(key) {
                return Err(invalid_payload(format!(
                    "Duplicate {:?} payload destination: {}",
                    file.role,
                    file.name.display()
                )));
            }
        }

        for (role, destination) in &destinations {
            let mut parent = destination.as_str();
            while let Some((ancestor, _)) = parent.rsplit_once('/') {
                if destinations.contains(&(*role, ancestor.to_string())) {
                    return Err(invalid_payload(format!(
                        "{:?} payload destination conflicts with a nested file: {ancestor} and {destination}",
                        role
                    )));
                }
                parent = ancestor;
            }
        }

        Ok(files)
    }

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

fn collect_data_directory(
    root: &Path,
    directory: &Path,
    prefix: Option<&Path>,
    files: &mut Vec<ResolvedPayloadFile>,
) -> LivraisonResult<()> {
    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            return Err(invalid_payload(format!(
                "Symbolic links are not supported in package payloads: {}",
                path.display()
            )));
        }
        if file_type.is_dir() {
            collect_data_directory(root, &path, prefix, files)?;
        } else if file_type.is_file() {
            let relative_path = path
                .strip_prefix(root)
                .expect("directory entries are inside their root");
            let name = prefix
                .map(|prefix| prefix.join(relative_path))
                .unwrap_or_else(|| relative_path.to_path_buf());
            validate_payload_name(&name, PayloadRole::Data)?;
            files.push(ResolvedPayloadFile {
                source: FileRef::from_local(path),
                role: PayloadRole::Data,
                name,
            });
        } else {
            return Err(invalid_payload(format!(
                "Unsupported file type in package payload: {}",
                path.display()
            )));
        }
    }

    Ok(())
}

fn validate_payload_name(name: &Path, role: PayloadRole) -> LivraisonResult<()> {
    let components = name.components().collect::<Vec<_>>();
    if components.is_empty()
        || components
            .iter()
            .any(|component| !matches!(component, Component::Normal(_)))
        || (role == PayloadRole::Bin && components.len() != 1)
        || components
            .iter()
            .any(|component| component.as_os_str().to_str().is_none())
    {
        return Err(invalid_payload(format!(
            "Invalid {:?} payload name: {}",
            role,
            name.display()
        )));
    }
    Ok(())
}

pub(crate) fn package_path(path: &Path) -> String {
    path.components()
        .map(|component| {
            component
                .as_os_str()
                .to_str()
                .expect("payload names are validated as UTF-8")
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn invalid_payload(message: impl Into<String>) -> LivraisonError {
    io::Error::new(io::ErrorKind::InvalidInput, message.into()).into()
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
    fn rejects_file_and_nested_data_destinations_in_either_order() {
        let flat = PayloadFile::data(FileRef::from_text_and_name("config", "config".to_string()));
        let nested = PayloadFile::data(FileRef::from_text_and_name(
            "defaults.json",
            "{}".to_string(),
        ))
        .with_name("config/defaults.json");

        for payload_files in [vec![flat.clone(), nested.clone()], vec![nested, flat]] {
            let error = CommonOptions {
                payload_files,
                ..Default::default()
            }
            .resolve_payload_files()
            .unwrap_err();

            assert!(error.to_string().contains("conflicts with a nested file"));
        }
    }

    #[test]
    fn allows_case_sensitive_linux_payload_destinations() {
        let options = CommonOptions {
            payload_files: vec![
                PayloadFile::data(FileRef::from_text_and_name("Foo.json", "{}".to_string())),
                PayloadFile::data(FileRef::from_text_and_name("foo.json", "[]".to_string())),
            ],
            ..Default::default()
        };

        assert_eq!(options.resolve_payload_files().unwrap().len(), 2);
    }

    #[test]
    fn missing_linux_arch_error_lists_all_supported_options() {
        let error = CommonOptions::default().linux_arch().unwrap_err();

        assert!(
            error.to_string().contains("x64, arm64, or all"),
            "unexpected error: {error}"
        );
    }
}
