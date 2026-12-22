use std::{
    fs,
    io::{Cursor, Read},
    path::PathBuf,
    sync::LazyLock,
};
mod test_utils;
use test_utils::TestTempDir;

use livraison::{LivraisonError, cli::run_cli};
use msi_installer::tables::{Entity, File, Property};

pub static TESTDIR: LazyLock<TestTempDir> = LazyLock::new(|| {
    let dir = TestTempDir::new("msi");
    dir.delete().expect("Worked");
    dir
});

#[test]
fn basic_msi() {
    let dir = TESTDIR.mkdir("basic").expect("Worked");
    let binary = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/msi/test-bin.txt");
    run_cli([
        "livraison",
        "pack",
        "--target",
        "msi",
        "--name",
        "basic",
        "--version",
        "1.0.0",
        "--publisher",
        "Microsoft",
        "--bin-file",
        binary.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ])
    .unwrap();

    let mut package = msi::open(dir.join("basic.msi")).unwrap();
    assert!(
        Property::list(&mut package)
            .unwrap()
            .iter()
            .any(|property| {
                property.property == "Manufacturer" && property.value == "Microsoft"
            })
    );
    let files = File::list(&mut package).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].filename, "test-bin.txt");
    let mut cabinet_data = Vec::new();
    let media = package
        .select_rows(msi::Select::table("Media"))
        .unwrap()
        .next()
        .unwrap();
    let stream = media["Cabinet"]
        .as_str()
        .unwrap()
        .strip_prefix('#')
        .unwrap();
    package
        .read_stream(stream)
        .unwrap()
        .read_to_end(&mut cabinet_data)
        .unwrap();
    let mut cabinet = cab::Cabinet::new(Cursor::new(cabinet_data)).unwrap();
    let mut payload = Vec::new();
    cabinet
        .read_file(&files[0].file)
        .unwrap()
        .read_to_end(&mut payload)
        .unwrap();
    assert_eq!(payload, fs::read(binary).unwrap());
}

#[test]
fn rejects_msi_version_outside_windows_range() {
    let dir = TESTDIR.mkdir("invalid-version").unwrap();
    fs::create_dir_all(&dir).unwrap();
    let existing_msi = dir.join("invalid.msi");
    let existing_contents = b"preserve existing installer";
    fs::write(&existing_msi, existing_contents).unwrap();
    let result = run_cli([
        "livraison",
        "pack",
        "--target",
        "msi",
        "--name",
        "invalid",
        "--version",
        "1.256.0",
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert!(matches!(
        result,
        Err(LivraisonError::Io(error)) if error.kind() == std::io::ErrorKind::InvalidInput
    ));
    assert_eq!(fs::read(existing_msi).unwrap(), existing_contents);
}
