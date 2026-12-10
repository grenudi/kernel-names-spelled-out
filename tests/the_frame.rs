//! Every spelled-out name keeps the frame: its abbreviation is the initials of the rest, its kind is
//! one of the frame's, and a file-scope name names the driver as its domain.

use kernel_names_spelled_out::frame::{RENAMES, frame_broken_by};

#[test]
fn every_spelled_out_name_keeps_the_frame() {
    let broken: Vec<String> = RENAMES.iter().filter_map(|rename| frame_broken_by(rename.spelled_out)).collect();
    assert_eq!(broken, Vec::<String>::new());
}

#[test]
fn a_name_whose_abbreviation_is_not_its_initials_breaks_the_frame() {
    assert!(frame_broken_by("x_ds__object__driver_state").is_some());
    assert!(frame_broken_by("o_ds__thing__driver_state").is_some());
    assert!(frame_broken_by("ctx").is_some());
    assert!(frame_broken_by("o_ds__object__driver_state").is_none());
}
