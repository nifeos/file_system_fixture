//! Runs the host-directory harness in `examples/host_directory.rs` against a fresh temporary
//! directory, then damages the staged image and checks that the harness says where.

#[path = "../examples/host_directory.rs"]
#[allow(dead_code)]
mod host_directory;

use std::path::PathBuf;

// Index exception (2026-12-01): an integration test that includes the example it runs.
/// A directory under the system's temporary directory, named for this process and `purpose`.
fn scratch(purpose: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "file_system_fixture-{}-{purpose}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    root
}

// Index exception (2026-12-01): an integration test that includes the example it runs.
// Under Miri, `src/tests.rs` runs the same plan and `verify` against a tree in memory.
#[test]
#[cfg_attr(
    miri,
    ignore = "reads and writes a host directory, which Miri isolation refuses"
)]
fn a_staged_host_directory_verifies_and_a_damaged_one_does_not() {
    let root = scratch("host");
    host_directory::stage(&root).unwrap();
    assert_eq!(host_directory::verify(&root), Ok(()));
    assert!(
        host_directory::stage(&root).is_err(),
        "staging refuses a directory with files in it"
    );

    std::fs::write(root.join("sub").join("inner"), b"not the body").unwrap();
    assert_eq!(
        host_directory::verify(&root),
        Err("sub/inner differs at byte 0".into())
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// Index exception (2026-12-01): an integration test that includes the example it runs.
#[cfg(unix)]
#[test]
#[cfg_attr(
    miri,
    ignore = "reads and writes a host directory, which Miri isolation refuses"
)]
fn a_link_in_place_of_an_entry_is_refused() {
    use std::fs;
    use std::os::unix::fs::symlink;

    let root = scratch("link");
    let aside = scratch("aside");
    host_directory::stage(&root).unwrap();
    fs::create_dir(&aside).unwrap();

    let inner = root.join("sub").join("inner");
    fs::rename(&inner, aside.join("inner")).unwrap();
    symlink(aside.join("inner"), &inner).unwrap();
    assert_eq!(
        host_directory::verify(&root),
        Err("sub/inner: is a symbolic link, and the image holds a regular file".into())
    );
    fs::remove_file(&inner).unwrap();
    fs::rename(aside.join("inner"), &inner).unwrap();
    assert_eq!(host_directory::verify(&root), Ok(()));

    let sub = root.join("sub");
    fs::rename(&sub, aside.join("sub")).unwrap();
    symlink(aside.join("sub"), &sub).unwrap();
    let report = host_directory::verify(&root).unwrap_err();
    assert!(
        report.starts_with("sub:") && report.ends_with("a directory"),
        "{report}"
    );
    fs::remove_file(&sub).unwrap();
    fs::rename(aside.join("sub"), &sub).unwrap();

    let motd = root.join("motd");
    fs::remove_file(&motd).unwrap();
    fs::create_dir(&motd).unwrap();
    assert_eq!(
        host_directory::verify(&root),
        Err("motd: is not a regular file".into())
    );
    fs::remove_dir_all(&root).unwrap();

    host_directory::stage(&root).unwrap();
    let link = aside.join("root");
    symlink(&root, &link).unwrap();
    assert_eq!(host_directory::verify(&link), Ok(()));
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&aside).unwrap();
}
