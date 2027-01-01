# Changelog

Notable changes to this project. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). No version has been released yet.

## [Unreleased]

### Added

- Calculator of the parts to make and the wood missing for an order of wooden tops, from the stock on hand.
- Specifications of the first campaign: calendar, production, elves, letters and acceptance tests.
- Architecture, content rules and contract with the shared engine.
- Checks run locally and in CI: formatting, Clippy, tests, coverage, dependency audit and secret scan.
- Workshop simulation with `--run`: lathe, bench and stocks driven by Simwright, with recipes in `content/workshop.toml`.
- English and French texts, one TOML file per language in `locales/`, chosen from the system or with `--lang`.
- English names for the options; the French names still work.
- Contributing guide.
- GPL-3.0-or-later license.

### Changed

- README and changelog are now in English. The design documents stay in French.
