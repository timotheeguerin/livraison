use std::{fs, io};

use super::packer;
use crate::{
    LivraisonResult,
    actions::pack::{CommonOptions, LivraisonPacker},
    msi::packer::{BinaryFile, MsiInstallerOptions},
};

#[derive(Debug, Default, Clone)]
pub struct MsiLivraisonPacker {}

impl LivraisonPacker for MsiLivraisonPacker {
    fn pack(&self, options: CommonOptions) -> LivraisonResult<()> {
        let out_file = options.out.join(options.name.clone()).with_extension("msi");
        let binaries = options
            .bin_files
            .iter()
            .map(|file| {
                let path = file.local_path().ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "MSI binaries must be local files",
                    )
                })?;
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidInput,
                            format!("Invalid MSI binary filename: {}", path.display()),
                        )
                    })?;
                Ok(BinaryFile {
                    name: name.to_string(),
                    path: path.to_path_buf(),
                })
            })
            .collect::<io::Result<Vec<_>>>()?;
        fs::create_dir_all(options.out)?;
        packer::pack(
            MsiInstallerOptions {
                name: options.name.clone(),
                bundle_name: options.name.clone(),
                version: match options.version {
                    Some(v) => v,
                    None => "0.0.0".to_string(),
                },
                description: options.description.unwrap_or("No description.".to_string()),
                author: match options.author {
                    Some(author) => author.name,
                    None => "Unknown".to_string(),
                },
                binaries: Some(binaries),
                ..Default::default()
            },
            &out_file,
        )?;
        Ok(())
    }
}
