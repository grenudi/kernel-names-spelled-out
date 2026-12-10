//! The failing test the phone answers: the spelled-out module was the one loaded on the Pixel 2 during a
//! run. It reads a copy of that run's /proc/kallsyms (named by PHONE_RUN_KALLSYMS, kept by the walleye
//! lane), which lists a loaded module's own functions by name with the module's name beside them. That
//! the panel was bound and the display came up is the walleye lane's own check, display-boot-clean.
//!
//! Not run: the author called the phone run off on 2026-12-10 ("ok, no need for the phone run"); the
//! test is kept as written, ignored.

use std::path::PathBuf;

const MODULE: &str = "[panel_samsung_s6e3fa5]";
/// The function the kernel calls to bind the driver to the panel, as the spelled-out driver names it.
const SPELLED_OUT_BIND: &str = "c_ssp_btd__callback__samsung_s6e3fa5_panel__bind_to_device";
/// The same function as the abbreviated driver names it.
const ABBREVIATED_BIND: &str = "s6e3fa5_probe";

#[test]
#[ignore = "not run: the author called the phone run off on 2026-12-10"]
fn the_phone_ran_the_spelled_out_module() {
    let kallsyms = std::env::var_os("PHONE_RUN_KALLSYMS").map(PathBuf::from).expect(
        "PHONE_RUN_KALLSYMS names a copy of /proc/kallsyms from a run with the spelled-out module loaded (backlog kns-phone-one-boot)",
    );
    let text = std::fs::read_to_string(&kallsyms).unwrap();
    let names_of_the_module: Vec<&str> = text
        .lines()
        .filter(|line| line.ends_with(MODULE))
        .filter_map(|line| line.split_whitespace().nth(2))
        .collect();
    assert!(!names_of_the_module.is_empty(), "{}: the panel module was not loaded", kallsyms.display());
    assert!(names_of_the_module.contains(&SPELLED_OUT_BIND), "the spelled-out driver's names are not there");
    assert!(!names_of_the_module.contains(&ABBREVIATED_BIND), "the abbreviated driver was the one loaded");
}
