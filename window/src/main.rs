//! Ouvre la fenêtre du jeu.

use std::process::ExitCode;

use objectif_noel_window::App;
use simwright::localization::requested_language;

fn main() -> ExitCode {
    let request = requested_language(std::env::args(), |name| std::env::var(name).ok());
    let app = match App::new(&request) {
        Ok(app) => app,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };
    match eframe::run_native("Objectif Noël", options, Box::new(|_| Ok(Box::new(app)))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
