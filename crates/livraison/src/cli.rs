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
        pack::{CommonOptions, LinuxArch, User, pack_for_target, validate_revision},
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
    /// Target format: `msi`, `deb`, `rpm`, or `pkg` (macOS installer)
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

    /// Binary files
    #[arg(long)]
    bin_file: Vec<String>,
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
                    bin_files: pack_args
                        .bin_file
                        .iter()
                        .map(FileRef::from_local)
                        .collect::<Vec<FileRef>>(),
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
