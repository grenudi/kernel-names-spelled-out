//! A kernel module's machine image with every name of its own left out: what the kernel loads and
//! runs, so two builds that differ only in the names of their own functions, types, fields and
//! locals compare equal, and any other difference does not.
//!
//! What is kept: the bytes of every section the module loader places in memory (SHF_ALLOC), except
//! the build id, which is a hash of the whole file and so of its names; and every relocation into
//! those sections, its target said without the module's own names - a symbol the module takes from
//! the kernel by its name (that name is the module's boundary), one of its own by the section and
//! offset it stands at. What is left out: the symbol and string tables, the debug sections, the
//! address-significance table and the build id.

pub mod frame;

use std::collections::BTreeMap;
use std::path::Path;

use object::{
    Object, ObjectSection, ObjectSymbol, RelocationFlags, RelocationTarget, SectionFlags,
    SymbolSection,
};

/// The note that hashes the whole file, names included.
const BUILD_ID_SECTION: &str = ".note.gnu.build-id";

/// Where a relocation points, said without the module's own names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RelocationTargetWithoutOwnNames {
    /// A symbol the module takes from outside by name: part of its boundary, compared by name.
    TakenFromOutside(String),
    /// A place inside the module: the section's name and the offset within it.
    InsideTheModule { section_name: String, offset: u64 },
    /// A value, not a place.
    Absolute,
}

/// One relocation into a loaded section.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RelocationWithoutOwnNames {
    pub offset_in_section: u64,
    pub elf_relocation_type: u32,
    pub addend: i64,
    pub target: RelocationTargetWithoutOwnNames,
}

/// The loaded sections of a module, by name, with their bytes and relocations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineImageWithoutOwnNames {
    pub loaded_sections: BTreeMap<String, LoadedSection>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedSection {
    pub bytes: Vec<u8>,
    pub relocations: Vec<RelocationWithoutOwnNames>,
}

/// Reads a module file (.ko or .o) and keeps what the kernel would run, without the module's own names.
pub fn read_machine_image(module_path: &Path) -> Result<MachineImageWithoutOwnNames, String> {
    let file_bytes = std::fs::read(module_path)
        .map_err(|error| format!("{}: cannot read: {error}", module_path.display()))?;
    let module = object::File::parse(&*file_bytes)
        .map_err(|error| format!("{}: not an object file: {error}", module_path.display()))?;

    let mut loaded_sections = BTreeMap::new();
    for section in module.sections() {
        let SectionFlags::Elf { sh_flags } = section.flags() else {
            return Err(format!("{}: not an ELF file", module_path.display()));
        };
        let section_name = section.name().map_err(|error| error.to_string())?.to_string();
        if sh_flags & u64::from(object::elf::SHF_ALLOC) == 0 || section_name == BUILD_ID_SECTION {
            continue;
        }
        let bytes = section.data().map_err(|error| error.to_string())?.to_vec();
        let mut relocations = Vec::new();
        for (offset_in_section, relocation) in section.relocations() {
            let RelocationFlags::Elf { r_type } = relocation.flags() else {
                return Err(format!("{}: a relocation that is not ELF", module_path.display()));
            };
            relocations.push(RelocationWithoutOwnNames {
                offset_in_section,
                elf_relocation_type: r_type,
                addend: relocation.addend(),
                target: target_without_own_names(&module, relocation.target())?,
            });
        }
        relocations.sort();
        loaded_sections.insert(section_name, LoadedSection { bytes, relocations });
    }
    Ok(MachineImageWithoutOwnNames { loaded_sections })
}

fn target_without_own_names(
    module: &object::File<'_>,
    target: RelocationTarget,
) -> Result<RelocationTargetWithoutOwnNames, String> {
    match target {
        RelocationTarget::Absolute => Ok(RelocationTargetWithoutOwnNames::Absolute),
        RelocationTarget::Section(section_index) => {
            let section = module.section_by_index(section_index).map_err(|error| error.to_string())?;
            Ok(RelocationTargetWithoutOwnNames::InsideTheModule {
                section_name: section.name().map_err(|error| error.to_string())?.to_string(),
                offset: 0,
            })
        }
        RelocationTarget::Symbol(symbol_index) => {
            let symbol = module.symbol_by_index(symbol_index).map_err(|error| error.to_string())?;
            match symbol.section() {
                SymbolSection::Section(section_index) => {
                    let section =
                        module.section_by_index(section_index).map_err(|error| error.to_string())?;
                    Ok(RelocationTargetWithoutOwnNames::InsideTheModule {
                        section_name: section.name().map_err(|error| error.to_string())?.to_string(),
                        offset: symbol.address() - section.address(),
                    })
                }
                _ => Ok(RelocationTargetWithoutOwnNames::TakenFromOutside(
                    symbol.name().map_err(|error| error.to_string())?.to_string(),
                )),
            }
        }
        _ => Err("a relocation target this reader does not know".to_string()),
    }
}

/// The first difference between two images, said in a line, or none when they are the same.
pub fn first_difference(
    abbreviated: &MachineImageWithoutOwnNames,
    spelled_out: &MachineImageWithoutOwnNames,
) -> Option<String> {
    let names_of = |image: &MachineImageWithoutOwnNames| {
        image.loaded_sections.keys().cloned().collect::<Vec<_>>()
    };
    if names_of(abbreviated) != names_of(spelled_out) {
        return Some(format!(
            "loaded sections differ: {:?} against {:?}",
            names_of(abbreviated),
            names_of(spelled_out)
        ));
    }
    for (section_name, before) in &abbreviated.loaded_sections {
        let after = &spelled_out.loaded_sections[section_name];
        if before.bytes != after.bytes {
            let first_byte = before.bytes.iter().zip(&after.bytes).position(|(a, b)| a != b);
            return Some(format!(
                "{section_name}: bytes differ (lengths {} and {}, first differing byte {first_byte:?})",
                before.bytes.len(),
                after.bytes.len()
            ));
        }
        if before.relocations != after.relocations {
            let first = before.relocations.iter().zip(&after.relocations).find(|(a, b)| a != b);
            return Some(format!(
                "{section_name}: relocations differ ({} and {}; first {first:?})",
                before.relocations.len(),
                after.relocations.len()
            ));
        }
    }
    None
}
