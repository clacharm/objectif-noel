//! L'atelier simulé, et son accord avec le calcul des besoins.
#![allow(clippy::unwrap_used)]

use objectif_noel::top_requirements;
use objectif_noel::workshop::{CONTENT, Error, Report, Stock, Stop, produce};
use simwright::industry::Blocked;
use simwright::resources::Refusal;

fn wood(amount: u64) -> Stock {
    Stock {
        wood: amount,
        ..Stock::default()
    }
}

/// « Premier lot » de `docs/premiere-annee.md` : départ à 8 h, fin à 8 h 40.
#[test]
fn first_batch() {
    assert_eq!(
        produce(CONTENT, 1, wood(180)).unwrap(),
        Report {
            tops: 1,
            wood: 177,
            minutes: 40,
            stopped: None
        }
    );
}

#[test]
fn existing_stock_is_used_first() {
    let stock = Stock {
        tops: 2,
        bodies: 3,
        shafts: 1,
        wood: 17,
    };
    let report = produce(CONTENT, 10, stock).unwrap();
    assert_eq!((report.tops, report.wood, report.stopped), (10, 0, None));
    let nothing = produce(CONTENT, 2, stock).unwrap();
    assert_eq!((nothing.tops, nothing.wood, nothing.minutes), (2, 17, 0));
}

#[test]
fn missing_wood_stops_the_order_and_is_named() {
    let report = produce(CONTENT, 2, wood(5)).unwrap();
    assert_eq!((report.tops, report.wood), (1, 0));
    assert!(matches!(
        report.stopped,
        Some(Stop::Blocked(Blocked::Stores(Refusal::NotEnoughStock { .. })))
    ));
}

/// Le calcul et la simulation ne doivent jamais se contredire.
#[test]
fn simulation_agrees_with_the_calculation() {
    for demand in 0..5 {
        for tops in 0..3 {
            for bodies in 0..3 {
                for shafts in 0..3 {
                    for wood in 0..13 {
                        let stock = Stock {
                            tops,
                            bodies,
                            shafts,
                            wood,
                        };
                        let needs = top_requirements(demand, tops, bodies, shafts, wood);
                        let report = produce(CONTENT, demand, stock).unwrap();
                        let complete = report.tops == u64::from(demand.max(tops));
                        assert_eq!(complete, needs.missing_wood == 0, "{demand} {stock:?}");
                        assert_eq!(report.stopped.is_none(), complete, "{demand} {stock:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_huge_order_ends_with_the_year() {
    let report = produce(CONTENT, 1_000_000, wood(u64::from(u32::MAX))).unwrap();
    assert_eq!(report.stopped, Some(Stop::EndOfYear));
    assert!(report.minutes <= 365 * 24 * 60);
}

#[test]
fn a_recipe_changes_without_touching_the_code() {
    let fast = CONTENT.replace("duration_seconds = 1200", "duration_seconds = 300");
    assert_eq!(produce(&fast, 1, wood(3)).unwrap().minutes, 25);
}

#[test]
fn invalid_content_is_explained() {
    let broken = CONTENT.replace("duration_seconds = 1200", "duration_seconds = 0");
    let error = produce(&broken, 1, wood(3)).unwrap_err();
    assert!(matches!(&error, Error::Content(errors) if errors.len() == 1));
    assert!(error.to_string().starts_with("workshop.toml:"));
    let renamed = CONTENT.replace("noel:assemble_top", "noel:glue_top");
    assert_eq!(
        produce(&renamed, 1, wood(3)),
        Err(Error::Missing("noel:assemble_top"))
    );
}
