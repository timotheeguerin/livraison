use std::{fs, io, path::PathBuf};

use super::packer;
use crate::{
    LivraisonResult,
    actions::pack::{CommonOptions, LivraisonPacker, PayloadRole, package_path},
    msi::packer::{InstallerFile, MsiInstallerOptions},
};

#[derive(Debug, Default, Clone)]
pub struct MsiLivraisonPacker {}

impl LivraisonPacker for MsiLivraisonPacker {
    fn pack(&self, options: CommonOptions) -> LivraisonResult<()> {
        let out_file = options.out.join(options.name.clone()).with_extension("msi");
        let files = options
            .resolve_payload_files()?
            .iter()
            .map(|file| {
                let source_path = file.source.local_path().ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "MSI payload files must be local files",
                    )
                })?;
                let relative_path = match file.role {
                    PayloadRole::Bin => file.name.clone(),
                    PayloadRole::Data => PathBuf::from("data").join(&file.name),
                };
                Ok(InstallerFile {
                    install_path: PathBuf::from(package_path(&relative_path)),
                    source_path: source_path.to_path_buf(),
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
                files,
                ..Default::default()
            },
            &out_file,
        )?;
        Ok(())
    }
}
