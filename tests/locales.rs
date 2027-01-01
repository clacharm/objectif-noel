//! Chaque langue fournit tous les textes.

use objectif_noel::texts::{LOCALES, load};

#[test]
fn every_language_is_complete() {
    let problems: Vec<String> = load()
        .unwrap()
        .problems()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_file_is_listed() {
    let files = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/locales")).unwrap();
    assert_eq!(files.count(), LOCALES.len());
}
