//! Vérification du calcul depuis la ligne de commande.
#![allow(clippy::unwrap_used)]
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

#[test]
fn cars_are_ordered_after_the_tops() {
    assert_eq!(
        run(&["1", "1", "--bois", "12", "--run"]),
        "Corps à fabriquer : 1\nAxes à fabriquer : 3\nRoues à fabriquer : 4\nChâssis à fabriquer : 1\nBois manquant : 0\n\n\
         Toupies prêtes : 1\nVoitures prêtes : 1\nBois restant : 0\nTemps nécessaire : 1 h 50 min\n"
    );
}

#[test]
fn the_player_chooses_the_order_of_work() {
    let usual = run(&["3", "--bois", "6", "--run"]);
    assert!(usual.contains("Toupies prêtes : 0\n"), "{usual}");
    for list in ["corps=2,axes=2", "bodies=2,shafts=2"] {
        let chosen = run(&["3", "--bois", "6", "--run", "--ordre", list]);
        assert!(chosen.contains("Toupies prêtes : 2\n"), "{chosen}");
    }
}

#[test]
fn a_wrong_order_of_work_is_refused() {
    let fail = |list: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_objectif-noel"))
            .args(["3", "--bois", "9", "--run", "--ordre", list])
            .env("LC_ALL", "fr_FR.UTF-8")
            .output()
            .unwrap();
        assert!(!output.status.success());
        String::from_utf8(output.stderr).unwrap()
    };
    assert_eq!(
        fail("axes=2,axes=2"),
        "Ordre de fabrication : seulement 3 à faire (axes)\n"
    );
    assert!(fail("sapins").contains("expected bodies"));
    assert!(fail("axes=beaucoup").contains("beaucoup"));
}

#[test]
fn a_game_is_saved_and_resumed() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let (file, missing) = (folder.join("game.toml"), folder.join("missing.toml"));
    let (file, missing) = (file.to_str().unwrap(), missing.to_str().unwrap());
    let pause = run(&["1", "--bois", "180", "--run", "--jusqu-a", "25", "--sauver", file]);
    assert!(
        pause.ends_with("En pause à : 0 h 25 min\nCommande incomplète : travail en cours\n"),
        "{pause}"
    );
    assert_eq!(
        run(&["--reprendre", file]),
        "Toupies prêtes : 1\nBois restant : 177\nTemps nécessaire : 0 h 40 min\n"
    );

    let fail = |arguments: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_objectif-noel"))
            .args(arguments)
            .env("LC_ALL", "fr_FR.UTF-8")
            .output()
            .unwrap();
        assert!(!output.status.success(), "{arguments:?}");
        String::from_utf8(output.stderr).unwrap()
    };
    assert_eq!(
        fail(&["--resume", file, "--until", "10"]),
        "La partie en est déjà à la minute 25\n"
    );
    assert!(fail(&["--resume", missing]).contains("missing.toml"));
    assert!(fail(&["--resume", concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")]).contains("sauvegarde"));
    // Une partie reprise garde sa commande : pas de nouveau nombre, ni de calcul sans partie.
    fail(&["3", "--resume", file]);
    fail(&["3", "--save", file]);
    fail(&[]);
}
