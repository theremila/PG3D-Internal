use std::{fs, path::Path};

fn rust_sources(directory: &Path, output: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(directory)
        .expect("source directory")
        .map(Result::unwrap)
    {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, output);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            output.push(path);
        }
    }
}

#[test]
fn dependencies_only_point_to_lower_layers() {
    // Composition -> features -> drawing/menu -> game state -> SDK -> IL2CPP -> primitives.
    let layers = [
        ("hook", 6),
        ("features", 5),
        ("ui", 4),
        ("game", 3),
        ("sdk", 2),
        ("il2cpp", 1),
        ("memory", 0),
        ("unity", 0),
        ("core", 0),
    ];
    let source = Path::new(file!())
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("src");
    let mut violations = Vec::new();
    for (name, level) in layers {
        let mut files = Vec::new();
        rust_sources(&source.join(name), &mut files);
        for file in files {
            let text = fs::read_to_string(&file).unwrap();
            for line in text
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
            {
                for reference in line.split("crate::").skip(1) {
                    let dependency = reference
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap();
                    if dependency == name {
                        continue;
                    }
                    if let Some((_, dependency_level)) =
                        layers.iter().find(|(n, _)| *n == dependency)
                    {
                        if *dependency_level >= level {
                            violations.push(format!("{}: {name} -> {dependency}", file.display()));
                        }
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "upward dependencies:\n{}",
        violations.join("\n")
    );
}

#[test]
fn production_tree_does_not_contain_test_bodies() {
    let source = Path::new(file!())
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("src");
    let mut files = Vec::new();
    rust_sources(&source, &mut files);
    let misplaced: Vec<_> = files
        .into_iter()
        .filter(|file| fs::read_to_string(file).unwrap().contains("#[test]"))
        .collect();
    assert!(
        misplaced.is_empty(),
        "test bodies belong in tests/<subsystem>: {misplaced:?}"
    );
}
