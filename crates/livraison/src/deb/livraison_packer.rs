use std::fs;

use crate::{
    LivraisonResult,
    actions::pack::{CommonOptions, LinuxArch, LivraisonPacker, PayloadRole, package_path},
    deb::{
        control::{Control, User},
        package::{DataFile, DebPackage},
    },
};

#[derive(Debug, Default, Clone)]
pub struct DebLivraisonPacker {}

impl LivraisonPacker for DebLivraisonPacker {
    fn pack(&self, options: CommonOptions) -> LivraisonResult<()> {
        let payload_files = options.resolve_payload_files()?;
        let architecture = match options.linux_arch()? {
            LinuxArch::X64 => "amd64",
            LinuxArch::Arm64 => "arm64",
            LinuxArch::All => "all",
        };
        let revision = options.package_revision()?.to_string();
        let control = Control {
            package: options.name.clone(),
            version: options.version.unwrap_or("1.0.0".to_string()),
            revision: Some(revision),
            description: options.description.unwrap_or("No description.".to_string()),
            architecture: architecture.to_string(),
            maintainer: match options.author {
                Some(author) => User {
                    name: author.name,
                    email: author.email,
                },
                None => User {
                    name: "Unknown".to_string(),
                    email: "unknown@unknown.com".to_string(),
                },
            },
            ..Default::default()
        };

        let pkg = DebPackage {
            control: control.clone(),
            files: Some(
                payload_files
                    .iter()
                    .map(|file| {
                        let name = package_path(&file.name);
                        let (dest, source) = match file.role {
                            PayloadRole::Bin => (
                                format!("/usr/bin/{name}"),
                                file.source.clone().with_mode(0o755),
                            ),
                            PayloadRole::Data => (
                                format!("/usr/share/{}/{name}", options.name),
                                file.source.clone(),
                            ),
                        };
                        DataFile::new(dest, source)
                    })
                    .collect::<Vec<DataFile>>(),
            ),
            conf_files: None,
        };
        let out_file = options.out.join(options.name.clone()).with_extension("deb");
        fs::create_dir_all(options.out)?;

        let file = fs::File::create(&out_file)?;
        pkg.write(file)?;

        println!("Created DEB package at: {}", out_file.to_string_lossy());
        println!("Control: {:#?}", control.write());
        println!("Included files:");
        if let Some(files) = &pkg.files {
            for file in files {
                println!(" {:#?}", file.get_dest());
            }
        } else {
            println!(" No files included.");
        }
        Ok(())
    }
}
