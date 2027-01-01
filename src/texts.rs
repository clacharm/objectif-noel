//! Textes du jeu. Les fichiers de langue sont dans `locales/`.

use simwright::localization::{Error, Translations};
use simwright::{industry, persistence, resources};

/// Une ligne par langue. Le premier fichier est la référence.
pub const LOCALES: &[&str] = &[
    include_str!("../locales/en.toml"),
    include_str!("../locales/fr.toml"),
];

/// Langue affichée quand celle de l'utilisateur n'existe pas.
pub const REFERENCE: &str = "en";

/// Lit les fichiers de langue inclus dans le programme.
///
/// # Errors
/// Refuse un fichier de langue invalide. Un test le vérifie avant publication.
pub fn load() -> Result<Translations, Error> {
    // Le moteur fournit les textes des causes d'arrêt et des sauvegardes refusées.
    let files = LOCALES
        .iter()
        .chain(resources::LOCALES)
        .chain(industry::LOCALES)
        .chain(persistence::LOCALES);
    Translations::new(REFERENCE, files.copied())
}
