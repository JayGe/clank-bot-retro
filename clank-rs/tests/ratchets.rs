use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILE_LINES: usize = 1500;
const LAYERS: [&str; 17] = [
    "state", "speech", "config", "store", "memory", "neck", "bots", "brain", "sound", "ears", "voice", "camera",
    "follow", "face", "robot", "motors", "link",
];
const LEAVES: [&str; 3] = ["checkup", "rivals", "window"];

fn files(folder: &Path) -> Vec<PathBuf> {
    if folder.ends_with("node_modules") {
        return Vec::new();
    }
    let entries = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    entries.flat_map(|path| if path.is_dir() { files(&path) } else { vec![path] }).collect()
}

fn sources() -> Vec<(String, String)> {
    let found = ["src", "tests", "scripts", "pi", "motion/src", "motors/src", "motors/emulator"]
        .iter()
        .flat_map(|folder| files(Path::new(folder)));
    let found = found.map(|path| (path.display().to_string(), fs::read_to_string(&path).unwrap()));
    found.collect()
}

fn is_comment(path: &str, line: &str) -> bool {
    let line = line.trim_start();
    if path.ends_with(".sh") {
        return line.starts_with('#') && !line.starts_with("#!") || line.contains("  # ");
    }
    line.starts_with("//")
        || line.starts_with("/*")
        || [";", ","].iter().any(|end| line.contains(&format!("{end} // ")))
}

#[test]
fn code_explains_itself_without_comments_or_suppressions() {
    let sources = sources();
    assert!(sources.len() > 10, "the ratchet read too few files");
    for (path, text) in sources {
        assert!(text.lines().count() <= MAX_FILE_LINES, "{path} is over {MAX_FILE_LINES} lines; split it by concern");
        if let Some(line) = text.lines().find(|line| is_comment(&path, line)) {
            panic!("{path}: say this in a name, a type, a test or an error message instead: {line}");
        }
        if path.contains("src/") {
            for banned in ["#[allow(", "#[expect(", "thread::sleep("] {
                assert!(!text.contains(banned), "{path} contains {banned}; fix the cause or wait for the event");
            }
        }
    }
}

#[test]
fn modules_only_use_earlier_layers() {
    let root = fs::read_to_string("src/lib.rs").unwrap();
    for module in root.lines().filter_map(|line| line.strip_prefix("pub mod ")) {
        let module = module.trim_end_matches(';');
        assert!(LAYERS.contains(&module) || LEAVES.contains(&module), "place {module} in the layer order");
    }
    for (index, module) in LAYERS.iter().enumerate() {
        let source = fs::read_to_string(format!("src/{module}.rs")).unwrap();
        for higher in LAYERS[index + 1..].iter().chain(&LEAVES) {
            assert!(!source.contains(&format!("crate::{higher}")), "{module} cannot use {higher}, which is above it");
        }
    }
}
