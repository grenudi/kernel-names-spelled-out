//! The test of the experiment: the panel driver built with its own names abbreviated and built with
//! them spelled out is the same machine code. It builds both against the kernel tree named by
//! KERNEL_TREE (a tree at the proven kernel's tag, configured with its config and modules_prepare'd),
//! with that tree's own make, ARCH=arm64 and LLVM=1, as the proven kernel was built.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use kernel_names_spelled_out::{first_difference, read_machine_image};

const MODULE_FILE: &str = "panel-samsung-s6e3fa5.ko";

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn kernel_tree() -> PathBuf {
    let tree = std::env::var_os("KERNEL_TREE").map(PathBuf::from).expect(
        "KERNEL_TREE names the prepared kernel tree the driver is built against (see README.md)",
    );
    assert!(
        tree.join("include/generated/utsrelease.h").is_file(),
        "{}: not a prepared kernel tree (make modules_prepare first)",
        tree.display()
    );
    tree
}

/// The two tests build in the same directories; one make at a time.
static ONE_BUILD_AT_A_TIME: Mutex<()> = Mutex::new(());

fn build_module(kernel_tree: &Path, driver_directory: &Path) -> PathBuf {
    let _one_build = ONE_BUILD_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    assert!(
        driver_directory.join("panel-samsung-s6e3fa5.c").is_file(),
        "{}: the driver is not there",
        driver_directory.display()
    );
    let status = Command::new("make")
        .arg("-C")
        .arg(kernel_tree)
        .arg("ARCH=arm64")
        .arg("LLVM=1")
        .arg(format!("M={}", driver_directory.display()))
        .arg("KBUILD_MODPOST_WARN=1")
        .arg("modules")
        .status()
        .expect("make runs");
    assert!(status.success(), "{}: the module did not build", driver_directory.display());
    driver_directory.join(MODULE_FILE)
}

#[test]
fn the_spelled_out_driver_is_the_same_machine_code_as_the_abbreviated_one() {
    let kernel_tree = kernel_tree();
    let abbreviated = build_module(&kernel_tree, &repository().join("driver/abbreviated"));
    let spelled_out = build_module(&kernel_tree, &repository().join("driver/spelled-out"));

    let abbreviated = read_machine_image(&abbreviated).unwrap();
    let spelled_out = read_machine_image(&spelled_out).unwrap();

    assert!(abbreviated.loaded_sections.contains_key(".text"), "no .text read");
    assert_eq!(first_difference(&abbreviated, &spelled_out), None);
}

#[test]
fn a_changed_byte_or_relocation_is_found() {
    let kernel_tree = kernel_tree();
    let abbreviated = build_module(&kernel_tree, &repository().join("driver/abbreviated"));
    let image = read_machine_image(&abbreviated).unwrap();
    assert_eq!(first_difference(&image, &image), None);

    let mut one_byte_changed = image.clone();
    let text = one_byte_changed.loaded_sections.get_mut(".text").unwrap();
    text.bytes[0] ^= 1;
    assert!(first_difference(&image, &one_byte_changed).is_some());

    let mut one_relocation_changed = image.clone();
    let text = one_relocation_changed.loaded_sections.get_mut(".text").unwrap();
    text.relocations[0].addend += 4;
    assert!(first_difference(&image, &one_relocation_changed).is_some());
}
