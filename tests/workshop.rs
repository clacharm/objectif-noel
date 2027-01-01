//! Le calcul des besoins, l'atelier simulé, et leur accord.
#![allow(clippy::unwrap_used)]

use std::num::NonZeroU32;
use std::time::Duration;

use objectif_noel::requirements::{Article, Lot, Quantities, amount, requirements};
use objectif_noel::workshop::{CONTENT, Error, Game, Progress, Report, Station, Stop, load, produce};
use simwright::content::Catalog;
use simwright::engine::{Engine, SimDuration};
use simwright::industry::Blocked;
use simwright::persistence;
use simwright::resources::Refusal;

use Article::{Body, Car, Chassis, Shaft, Top, Wheel, Wood};

fn order(text: &str) -> Vec<Lot> {
    text.split(',').map(|lot| lot.parse().unwrap()).collect()
}

fn make(demand: &[(Article, u64)], stock: &[(Article, u64)], list: &[Lot]) -> Report {
    let (demand, stock) = (demand.iter().copied().collect(), stock.iter().copied().collect());
    produce(&load(CONTENT).unwrap(), &demand, &stock, list).unwrap()
}

/// Calcul indépendant du contenu, avec les nombres de `docs/production.md`.
fn by_hand(demand: &Quantities, stock: &Quantities) -> [u64; 5] {
    let net = |article, needed: u64| needed.saturating_sub(amount(stock, article));
    let (tops, cars) = (net(Top, amount(demand, Top)), net(Car, amount(demand, Car)));
    let (bodies, shafts) = (net(Body, tops), net(Shaft, tops + 2 * cars));
    let (wheels, chassis) = (net(Wheel, 4 * cars), net(Chassis, cars));
    let wood = net(Wood, 2 * bodies + shafts + wheels + 3 * chassis);
    [bodies, shafts, wheels, chassis, wood]
}

/// L'exemple de `docs/production.md` : vingt axes, dont six en stock.
#[test]
fn both_toys_share_the_shafts() {
    let demand = Quantities::from([(Top, 10), (Car, 5)]);
    let needs = requirements(&load(CONTENT).unwrap(), &demand, &Quantities::from([(Shaft, 6)])).unwrap();
    let made = [Body, Shaft, Wheel, Chassis].map(|article| amount(&needs.to_make, article));
    assert_eq!(made, [10, 14, 20, 5]);
    assert_eq!(needs.missing_wood, 20 + 14 + 20 + 15);
}

#[test]
fn large_orders_are_counted_exactly_or_refused() {
    let catalog = load(CONTENT).unwrap();
    let missing = |tops| requirements(&catalog, &Quantities::from([(Top, tops)]), &Quantities::new());
    let most = u64::from(u32::MAX);
    assert_eq!(missing(most).unwrap().missing_wood, 3 * most);
    assert_eq!(missing(u64::MAX), Err(Error::Stock(Refusal::Overflow)));
}

/// « Premier lot » de `docs/premiere-annee.md` : départ à 8 h, fin à 8 h 40.
#[test]
fn first_batch() {
    let report = make(&[(Top, 1)], &[(Wood, 180)], &[]);
    assert_eq!((report.minutes, report.stopped), (40, None));
    let left = Article::ALL.map(|article| amount(&report.stock, article));
    assert_eq!(left, [177, 0, 0, 0, 0, 1, 0]);
}

/// Le tour travaille une heure pendant que la scie fait le châssis.
#[test]
fn first_car() {
    let report = make(&[(Car, 1)], &[(Wood, 10)], &[]);
    assert_eq!((report.minutes, report.stopped), (80, None));
    let left = Article::ALL.map(|article| amount(&report.stock, article));
    assert_eq!(left, [1, 0, 0, 0, 0, 0, 1]);
}

#[test]
fn existing_stock_is_used_first() {
    let stock = [(Top, 2), (Body, 3), (Shaft, 1), (Wood, 17)];
    let report = make(&[(Top, 10)], &stock, &[]);
    assert_eq!((amount(&report.stock, Top), amount(&report.stock, Wood)), (10, 0));
    assert_eq!(report.stopped, None);
    let nothing = make(&[(Top, 2)], &stock, &[]);
    assert_eq!((amount(&nothing.stock, Wood), nothing.minutes), (17, 0));
}

#[test]
fn missing_wood_stops_the_order_and_is_named() {
    // Les jouets passent en premier, mais c'est le bois qui manque aux pièces.
    for list in [vec![], order("cars,tops")] {
        let report = make(&[(Top, 2), (Car, 1)], &[(Wood, 5)], &list);
        let wood = load(CONTENT).unwrap().resource_id("noel:wood").unwrap();
        assert!(matches!(
            report.stopped,
            Some(Stop::Blocked(Blocked::Stores(Refusal::NotEnoughStock { needed, .. }))) if needed.resource == wood
        ));
    }
}

#[test]
fn the_order_decides_which_toy_gets_the_wood() {
    let demand = [(Top, 3), (Car, 1)];
    let made = |list: &str| {
        let report = make(&demand, &[(Wood, 9)], &order(list));
        (amount(&report.stock, Top), amount(&report.stock, Car))
    };
    // La scie, libre au départ, prend 3 bois pour le châssis : il en reste pour deux toupies.
    assert_eq!(made("bodies=2,shafts=2"), (2, 0));
    assert_eq!(made("chassis,wheels,shafts=2,cars"), (0, 1));
}

#[test]
fn the_order_changes_the_time() {
    // Tour : 120 minutes dans les deux cas. Finir par une toupie laisse 10 minutes d'établi, par la voiture 20.
    let minutes = |list: &str| make(&[(Top, 2), (Car, 1)], &[(Wood, 15)], &order(list)).minutes;
    assert_eq!(minutes("wheels,shafts=2,bodies"), 130);
    assert_eq!(minutes("bodies,shafts,wheels"), 140);
}

#[test]
fn more_than_needed_is_refused() {
    let catalog = load(CONTENT).unwrap();
    let demand = Quantities::from([(Top, 3)]);
    let refused = produce(&catalog, &demand, &Quantities::new(), &order("shafts=2,shafts=2"));
    assert_eq!(
        refused,
        Err(Error::TooMany {
            article: Shaft,
            needed: 3
        })
    );
}

/// Le calcul et la simulation ne doivent jamais se contredire, quel que soit l'ordre choisi.
#[test]
fn simulation_agrees_with_the_calculation() {
    let catalog = load(CONTENT).unwrap();
    let orders = [
        vec![],
        order("cars,tops,chassis,wheels,shafts"),
        order("tops,shafts,bodies"),
    ];
    for case in 0..3_u64.pow(6) {
        let digit = |rank| case / 3_u64.pow(rank) % 3;
        let demand = Quantities::from([(Top, digit(0)), (Car, digit(1))]);
        for wood in [0, 3, 8, 9, 14, 24] {
            let stock = Quantities::from([
                (Top, digit(2) / 2),
                (Body, digit(3)),
                (Shaft, digit(4)),
                (Wheel, 2 * digit(5)),
                (Wood, wood),
            ]);
            let needs = requirements(&catalog, &demand, &stock).unwrap();
            let made = [Body, Shaft, Wheel, Chassis].map(|article| amount(&needs.to_make, article));
            let [bodies, shafts, wheels, chassis, missing] = by_hand(&demand, &stock);
            assert_eq!(
                (made, needs.missing_wood),
                ([bodies, shafts, wheels, chassis], missing)
            );
            for list in &orders {
                let report = produce(&catalog, &demand, &stock, list).unwrap();
                let complete = [Top, Car]
                    .iter()
                    .all(|&toy| amount(&report.stock, toy) >= amount(&demand, toy));
                assert_eq!(complete, missing == 0, "{demand:?} {stock:?} {list:?}");
                assert_eq!(
                    report.stopped.is_none(),
                    complete,
                    "{demand:?} {stock:?} {list:?}"
                );
            }
        }
    }
}

#[test]
fn a_huge_order_ends_with_the_year() {
    let report = make(&[(Top, 1_000_000)], &[(Wood, u64::from(u32::MAX))], &[]);
    assert_eq!(report.stopped, Some(Stop::EndOfYear));
    assert!(report.minutes <= 365 * 24 * 60);
}

#[test]
fn a_recipe_changes_without_touching_the_code() {
    let content = CONTENT
        .replace("duration_seconds = 1200", "duration_seconds = 300")
        .replace("\"noel:wood\", quantity = 2", "\"noel:wood\", quantity = 5");
    let catalog = load(&content).unwrap();
    let (demand, stock) = (Quantities::from([(Top, 1)]), Quantities::from([(Wood, 6)]));
    assert_eq!(requirements(&catalog, &demand, &stock).unwrap().missing_wood, 0);
    assert_eq!(produce(&catalog, &demand, &stock, &[]).unwrap().minutes, 25);
}

#[test]
fn invalid_content_is_explained() {
    let broken = CONTENT.replacen("duration_seconds = 1200", "duration_seconds = 0", 1);
    let error = load(&broken).unwrap_err();
    assert!(matches!(&error, Error::Content(errors) if errors.len() == 1));
    assert!(error.to_string().starts_with("workshop.toml:"));

    let refused = |content: String| {
        requirements(&load(&content).unwrap(), &Quantities::new(), &Quantities::new()).unwrap_err()
    };
    assert_eq!(
        refused(CONTENT.replace("noel:assemble_top", "noel:glue_top")),
        Error::Missing("noel:assemble_top")
    );
    assert_eq!(
        refused(CONTENT.replace("\"noel:car\", quantity = 1", "\"noel:car\", quantity = 2")),
        Error::Yield("noel:assemble_car")
    );
}

/// Une partie de deux toupies et une voiture, arrêtée à cette minute.
fn paused(catalog: &Catalog, minute: u64) -> Game {
    let demand = Quantities::from([(Top, 2), (Car, 1)]);
    let mut game = Game::start(catalog, &demand, &Quantities::from([(Wood, 15)]), &[]).unwrap();
    game.advance(Some(minute)).unwrap();
    game
}

/// « Sauvegarde » de `docs/premiere-annee.md` : reprendre à tout moment donne le même bilan.
#[test]
fn a_saved_game_continues_exactly() {
    let catalog = load(CONTENT).unwrap();
    let mut whole = paused(&catalog, 0);
    whole.advance(None).unwrap();
    for minute in 0..=140 {
        let game = paused(&catalog, minute);
        let mut resumed = Game::load(&game.save(&catalog).unwrap(), &catalog).unwrap();
        assert_eq!(resumed, game, "{minute}");
        resumed.advance(None).unwrap();
        assert_eq!(resumed, whole, "{minute}");
    }
    assert_eq!(whole.report(&catalog).unwrap().minutes, 140);
    // La fin est la dernière pièce, pas la fin de l'année. Après, rien ne bouge.
    assert_eq!(whole.seconds(), 140 * 60);
    let mut late = paused(&catalog, 150);
    late.advance(None).unwrap();
    assert_eq!(late.seconds(), 150 * 60);
}

#[test]
fn a_pause_is_not_a_shortage() {
    let catalog = load(CONTENT).unwrap();
    let mut game = paused(&catalog, 25);
    let report = game.report(&catalog).unwrap();
    assert_eq!((report.minutes, report.stopped), (25, Some(Stop::Paused)));
    assert_eq!(game.advance(Some(24)), Err(Error::Past { now: 25 }));
    game.advance(Some(140)).unwrap();
    assert_eq!(game.report(&catalog).unwrap().stopped, None);
}

#[test]
fn a_save_keeps_its_recipes_and_accepts_new_resources() {
    let catalog = load(CONTENT).unwrap();
    let saved = paused(&catalog, 25).save(&catalog).unwrap();
    let richer = CONTENT.replace("duration_seconds = 1200", "duration_seconds = 60")
        + "\n[[resources]]\nid = \"noel:axle_grease\"\nunit = \"pot\"\n";
    let richer = load(&richer).unwrap();
    let mut game = Game::load(&saved, &richer).unwrap();
    game.advance(None).unwrap();
    let report = game.report(&richer).unwrap();
    assert_eq!((report.minutes, amount(&report.stock, Car)), (140, 1));
}

#[test]
fn a_bad_save_is_refused() {
    let catalog = load(CONTENT).unwrap();
    let game = paused(&catalog, 25);
    let saved = game.save(&catalog).unwrap();
    let refused = |text: &str| Game::load(text, &catalog).unwrap_err();
    assert!(matches!(refused(&saved[..saved.len() / 2]), Error::Save(_)));
    assert!(matches!(refused("hello"), Error::Save(_)));

    // Une sauvegarde du moteur sans état du jeu, ou d'un autre jeu.
    let engine = Engine::new(SimDuration::from_secs(60).unwrap());
    for state in ["", "player = \"Ada\""] {
        let other = persistence::save(&engine, &catalog, state).unwrap();
        assert!(matches!(refused(&other), Error::State(_)));
    }
    // L'état du jeu posé sur un moteur vide : ni entrepôt ni machines.
    let state = persistence::load(&saved, &catalog).unwrap().application;
    let mixed = persistence::save(&engine, &catalog, &state).unwrap();
    assert_eq!(refused(&mixed), Error::State("unknown store".into()));
    let future = persistence::save(&engine, &catalog, &state.replace("version = 2", "version = 3")).unwrap();
    assert_eq!(refused(&future), Error::State("version 3".into()));
}

#[test]
fn a_game_that_has_not_started_is_in_progress() {
    let catalog = load(CONTENT).unwrap();
    let game = Game::start(
        &catalog,
        &Quantities::from([(Top, 1)]),
        &Quantities::from([(Wood, 3)]),
        &[],
    );
    assert_eq!(
        game.unwrap().report(&catalog).unwrap().stopped,
        Some(Stop::Paused)
    );
}

#[test]
fn lots_show_what_happens() {
    let catalog = load(CONTENT).unwrap();
    let demand = Quantities::from([(Top, 2), (Car, 1)]);
    let list = order("tops,shafts=1,bodies");
    let mut game = Game::start(&catalog, &demand, &Quantities::from([(Wood, 15)]), &list).unwrap();
    game.advance(Some(20)).unwrap();
    let lots = game.lots(&catalog).unwrap();
    let seen: Vec<_> = lots
        .iter()
        .map(|lot| (lot.article, lot.made, lot.planned, lot.progress))
        .collect();
    // À 20 minutes : un axe est fait, le premier corps est à moitié, la scie a fini.
    assert_eq!(
        seen,
        [
            (Top, 0, 2, Progress::WaitsForArticle(Body)),
            (Shaft, 1, 1, Progress::Done),
            (Body, 0, 2, Progress::Working { permille: 500 }),
            (Shaft, 0, 3, Progress::WaitsForStation(Station::Lathe)),
            (Wheel, 0, 4, Progress::WaitsForStation(Station::Lathe)),
            (Chassis, 1, 1, Progress::Done),
            (Car, 0, 1, Progress::WaitsForArticle(Shaft)),
        ]
    );
    assert_eq!(lots[5].station, Some(Station::Saw));
}

/// La fenêtre avance par petits pas : même bilan que d'une traite.
#[test]
fn playing_step_by_step_gives_the_same_result() {
    let catalog = load(CONTENT).unwrap();
    let mut whole = paused(&catalog, 0);
    whole.advance(None).unwrap();
    let mut played = paused(&catalog, 0);
    let mut steps = 0;
    while played.in_progress() {
        played.play(Duration::from_millis(17), NonZeroU32::new(5).unwrap());
        steps += 1;
        assert!(steps < 10_000);
    }
    assert_eq!(played.report(&catalog).unwrap(), whole.report(&catalog).unwrap());
    assert_eq!(played.lots(&catalog).unwrap(), whole.lots(&catalog).unwrap());
    let end = played.seconds();
    played.play(Duration::from_secs(1), NonZeroU32::MIN);
    assert_eq!(played.seconds(), end);
}

/// Trois toupies avec le bois de deux : l'ordre habituel n'en finit aucune.
#[test]
fn the_order_changes_during_the_game() {
    let catalog = load(CONTENT).unwrap();
    let demand = Quantities::from([(Top, 3)]);
    let start = || Game::start(&catalog, &demand, &Quantities::from([(Wood, 6)]), &[]).unwrap();
    let mut usual = start();
    usual.advance(None).unwrap();
    assert_eq!(amount(&usual.report(&catalog).unwrap().stock, Top), 0);

    let mut game = start();
    game.advance(Some(25)).unwrap();
    game.swap_lots(0, 1);
    let articles: Vec<_> = game
        .lots(&catalog)
        .unwrap()
        .iter()
        .map(|lot| lot.article)
        .collect();
    assert_eq!(articles, [Shaft, Body, Top]);
    // Sauvée juste après le choix, la partie reprise le respecte aussi.
    let mut resumed = Game::load(&game.save(&catalog).unwrap(), &catalog).unwrap();
    for game in [&mut game, &mut resumed] {
        // Le deuxième corps, commencé à 20 minutes, se termine ; un axe le suit.
        game.advance(Some(41)).unwrap();
        let lots = game.lots(&catalog).unwrap();
        assert_eq!((lots[1].article, lots[1].made), (Body, 2));
        assert_eq!(lots[0].progress, Progress::Working { permille: 100 });
        game.advance(None).unwrap();
        let report = game.report(&catalog).unwrap();
        assert_eq!((amount(&report.stock, Top), report.minutes), (2, 70));
    }
    assert_eq!(game, resumed);
}

#[test]
fn swapping_twice_or_outside_the_list_changes_nothing() {
    let catalog = load(CONTENT).unwrap();
    let mut usual = paused(&catalog, 25);
    let mut game = usual.clone();
    game.swap_lots(0, 99);
    assert_eq!(game, usual);
    game.swap_lots(0, 3);
    game.swap_lots(3, 0);
    for game in [&mut usual, &mut game] {
        game.advance(None).unwrap();
    }
    assert_eq!(game.report(&catalog), usual.report(&catalog));
    assert_eq!(game.lots(&catalog), usual.lots(&catalog));
}

/// Une partie sauvée avant le changement d'ordre en cours de partie.
#[test]
fn an_older_save_still_loads() {
    let catalog = load(CONTENT).unwrap();
    let mut old = Game::load(include_str!("saves/state-2.toml"), &catalog).unwrap();
    old.advance(None).unwrap();
    let mut new = paused(&catalog, 25);
    new.advance(None).unwrap();
    assert_eq!(old.report(&catalog), new.report(&catalog));
}
