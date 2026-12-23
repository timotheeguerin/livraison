use std::{
    env::{self},
    ffi::OsString,
    fmt::Debug,
    io,
    path::PathBuf,
};

use clap::{Args, Parser, Subcommand};

use crate::{
    LivraisonResult,
    actions::{
        pack::{CommonOptions, LinuxArch, PayloadFile, User, pack_for_target, validate_revision},
        script::{ScriptArgs, create_script},
    },
    common::FileRef,
};
// use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct AppArgs {
    #[clap(flatten)]
    global_opts: GlobalOpts,

    #[clap(subcommand)]
    command: Command,
}

#[derive(Debug, Args)]
struct GlobalOpts {
    /// Enable debug mode
    #[arg(long, default_value_t = false)]
    debug: bool,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Create a new package
    Pack(PackArgs),
    /// Create an installer script
    Script(ScriptArgs),
}

#[derive(Debug, Args)]
struct PackArgs {
    /// Target
    #[arg(short, long)]
    target: String,

    /// Name of the bundle
    #[arg(short, long)]
    name: String,

    /// Product version
    #[arg(long)]
    version: Option<String>,

    /// Product description
    #[arg(long)]
    description: Option<String>,

    /// Product publisher (MSI only)
    #[arg(long)]
    publisher: Option<String>,

    /// Architecture of the binaries (required for DEB and RPM)
    #[arg(long, value_enum, required_if_eq_any([("target", "deb"), ("target", "rpm")]))]
    arch: Option<LinuxArch>,

    /// Debian revision or RPM release (defaults to 1)
    #[arg(long, value_parser = |value: &str| validate_revision(value).map(str::to_owned))]
    revision: Option<String>,

    /// RPM package license (defaults to Unknown)
    #[arg(long)]
    license: Option<String>,

    /// Output file path
    #[arg(short, long)]
    out: Option<String>,

    /// Binary file to include. Repeat to add more binaries.
    #[arg(long, value_name = "PATH")]
    bin_file: Vec<String>,

    /// Installed name for each --bin-file, in the same order (must be provided for every binary)
    #[arg(long, value_name = "NAME")]
    bin_name: Vec<String>,

    /// Data file or directory to include (directories are included recursively)
    #[arg(long, value_name = "PATH")]
    data: Vec<PathBuf>,
}

pub fn run_cli<I, T>(args: I) -> LivraisonResult<()>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
    I: std::fmt::Debug,
{
    let cwd = env::current_dir()?;
    let args = AppArgs::parse_from(args);
    match args.command {
        Command::Pack(pack_args) => {
            if pack_args.publisher.is_some() && pack_args.target != "msi" {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "--publisher is only supported for the msi target",
                )
                .into());
            }
            if !pack_args.bin_name.is_empty()
                && pack_args.bin_name.len() != pack_args.bin_file.len()
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "When using --bin-name, provide one name for every --bin-file in the same order",
                )
                .into());
            }
            let payload_files = pack_args
                .bin_file
                .iter()
                .enumerate()
                .map(|(index, path)| {
                    let file = PayloadFile::binary(FileRef::from_local(path));
                    match pack_args.bin_name.get(index) {
                        Some(name) => file.with_name(name.as_str()),
                        None => file,
                    }
                })
                .chain(
                    pack_args
                        .data
                        .iter()
                        .cloned()
                        .map(|path| PayloadFile::data(FileRef::from_local(path))),
                )
                .collect();
            pack_for_target(
                pack_args.target,
                CommonOptions {
                    name: pack_args.name,
                    version: pack_args.version,
                    description: pack_args.description,
                    arch: pack_args.arch,
                    revision: pack_args.revision,
                    license: pack_args.license,
                    author: pack_args.publisher.map(|name| User {
                        name,
                        ..Default::default()
                    }),
                    payload_files,
                    out: match pack_args.out {
                        Some(out) => PathBuf::from(out),
                        None => cwd.join("dist"),
                    },
                },
            )?;
        }
        Command::Script(args) => create_script(args)?,
    }

    Ok(())
}
