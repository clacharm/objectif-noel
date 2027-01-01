//! Vérification du calcul depuis la ligne de demand et la bibliothèque.
use objectif_noel::{Requirements, top_requirements};
use std::process::Command;

#[test]
fn partial_inventory() {
    let output = Command::new(env!("CARGO_BIN_EXE_objectif-noel"))
        .args([
            "10",
            "--toupies",
            "2",
            "--corps",
            "3",
            "--axes",
            "1",
            "--bois",
            "12",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Corps à fabriquer : 5\nAxes à fabriquer : 7\nBois manquant : 5\n"
    );
}

#[test]
fn sufficient_inventory() {
    assert_eq!(
        top_requirements(3, 4, 0, 0, 0),
        Requirements {
            bodies: 0,
            shafts: 0,
            missing_wood: 0
        }
    );
    assert_eq!(
        top_requirements(4, 0, 5, 1, 4),
        Requirements {
            bodies: 0,
            shafts: 3,
            missing_wood: 0
        }
    );
}

#[test]
fn large_order() {
    assert_eq!(
        top_requirements(u32::MAX, 0, 0, 0, 0).missing_wood,
        3 * u64::from(u32::MAX)
    );
}
