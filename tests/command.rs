//! Vérification du calcul depuis la ligne de commande et la bibliothèque.
#![allow(clippy::unwrap_used)]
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
        .env("LC_ALL", "fr_FR.UTF-8")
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

fn run(arguments: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_objectif-noel"))
        .args(arguments)
        .env("LC_ALL", "fr_FR.UTF-8")
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn option_changes_the_language() {
    for language in ["en", "xx"] {
        assert_eq!(
            run(&[
                "10", "--tops", "2", "--bodies", "3", "--shafts", "1", "--wood", "12", "--lang", language
            ]),
            "Bodies to make: 5\nShafts to make: 7\nMissing wood: 5\n"
        );
    }
}

#[test]
fn help_is_translated() {
    let french = run(&["--help"]);
    assert!(french.contains("Utilisation :") && french.contains("Toupies déjà prêtes"));
    assert!(!french.contains("help."), "{french}");
    assert!(run(&["--lang=en", "--help"]).contains("Tops already finished"));
}

#[test]
fn workshop_runs_from_the_command_line() {
    let done = run(&["1", "--bois", "180", "--run"]);
    assert!(
        done.ends_with("\nToupies prêtes : 1\nBois restant : 177\nTemps nécessaire : 0 h 40 min\n"),
        "{done}"
    );
    let short = run(&["2", "--wood", "5", "--run", "--lang", "en"]);
    assert!(
        short.ends_with("Order not finished: not enough stock\n"),
        "{short}"
    );
}
