use std::{
    fs,
    io::{Cursor, Read},
    path::PathBuf,
    sync::LazyLock,
};
mod test_utils;
use test_utils::TestTempDir;

use livraison::{LivraisonError, cli::run_cli};
use msi_installer::tables::{Directory, Entity, File, Property};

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
fn packages_renamed_binaries_and_nested_data_files() {
    let dir = TESTDIR.mkdir("payload-roles").expect("Worked");
    let binary = dir.join("build=debug").join("source.exe");
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    fs::write(&binary, b"binary").unwrap();
    let data_dir = dir.join("resources");
    fs::create_dir_all(data_dir.join("one")).unwrap();
    fs::create_dir_all(data_dir.join("two")).unwrap();
    fs::write(data_dir.join("one/shared.txt"), b"one").unwrap();
    fs::write(data_dir.join("two/shared.txt"), b"two").unwrap();

    run_cli([
        "livraison",
        "pack",
        "--target",
        "msi",
        "--name",
        "payload-roles",
        "--publisher",
        "Example",
        "--bin-file",
        binary.to_str().unwrap(),
        "--bin-name",
        "tool.exe",
        "--data",
        data_dir.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ])
    .unwrap();

    let mut package = msi::open(dir.join("payload-roles.msi")).unwrap();
    let files = File::list(&mut package).unwrap();
    assert_eq!(
        files
            .iter()
            .map(|file| file.filename.as_str())
            .collect::<Vec<_>>(),
        ["tool.exe", "shared.txt", "shared.txt"]
    );

    let directories = Directory::list(&mut package).unwrap();
    let data = directories
        .iter()
        .find(|directory| directory.default_dir == "data")
        .expect("data directory exists");
    for subdirectory in ["one", "two"] {
        assert!(
            directories.iter().any(|directory| {
                directory.default_dir == subdirectory
                    && directory.parent.as_deref() == Some(data.directory.as_str())
            }),
            "missing {subdirectory} under data"
        );
    }
}

#[test]
fn rejects_partial_binary_name_overrides() {
    let dir = TESTDIR.mkdir("partial-bin-names").expect("Worked");
    let first = dir.join("first.exe");
    let second = dir.join("second.exe");
    fs::write(&first, b"first").unwrap();
    fs::write(&second, b"second").unwrap();

    let result = run_cli([
        "livraison",
        "pack",
        "--target",
        "msi",
        "--name",
        "partial-bin-names",
        "--bin-file",
        first.to_str().unwrap(),
        "--bin-file",
        second.to_str().unwrap(),
        "--bin-name",
        "renamed.exe",
        "--out",
        dir.to_str().unwrap(),
    ]);

    assert!(matches!(
        result,
        Err(LivraisonError::Io(error)) if error.kind() == std::io::ErrorKind::InvalidInput
    ));
    assert!(!dir.join("partial-bin-names.msi").exists());
}

// Windows cannot create these names, so exercise the cross-build case on Unix.
#[cfg(unix)]
#[test]
fn rejects_windows_invalid_characters_in_data_paths() {
    for (index, reserved) in ['|', ':', '?', '*'].into_iter().enumerate() {
        let dirname = format!("reserved-path-{index}");
        let dir = TESTDIR.mkdir(&dirname).unwrap();
        let data_dir = dir.join("data");
        let nested = data_dir.join(format!("cache{reserved}name"));
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("entry.json"), b"{}").unwrap();

        let result = run_cli([
            "livraison",
            "pack",
            "--target",
            "msi",
            "--name",
            "reserved-path",
            "--data",
            data_dir.to_str().unwrap(),
            "--out",
            dir.to_str().unwrap(),
        ]);

        assert!(
            matches!(
                &result,
                Err(LivraisonError::Io(error))
                    if error.kind() == std::io::ErrorKind::InvalidInput
            ),
            "expected rejection for {reserved:?}, got {result:?}"
        );
    }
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
