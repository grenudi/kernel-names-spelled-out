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

/// The module the proven kernel ships, taken out of its ramdisk, named by SHIPPED_MODULE: the
/// abbreviated build here is the same machine code, so this build stands for what the phone runs. The one
/// difference an out-of-tree build makes is said, not ignored: modpost writes `intree=Y` only into a
/// module built inside the kernel's tree.
#[test]
fn the_abbreviated_build_is_the_module_the_proven_kernel_ships() {
    let shipped = std::env::var_os("SHIPPED_MODULE").map(PathBuf::from).expect(
        "SHIPPED_MODULE names panel-samsung-s6e3fa5.ko taken out of the proven kernel's ramdisk (see README.md)",
    );
    let kernel_tree = kernel_tree();
    assert!(
        kernel_tree.join("Module.symvers").is_file(),
        "{}: no Module.symvers - build the kernel's modules there first, or modpost cannot say what the module depends on",
        kernel_tree.display()
    );
    let abbreviated = build_module(&kernel_tree, &repository().join("driver/abbreviated"));
    let mut built_here = read_machine_image(&abbreviated).unwrap();
    let mut shipped = read_machine_image(&shipped).unwrap();

    let mut modinfo_built_here = module_information(built_here.loaded_sections.remove(".modinfo"));
    modinfo_built_here.push("intree=Y".to_string());
    modinfo_built_here.sort();
    let mut modinfo_shipped = module_information(shipped.loaded_sections.remove(".modinfo"));
    modinfo_shipped.sort();
    assert_eq!(modinfo_built_here, modinfo_shipped);
    assert_eq!(first_difference(&built_here, &shipped), None);
}

/// The `key=value` entries of a module's .modinfo section.
fn module_information(section: Option<kernel_names_spelled_out::LoadedSection>) -> Vec<String> {
    let section = section.expect("a module has a .modinfo section");
    section
        .bytes
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .map(|entry| String::from_utf8_lossy(entry).into_owned())
        .collect()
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
