# Objectif Noël

[![CI](https://github.com/clacharm/objectif-noel/actions/workflows/ci.yml/badge.svg)](https://github.com/clacharm/objectif-noel/actions/workflows/ci.yml)

On 26 December, you take charge of a workshop at the North Pole. What should you start making in July, when the first letters only arrive in September?

**Objectif Noël** ("Target: Christmas") is an industrial management game that runs from 26 December to the next Christmas delivery round. The title is provisional.

**Status: early prototype, not playable yet.** The only program is a calculator of what the workshop must make for an order of wooden spinning tops. The first campaign is specified but not written.

## Try the calculator

You need Rust 1.89 or later. For an order of ten tops, with some stock already on hand:

```bash
git clone https://github.com/clacharm/objectif-noel.git
cd objectif-noel
cargo run --locked -- 10 --tops 2 --bodies 3 --shafts 1 --wood 12
```

The answer, in English:

```text
Bodies to make: 5
Shafts to make: 7
Missing wood: 5
```

Eight tops remain to be assembled, so the workshop must make 5 bodies and 7 shafts. A body takes two units of wood and a shaft takes one: 17 units in all, 5 more than the stock. The calculator only advises; it changes no stock.

## Languages

The program speaks English and French. It follows the language of your system, or the `--lang` option:

```bash
cargo run --locked -- 10 --lang fr
```

Each language is one simple file in [`locales/`](locales). To add yours, see [how to translate](CONTRIBUTING.md#translate). Some error messages about the command line itself are always in English.

## Code

- [`src/lib.rs`](src/lib.rs) holds the calculation, independent of any display.
- [`src/texts.rs`](src/texts.rs) loads the language files.
- [`src/main.rs`](src/main.rs) is the command-line program.
- [`tests/command.rs`](tests/command.rs) covers the example above, surplus stock and very large orders.

## Shared engine

Objectif Noël is built on [Simwright](https://github.com/clacharm/simwright), a simulation engine shared with [Deep Belt](https://github.com/clacharm/deep-belt). Today the game only uses its translations; the workshop simulation comes next. To work with the engine, read its [user guide](https://github.com/clacharm/simwright/blob/main/docs/USING.md).

## Design documents

They are in French:

1. [Vision and calendar](docs/vision.md)
2. [Workshop, bills of materials and supply](docs/production.md)
3. [Elves, teams and passing on skills](docs/lutins.md)
4. [Letters, forecasts and yearly review](docs/lettres.md)
5. [First playable year and acceptance tests](docs/premiere-annee.md)
6. [Architecture](docs/architecture.md)
7. [Engine contract and proposed extensions](docs/moteur.md)
8. [Content, campaigns, rules and future editors](docs/contenus.md)
9. [Quality requirements](docs/exigences.md)

See also the [changelog](CHANGELOG.md) and [how to contribute](CONTRIBUTING.md).

## License

Copyright (C) 2027 Cédric Lacharmoise. Released under [GPL-3.0-or-later](LICENSE).
