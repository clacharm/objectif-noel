# Objectif Noël

[![CI](https://github.com/clacharm/objectif-noel/actions/workflows/ci.yml/badge.svg)](https://github.com/clacharm/objectif-noel/actions/workflows/ci.yml)

On 26 December, you take charge of a workshop at the North Pole. What should you start making in July, when the first letters only arrive in September?

**Objectif Noël** ("Target: Christmas") is an industrial management game that runs from 26 December to the next Christmas delivery round. The title is provisional.

**Status: early prototype, not playable yet.** A small window shows the workshop at work. A command-line program computes what an order of wooden spinning tops and toy cars needs, then simulates the workshop that makes them. The first campaign is specified but not written.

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

Eight tops remain to be assembled, so the workshop must make 5 bodies and 7 shafts. A body takes two units of wood and a shaft takes one: 17 units in all, 5 more than the stock. The calculation only advises; it changes no stock.

A second number orders toy cars. A car takes one chassis, four wheels and two shafts, the same shafts as the tops:

```bash
cargo run --locked -- 10 5 --shafts 6
```

```text
Bodies to make: 10
Shafts to make: 14
Wheels to make: 20
Chassis to make: 5
Missing wood: 69
```

### Run the workshop

Add `--run` to simulate the work. One lathe turns the bodies, the shafts and the wheels, one saw cuts the chassis, and one bench assembles the toys:

```bash
cargo run --locked -- 1 --wood 180 --run
```

```text
Bodies to make: 1
Shafts to make: 1
Missing wood: 0

Tops ready: 1
Wood left: 177
Time needed: 0 h 40 min
```

If something runs out, the program says why it stopped. The workshop runs day and night for now: the elves and their hours are not simulated yet.

### Choose the order of work

By default, the lathe turns all the bodies before the shafts. With six units of wood for three tops, it makes three bodies, no shaft, and so no top. Choose your own order with `--order`:

```bash
cargo run --locked -- 3 --wood 6 --run --order bodies=2,shafts=2
```

This time, two tops are ready. The list takes `bodies`, `shafts`, `wheels`, `chassis`, `tops` and `cars`, as many times as you like. Without a number, a lot is all that is left to make; what you leave out comes last. A free station takes the first lot that has its parts, so a lot that waits lets the next ones pass. The stations share the wood: an idle saw takes some for a chassis even when the tops come first in your list.

Recipes and durations are in [`content/workshop.toml`](content/workshop.toml). Change the file and build again: no code to touch.

### Save and resume

Pause with `--until`, in minutes from the start, and keep the game in a file with `--save`. An existing file is replaced.

```bash
cargo run --locked -- 1 --wood 180 --run --until 25 --save game.toml
cargo run --locked -- --resume game.toml
```

The second command ends with the same result as a game that never stopped. A saved game keeps its order and its recipes, even if the content has changed since. A damaged file is refused.

## Open the window

```bash
cargo run --locked -p objectif-noel-window
```

Choose how many toys to make and how much wood you have, arrange the lots, and start the workshop. You see what each station does and what each lot waits for. You can still change the order of the lots while the workshop runs; the piece in progress is always finished. Pause, change the speed, go to the end, save and load. The saved games are the same as those of the command line.

The window needs Rust 1.95 or later, a little more than the game itself, and does not support screen readers yet.

## Languages

The programs speak English and French. They follow the language of your system, or the `--lang` option:

```bash
cargo run --locked -- 10 --lang fr
```

Each language is one simple file in [`locales/`](locales). To add yours, see [how to translate](CONTRIBUTING.md#translate). Some error messages about the command line itself are always in English.

## Code

- [`src/requirements.rs`](src/requirements.rs) computes what to make from the recipes, independent of any display.
- [`src/workshop.rs`](src/workshop.rs) sets up the workshop and runs it with the engine.
- [`src/texts.rs`](src/texts.rs) loads the language files.
- [`src/main.rs`](src/main.rs) is the command-line program.
- [`window/`](window) is the window, a separate program built with [egui](https://github.com/emilk/egui). It holds no rule of the game.
- [`tests/command.rs`](tests/command.rs) covers the command line, and [`tests/workshop.rs`](tests/workshop.rs) checks that the calculation and the simulation agree.

## Shared engine

Objectif Noël is built on [Simwright](https://github.com/clacharm/simwright), a simulation engine shared with [Deep Belt](https://github.com/clacharm/deep-belt). The engine runs the clock, the stocks and the machines; the game brings its content and its rules. To work with the engine, read its [user guide](https://github.com/clacharm/simwright/blob/main/docs/USING.md).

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
