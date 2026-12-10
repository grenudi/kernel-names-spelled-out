//! Makes driver/spelled-out/panel-samsung-s6e3fa5.c from driver/abbreviated/ with clang-refactor:
//! every rename of the frame's table, applied by the compiler's own view of the code, never by text.
//!
//! Usage: `spell-out-names now` (nothing is written without `now`). The abbreviated module must have
//! been built first (cargo test does), so that kbuild's record of its compile command is there; that
//! command, pointed at the spelled-out copy, is written as the copy's compile_commands.json.

use std::path::{Path, PathBuf};
use std::process::Command;

use kernel_names_spelled_out::frame::{Declaration, RENAMES, Rename, frame_broken_by};

const SOURCE: &str = "panel-samsung-s6e3fa5.c";
const KBUILD_COMMAND_RECORD: &str = ".panel-samsung-s6e3fa5.o.cmd";

fn main() {
    if std::env::args().nth(1).as_deref() != Some("now") {
        eprintln!("usage: spell-out-names now  (writes driver/spelled-out/{SOURCE} from driver/abbreviated/)");
        std::process::exit(2);
    }
    if let Err(problem) = spell_out(&PathBuf::from(env!("CARGO_MANIFEST_DIR"))) {
        eprintln!("spell-out-names: {problem}");
        std::process::exit(1);
    }
}

fn spell_out(repository: &Path) -> Result<(), String> {
    for rename in RENAMES {
        if let Some(broken) = frame_broken_by(rename.spelled_out) {
            return Err(broken);
        }
    }
    let abbreviated = repository.join("driver/abbreviated");
    let spelled_out = repository.join("driver/spelled-out");
    let compile_command = kbuild_compile_command(&abbreviated)?;
    std::fs::copy(abbreviated.join(SOURCE), spelled_out.join(SOURCE)).map_err(|e| e.to_string())?;
    write_compilation_database(&spelled_out, &compile_command)?;

    // Bottom up: in C a name is used only after it is declared, so renaming the later declarations
    // first leaves the earlier declarations where the abbreviated file has them.
    let mut at_lines: Vec<(usize, &Rename)> = RENAMES
        .iter()
        .filter_map(|rename| match rename.declaration {
            Declaration::AtLine(line) => Some((line, rename)),
            Declaration::StructureTag => None,
        })
        .collect();
    let source = spelled_out.join(SOURCE);
    let mut with_columns = Vec::new();
    let text = std::fs::read_to_string(&source).map_err(|e| e.to_string())?;
    for (line, rename) in at_lines.drain(..) {
        let line_text = text.lines().nth(line - 1).ok_or(format!("no line {line}"))?;
        let column = whole_word_column(line_text, rename.abbreviated)
            .ok_or(format!("line {line}: {} is not there", rename.abbreviated))?;
        with_columns.push((line, column, rename));
    }
    with_columns.sort_by_key(|&(line, column, _)| std::cmp::Reverse((line, column)));
    for (line, column, rename) in with_columns {
        run_clang_refactor(
            &spelled_out,
            &[format!("--selection={}:{line}:{column}", source.display()), format!("--new-name={}", rename.spelled_out)],
        )?;
        let renamed = std::fs::read_to_string(&source).map_err(|e| e.to_string())?;
        let line_text = renamed.lines().nth(line - 1).unwrap_or_default();
        if !line_text.contains(rename.spelled_out) {
            return Err(format!("line {line}: {} was not renamed to {}", rename.abbreviated, rename.spelled_out));
        }
    }
    for rename in RENAMES.iter().filter(|rename| rename.declaration == Declaration::StructureTag) {
        run_clang_refactor(
            &spelled_out,
            &[format!("--old-qualified-name={}", rename.abbreviated), format!("--new-qualified-name={}", rename.spelled_out)],
        )?;
    }
    println!("{} names spelled out in {}", RENAMES.len(), source.display());
    Ok(())
}

/// The 1-based column of `word` standing whole (not part of a longer identifier) in `line`.
fn whole_word_column(line: &str, word: &str) -> Option<usize> {
    let is_identifier = |c: char| c.is_ascii_alphanumeric() || c == '_';
    line.match_indices(word).find_map(|(start, _)| {
        let before = line[..start].chars().next_back();
        let after = line[start + word.len()..].chars().next();
        (!before.is_some_and(is_identifier) && !after.is_some_and(is_identifier)).then_some(start + 1)
    })
}

/// The compile command kbuild recorded for the abbreviated driver (`savedcmd_... := COMMAND`).
fn kbuild_compile_command(abbreviated: &Path) -> Result<String, String> {
    let record = abbreviated.join(KBUILD_COMMAND_RECORD);
    let text = std::fs::read_to_string(&record)
        .map_err(|e| format!("{}: {e} (build the abbreviated module first: cargo test)", record.display()))?;
    let first = text.lines().next().ok_or(format!("{}: empty", record.display()))?;
    let (_, command) = first.split_once(":= ").ok_or(format!("{}: no savedcmd line", record.display()))?;
    Ok(command.to_string())
}

/// The copy's compilation database, one entry, by hand: the kernel's own maker of it is a Python script.
fn write_compilation_database(directory: &Path, command: &str) -> Result<(), String> {
    let entry = serde_json::json!([{
        "directory": directory.display().to_string(),
        "file": directory.join(SOURCE).display().to_string(),
        "command": command,
    }]);
    let text = serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())?;
    std::fs::write(directory.join("compile_commands.json"), text).map_err(|e| e.to_string())
}

fn run_clang_refactor(directory: &Path, arguments: &[String]) -> Result<(), String> {
    let output = Command::new("clang-refactor")
        .current_dir(directory)
        .arg("local-rename")
        .arg("-i")
        .arg("-p")
        .arg(directory)
        .args(arguments)
        .arg(directory.join(SOURCE))
        .output()
        .map_err(|e| format!("clang-refactor: {e}"))?;
    if !output.status.success() {
        return Err(format!("clang-refactor {arguments:?}: {}", String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}
