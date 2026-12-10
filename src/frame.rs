//! The naming frame and the driver's renames under it.
//!
//! A name is `ABBR__KIND__DOMAIN__PURPOSE` when it reaches beyond a function (file scope), and
//! `ABBR__KIND__PURPOSE` when C already scopes it (a field to its record, a parameter or local to its
//! function) - as agents are ABBR--ROLE--DOMAIN--PURPOSE, the domain written where a name leaves its
//! scope. C allows no `-`, so parts are split by `__` and words by `_`. ABBR is the initials of each
//! later part's words, the parts' initials joined by `_`; an abbreviation from a standard or a datasheet
//! (DSI, DRM, GPIO) is spelled out in the words and so comes back as the initials; a part number
//! (s6e3fa5) is the datasheet's own name, kept whole as one word. KIND is one word of a closed list.
//!
//! The groups are short answers to three of the eleven questions every thing answers (one-research,
//! decision 2026-12-10-a-name-answers-what-whose-why): KIND to "What are you?", grouped under the thing's
//! nature; DOMAIN to "Who answers for you?"; PURPOSE to "Why are you here?". The other questions are
//! answered by the compiler, the history and the tests, not by the name.

/// A nature of thing a name in a driver can have: four of the seven (actor, place and a wish written
/// down are not natures a driver's names take).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    ThingThatRuns,
    ThingAtRest,
    ThingThatArrives,
    Evidence,
}

/// The kinds a name may say, each with its nature and what it means.
pub const KINDS: &[(&str, Nature, &str)] = &[
    ("callback", Nature::ThingThatRuns, "a function the kernel calls, through a table or registration this driver hands it"),
    ("step", Nature::ThingThatRuns, "a function only this driver calls"),
    ("conversion", Nature::ThingThatRuns, "a function that finds one object from another"),
    ("record", Nature::ThingAtRest, "a structure type"),
    ("table", Nature::ThingAtRest, "a constant table handed to the kernel"),
    ("constant", Nature::ThingAtRest, "a constant value"),
    ("registration", Nature::ThingAtRest, "the driver handed to its bus"),
    ("array", Nature::ThingAtRest, "several values of one kind side by side"),
    ("object", Nature::ThingThatArrives, "a kernel object, embedded or pointed to"),
    ("context", Nature::ThingThatArrives, "state carried across several calls"),
    ("error_code", Nature::Evidence, "zero or a negative errno"),
    ("level", Nature::Evidence, "a quantity on a scale with no unit"),
];

/// The domain of every file-scope name of the driver.
pub const DRIVER_DOMAIN: &str = "samsung_s6e3fa5_panel";

/// Where a name is declared, how the renaming tool is pointed at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Declaration {
    /// The line of its declaration in the abbreviated file; the tool is pointed at the name there.
    AtLine(usize),
    /// A structure tag, which clang-refactor renames only by its qualified name.
    StructureTag,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rename {
    pub abbreviated: &'static str,
    pub declaration: Declaration,
    pub spelled_out: &'static str,
}

const fn at(line: usize, abbreviated: &'static str, spelled_out: &'static str) -> Rename {
    Rename { abbreviated, declaration: Declaration::AtLine(line), spelled_out }
}

const DRIVER_STATE: &str = "o_ds__object__driver_state";
const PANEL: &str = "o_drmp__object__direct_rendering_manager_panel";
const DEVICE: &str = "o_d__object__device";
const RESULT: &str = "ec_r__error_code__result";
const COMMAND_SEQUENCE: &str = "c_dsics__context__display_serial_interface_command_sequence";
const DISPLAY_SERIAL_INTERFACE_DEVICE: &str = "o_dsid__object__display_serial_interface_device";

/// Every name the driver owns, with its line in driver/abbreviated/panel-samsung-s6e3fa5.c.
/// The names other code depends on - the compatible, the driver's name, the supply and GPIO names,
/// the kernel's own functions, types and fields - are not here: they are the driver's boundary.
pub const RENAMES: &[Rename] = &[
    Rename {
        abbreviated: "s6e3fa5",
        declaration: Declaration::StructureTag,
        spelled_out: "r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state",
    },
    at(26, "panel", PANEL),
    at(27, "dsi", DISPLAY_SERIAL_INTERFACE_DEVICE),
    at(28, "supplies", "a_ps__array__power_supplies"),
    at(29, "reset_gpio", "o_rgpio__object__reset_general_purpose_input_output"),
    at(32, "to_s6e3fa5", "c_ssp_dsfp__conversion__samsung_s6e3fa5_panel__driver_state_from_panel"),
    at(32, "panel", PANEL),
    at(41, "s6e3fa5_reset", "s_ssp_rrs__step__samsung_s6e3fa5_panel__run_reset_sequence"),
    at(41, "ctx", DRIVER_STATE),
    at(56, "s6e3fa5_on", "s_ssp_stoc__step__samsung_s6e3fa5_panel__send_turn_on_commands"),
    at(56, "ctx", DRIVER_STATE),
    at(58, "dsi_ctx", COMMAND_SEQUENCE),
    at(74, "s6e3fa5_prepare", "c_ssp_poai__callback__samsung_s6e3fa5_panel__power_on_and_initialize"),
    at(74, "panel", PANEL),
    at(76, "ctx", DRIVER_STATE),
    at(77, "dev", DEVICE),
    at(78, "ret", RESULT),
    at(99, "s6e3fa5_unprepare", "c_ssp_toapd__callback__samsung_s6e3fa5_panel__turn_off_and_power_down"),
    at(99, "panel", PANEL),
    at(101, "ctx", DRIVER_STATE),
    at(102, "dsi_ctx", COMMAND_SEQUENCE),
    at(121, "s6e3fa5_mode", "c_ssp_dm__constant__samsung_s6e3fa5_panel__display_mode"),
    at(135, "s6e3fa5_get_modes", "c_ssp_rdm__callback__samsung_s6e3fa5_panel__report_display_modes"),
    at(135, "panel", PANEL),
    at(136, "connector", "o_c__object__connector"),
    at(138, "mode", "o_dm__object__display_mode"),
    at(153, "s6e3fa5_panel_funcs", "t_ssp_pf__table__samsung_s6e3fa5_panel__panel_functions"),
    at(163, "s6e3fa5_bl_update_status", "c_ssp_sbl__callback__samsung_s6e3fa5_panel__set_backlight_level"),
    at(163, "bl", "o_bd__object__backlight_device"),
    at(165, "dsi", DISPLAY_SERIAL_INTERFACE_DEVICE),
    at(166, "brightness", "l_b__level__brightness"),
    at(167, "ret", RESULT),
    at(175, "s6e3fa5_bl_ops", "t_ssp_bo__table__samsung_s6e3fa5_panel__backlight_operations"),
    at(179, "s6e3fa5_probe", "c_ssp_btd__callback__samsung_s6e3fa5_panel__bind_to_device"),
    at(179, "dsi", DISPLAY_SERIAL_INTERFACE_DEVICE),
    at(181, "dev", DEVICE),
    at(182, "props", "c_bp__constant__backlight_properties"),
    at(187, "ctx", DRIVER_STATE),
    at(188, "ret", RESULT),
    at(235, "s6e3fa5_remove", "c_ssp_ufd__callback__samsung_s6e3fa5_panel__unbind_from_device"),
    at(235, "dsi", DISPLAY_SERIAL_INTERFACE_DEVICE),
    at(237, "ctx", DRIVER_STATE),
    at(238, "ret", RESULT),
    at(247, "s6e3fa5_of_match", "t_ssp_ofm__table__samsung_s6e3fa5_panel__open_firmware_matches"),
    at(253, "s6e3fa5_driver", "r_ssp_dsid__registration__samsung_s6e3fa5_panel__display_serial_interface_driver"),
];

/// Why a name breaks the frame, or none when it keeps it.
pub fn frame_broken_by(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split("__").collect();
    if !(3..=4).contains(&parts.len()) {
        return Some(format!("{name}: {} parts, not ABBR__KIND__PURPOSE or ABBR__KIND__DOMAIN__PURPOSE", parts.len()));
    }
    let (abbreviation, spelled_parts) = (parts[0], &parts[1..]);
    if !KINDS.iter().any(|(kind, _, _)| *kind == spelled_parts[0]) {
        return Some(format!("{name}: {} is not a kind of the frame", spelled_parts[0]));
    }
    if parts.len() == 4 && spelled_parts[1] != DRIVER_DOMAIN {
        return Some(format!("{name}: the domain is {}, not {DRIVER_DOMAIN}", spelled_parts[1]));
    }
    let initials: Vec<String> = spelled_parts
        .iter()
        .map(|part| part.split('_').filter_map(|word| word.chars().next()).collect())
        .collect();
    if abbreviation != initials.join("_") {
        return Some(format!("{name}: the abbreviation is {abbreviation}, the initials are {}", initials.join("_")));
    }
    None
}
