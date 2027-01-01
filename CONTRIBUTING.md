# Contributing to Objectif Noël

Thank you for your interest! Report a bug or suggest an idea in the [issues](https://github.com/clacharm/objectif-noel/issues), in English or in French. The project is young and its design still moves, so please open an issue before starting a large change.

Contributions are published under [GPL-3.0-or-later](LICENSE).

## Set up

You need Rust (the stable toolchain is selected by `rust-toolchain.toml`) and [uv](https://docs.astral.sh/uv/) for the commit hooks.

```bash
cargo install --locked cargo-deny cargo-llvm-cov
uvx pre-commit install
```

## Propose a change

1. Fork the repository and create a branch.
2. Make one change at a time, with its tests.
3. Run all the checks (below).
4. Add a line to [CHANGELOG.md](CHANGELOG.md) if users of the project will notice the change.
5. Open a pull request to `main`. It is merged once the CI is green and the review is done.

## Checks

```bash
scripts/ci.sh
```

The script runs three groups, which you can also run one at a time:

| Command | What it checks |
|---|---|
| `scripts/ci.sh controles` | Formatting, Clippy and tests |
| `scripts/ci.sh couverture` | At least 70% of lines covered by tests |
| `scripts/ci.sh failles` | Known vulnerabilities, licenses and sources of dependencies |

The CI runs the same checks and scans the whole history for secrets.

## Rules of the project

- **Engine first.** Look in [Moteur commun](https://github.com/clacharm/moteur-commun) before writing anything generic. If something is missing there, describe it in the [engine contract](docs/moteur.md) instead of copying it here.
- **No display in the simulation.** It must run without a window or Bevy.
- **Content outside the code.** Editable content, balancing and campaigns go in data files, following the [content rules](docs/contenus.md).
- **Honest documents.** Say clearly what exists and what is only planned.
- Unsafe code is forbidden.

## Translate

You do not need to know Rust to translate the texts.

1. Copy `locales/en.toml` to a file named after your language, such as `de.toml` or `es.toml`.
2. Set `locale` to the same code and translate the text on the right. Keep the keys, and keep the names in braces, such as `{count}`; you may move them.
3. Add one line for the file to `LOCALES` in `src/texts.rs`.
4. Run `cargo test --test locales`: it names every missing text.

## Languages and commits

- Code and commits in English.
- README, changelog and this guide in English.
- Texts shown to players go in `locales/`, in English and French, never in the code.
- Code documentation and design documents in French. If you do not write French, say so in the pull request.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/en/): `feat: …`, `fix: …`, `docs: …`.

## Security

Never post a secret or the details of a vulnerability in a public issue. Open an issue that only asks for a private way to get in touch.
