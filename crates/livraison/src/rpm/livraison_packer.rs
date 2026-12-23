use std::{collections::BTreeSet, fs, path::Path};

use crate::{
    LivraisonResult,
    actions::pack::{
        CommonOptions, LinuxArch, LivraisonPacker, PayloadRole, ResolvedPayloadFile, package_path,
    },
    common::FileRef,
    rpm::{
        metadata::{RpmMetadata, User},
        package::{DataFile, RpmPackage},
    },
};

fn source_with_role_mode(file: &ResolvedPayloadFile) -> FileRef {
    let mode = match file.role {
        PayloadRole::Bin => 0o100755,
        PayloadRole::Data => file.source.get_mode().unwrap_or(0o644),
    };
    file.source.clone().with_mode(mode)
}

#[derive(Debug, Default, Clone)]
pub struct RpmLivraisonPacker {}

impl LivraisonPacker for RpmLivraisonPacker {
    fn pack(&self, options: CommonOptions) -> LivraisonResult<()> {
        let payload_files = options.resolve_payload_files()?;
        let arch = match options.linux_arch()? {
            LinuxArch::X64 => "x86_64",
            LinuxArch::Arm64 => "aarch64",
            LinuxArch::All => "noarch",
        };
        let release = options.package_revision()?.to_string();
        let description = options
            .description
            .clone()
            .unwrap_or_else(|| "No description.".to_string());

        let metadata = RpmMetadata {
            name: options.name.clone(),
            version: options.version.unwrap_or_else(|| "1.0.0".to_string()),
            release,
            // RPM requires a non-empty summary; fall back to the first line of
            // the description.
            summary: description.lines().next().unwrap_or("").to_string(),
            description,
            license: options.license.unwrap_or_else(|| "Unknown".to_string()),
            arch: arch.to_string(),
            packager: match options.author {
                Some(author) => User {
                    name: author.name,
                    email: author.email,
                },
                None => User::default(),
            },
        };

        let data_root = format!("/usr/share/{}", options.name);
        let mut data_directories = BTreeSet::new();
        let mut payload = Vec::new();
        for file in &payload_files {
            let path = package_path(&file.name);
            let dest = match file.role {
                PayloadRole::Bin => format!("/usr/bin/{path}"),
                PayloadRole::Data => {
                    let mut dir = data_root.clone();
                    data_directories.insert(dir.clone());
                    for component in file.name.parent().into_iter().flat_map(Path::components) {
                        dir = format!("{dir}/{}", package_path(Path::new(&component)));
                        data_directories.insert(dir.clone());
                    }
                    format!("{data_root}/{path}")
                }
            };
            payload.push(DataFile::new(dest, source_with_role_mode(file)));
        }

        // Own the package-specific data directories so uninstall removes them.
        let mut files = data_directories
            .into_iter()
            .map(DataFile::directory)
            .collect::<Vec<_>>();
        files.extend(payload);

        let pkg = RpmPackage {
            metadata: metadata.clone(),
            files,
        };

        let out_file = options.out.join(&options.name).with_extension("rpm");
        fs::create_dir_all(&options.out)?;

        let file = fs::File::create(&out_file)?;
        pkg.write(file)?;

        println!("Created RPM package at: {}", out_file.to_string_lossy());
        println!("  Name: {}", metadata.name);
        println!("  Version: {}-{}", metadata.version, metadata.release);
        println!("  Arch: {}", metadata.arch);
        println!("Included files:");
        if pkg.files.is_empty() {
            println!("  No files included.");
        } else {
            for file in &pkg.files {
                println!("  {}", file.get_dest());
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_files_default_to_non_executable_mode_and_preserve_explicit_modes() {
        let data = |source: FileRef| ResolvedPayloadFile {
            source,
            role: PayloadRole::Data,
            name: "data.txt".into(),
        };
        let in_memory = FileRef::from_text_and_name("data.txt", "content".to_string());

        assert_eq!(
            source_with_role_mode(&data(in_memory.clone())).get_mode(),
            Some(0o644)
        );
        assert_eq!(
            source_with_role_mode(&data(in_memory.with_mode(0o600))).get_mode(),
            Some(0o600)
        );
    }
}
