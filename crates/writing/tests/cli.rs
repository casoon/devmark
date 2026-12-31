//! `devmark-typst` ersetzt eine vorhandene Typst-Datei nur, wenn nichts verloren geht.

use std::path::Path;
use std::process::{Command, Output};

fn convert(dir: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_devmark-typst"))
        .current_dir(dir)
        .arg("a.md")
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn an_edited_typst_file_is_only_replaced_with_force() {
    let dir = std::env::temp_dir().join(format!("devmark-typst-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("a.typ");
    std::fs::write(dir.join("a.md"), "# Titel\n").unwrap();

    assert!(convert(&dir, &[]).status.success());
    let generated = std::fs::read_to_string(&target).unwrap();
    assert!(convert(&dir, &[]).status.success(), "unverändert");

    let edited = format!("{generated}\nVon Hand ergänzt\n");
    std::fs::write(&target, &edited).unwrap();
    let refused = convert(&dir, &["--pdf"]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("--force"));
    assert_eq!(std::fs::read_to_string(&target).unwrap(), edited);
    assert!(!dir.join("a.pdf").exists());
    assert!(convert(&dir, &["--stdout"]).status.success());

    assert!(convert(&dir, &["--force"]).status.success());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), generated);
    std::fs::remove_dir_all(&dir).ok();
}
