use std::{fs, sync::LazyLock};
use test_macros::require_command;
mod test_utils;
use test_utils::{TestTempDir, exec};

use livraison::{
    common::FileRef,
    rpm::{
        metadata::{RpmMetadata, User},
        package::{DataFile, RpmPackage},
    },
};

pub static TESTDIR: LazyLock<TestTempDir> = LazyLock::new(|| {
    let dir = TestTempDir::new("rpm");
    dir.delete().expect("Worked");
    dir
});

fn ask_rpm_for_field(target: &str, format: &str) -> String {
    let output = exec("rpm", &["-qp", "--queryformat", format, target]);
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn mk_metadata() -> RpmMetadata {
    RpmMetadata {
        name: "test".to_string(),
        version: "1.0.0".to_string(),
        release: "1".to_string(),
        summary: "Great test package".to_string(),
        description: "Great test package\nWith nice description".to_string(),
        license: "MIT".to_string(),
        arch: "noarch".to_string(),
        packager: User {
            name: "John Smith".to_string(),
            email: "john.smith@example.com".to_string(),
        },
    }
}

fn write_package(dir_name: &str, pkg: &RpmPackage) -> std::path::PathBuf {
    let dir = TESTDIR.mkdir(dir_name).expect("Worked");
    let target_path_buf = dir.join("test.rpm");
    let file = fs::File::create(&target_path_buf).unwrap();
    pkg.write(file).unwrap();
    target_path_buf
}

#[require_command("rpm")]
#[test]
fn pack_rpm_installs_executable_for_selected_architecture() {
    let dir = TESTDIR.mkdir("pack").unwrap();
    let binary = dir.join("test-tool");
    fs::write(&binary, "#!/bin/sh\necho hello\n").unwrap();
    let data_dir = dir.join("resources");
    fs::create_dir_all(data_dir.join("nested")).unwrap();
    fs::write(data_dir.join("nested/message.txt"), "hello").unwrap();

    for (arch, expected_arch) in [("x64", "x86_64"), ("arm64", "aarch64"), ("all", "noarch")] {
        let out = dir.join(arch);
        let result = exec(
            env!("CARGO_BIN_EXE_livraison"),
            &[
                "pack",
                "--target",
                "rpm",
                "--name",
                "test-tool",
                "--arch",
                arch,
                "--revision",
                "3",
                "--license",
                "MIT",
                "--bin-file",
                binary.to_str().unwrap(),
                "--bin-name",
                "renamed-tool",
                "--data",
                data_dir.to_str().unwrap(),
                "--out",
                out.to_str().unwrap(),
            ],
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );

        let package = out.join("test-tool.rpm");
        let target = package.to_str().unwrap();
        assert_eq!(ask_rpm_for_field(target, "%{ARCH}"), expected_arch);
        assert_eq!(ask_rpm_for_field(target, "%{RELEASE}"), "3");
        assert_eq!(ask_rpm_for_field(target, "%{LICENSE}"), "MIT");
        assert_eq!(
            ask_rpm_for_field(target, "[%{FILENAMES} %{FILEMODES:perms}\\n]"),
            "/usr/share/test-tool drwxr-xr-x\n/usr/share/test-tool/nested drwxr-xr-x\n/usr/bin/renamed-tool -rwxr-xr-x\n/usr/share/test-tool/nested/message.txt -rw-r--r--"
        );
    }
}

#[require_command("rpm")]
#[test]
fn check_rpm_retrieve_information() {
    let metadata = mk_metadata();
    let pkg = RpmPackage {
        metadata: metadata.clone(),
        files: vec![DataFile::new(
            "/usr/local/bin/test",
            FileRef::from_text("#!/bin/sh\necho hello\n").with_mode(0o100755),
        )],
    };
    let target_path_buf = write_package("query", &pkg);
    let target = target_path_buf.to_str().unwrap();

    assert_eq!(ask_rpm_for_field(target, "%{NAME}"), metadata.name);
    assert_eq!(ask_rpm_for_field(target, "%{VERSION}"), metadata.version);
    assert_eq!(ask_rpm_for_field(target, "%{RELEASE}"), metadata.release);
    assert_eq!(ask_rpm_for_field(target, "%{ARCH}"), metadata.arch);
    assert_eq!(ask_rpm_for_field(target, "%{LICENSE}"), metadata.license);
    assert_eq!(ask_rpm_for_field(target, "%{SUMMARY}"), metadata.summary);
    assert_eq!(
        ask_rpm_for_field(target, "%{DESCRIPTION}"),
        metadata.description
    );
    assert_eq!(
        ask_rpm_for_field(target, "%{PACKAGER}"),
        format!("{} <{}>", metadata.packager.name, metadata.packager.email)
    );
}

#[require_command("rpm")]
#[test]
fn check_rpm_lists_payload_files() {
    let pkg = RpmPackage {
        metadata: mk_metadata(),
        files: vec![
            DataFile::new(
                "/usr/local/bin/test",
                FileRef::from_text("#!/bin/sh\necho hello\n").with_mode(0o100755),
            ),
            DataFile::new(
                "/usr/local/bin/other",
                FileRef::from_text("#!/bin/sh\necho other\n").with_mode(0o100755),
            ),
        ],
    };
    let target_path_buf = write_package("files", &pkg);
    let target = target_path_buf.to_str().unwrap();

    let output = exec("rpm", &["-qlp", target]);
    let listing = String::from_utf8(output.stdout).unwrap();
    assert!(
        listing.contains("/usr/local/bin/test"),
        "listing was: {listing}"
    );
    assert!(
        listing.contains("/usr/local/bin/other"),
        "listing was: {listing}"
    );
}

#[require_command("rpm")]
#[test]
fn check_rpm_header_digest_is_valid() {
    let pkg = RpmPackage {
        metadata: mk_metadata(),
        files: vec![DataFile::new(
            "/usr/local/bin/test",
            FileRef::from_text("#!/bin/sh\necho hello\n").with_mode(0o100755),
        )],
    };
    let target_path_buf = write_package("digest", &pkg);
    let target = target_path_buf.to_str().unwrap();

    // `rpm -K` verifies the header and payload SHA256 digests. Without a GPG
    // key it reports missing signatures but must not report a digest failure.
    let output = exec("rpm", &["-Kv", target]);
    let report = String::from_utf8(output.stdout).unwrap();
    assert!(
        report.contains("Header SHA256 digest: OK"),
        "checksig report was: {report}"
    );
    assert!(
        report.contains("Payload SHA256 digest: OK"),
        "checksig report was: {report}"
    );
}
