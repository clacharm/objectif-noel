use std::process::ExitCode;

use clap::{Arg, ArgAction, CommandFactory, FromArgMatches, Parser};
use objectif_noel::workshop::{self, Stock};
use objectif_noel::{texts, top_requirements};
use simwright::localization::requested_language;

// Les textes de l'aide viennent de `locales/`, clés `help.<nom du champ>`.
#[derive(Parser)]
#[command(version)]
struct Arguments {
    #[arg(value_name = "N")]
    demand: u32,
    #[arg(long, visible_alias = "toupies", value_name = "N", default_value_t = 0)]
    tops: u32,
    #[arg(long, visible_alias = "corps", value_name = "N", default_value_t = 0)]
    bodies: u32,
    #[arg(long, visible_alias = "axes", value_name = "N", default_value_t = 0)]
    shafts: u32,
    #[arg(long, visible_alias = "bois", value_name = "N", default_value_t = 0)]
    wood: u64,
    #[arg(long)]
    run: bool,
    #[arg(long, value_name = "CODE")]
    lang: Option<String>,
}

/// Remplace les textes de l'aide par ceux de la langue choisie.
fn localized(command: clap::Command, say: impl Fn(&str) -> String) -> clap::Command {
    let template = format!(
        "{{about}}\n\n{} {{usage}}\n\n{}\n{{positionals}}\n\n{}\n{{options}}",
        say("help.usage"),
        say("help.arguments"),
        say("help.options")
    );
    command
        .about(say("help.about"))
        .help_template(template)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(Arg::new("help").short('h').long("help").action(ArgAction::Help))
        .arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .action(ArgAction::Version),
        )
        .mut_args(|argument| {
            let key = format!("help.{}", argument.get_id());
            argument.help(say(&key))
        })
}

fn main() -> ExitCode {
    let texts = match texts::load() {
        Ok(texts) => texts,
        Err(error) => {
            eprintln!("locales: {error}");
            return ExitCode::FAILURE;
        }
    };
    let request = requested_language(std::env::args(), |name| std::env::var(name).ok());
    let language = texts.choose(&request);
    let matches = localized(Arguments::command(), |key| texts.text(language, key, &[])).get_matches();
    let args = Arguments::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    let needs = top_requirements(args.demand, args.tops, args.bodies, args.shafts, args.wood);
    let lines: [(&str, &dyn std::fmt::Display); 3] = [
        ("requirements.bodies", &needs.bodies),
        ("requirements.shafts", &needs.shafts),
        ("requirements.missing_wood", &needs.missing_wood),
    ];
    for (key, count) in lines {
        println!("{}", texts.text(language, key, &[("count", count)]));
    }
    if !args.run {
        return ExitCode::SUCCESS;
    }

    let stock = Stock {
        tops: args.tops,
        bodies: args.bodies,
        shafts: args.shafts,
        wood: args.wood,
    };
    let report = match workshop::produce(workshop::CONTENT, args.demand, stock) {
        Ok(report) => report,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let (hours, minutes) = (report.minutes / 60, report.minutes % 60);
    println!();
    println!(
        "{}",
        texts.text(language, "workshop.tops", &[("count", &report.tops)])
    );
    println!(
        "{}",
        texts.text(language, "workshop.wood", &[("count", &report.wood)])
    );
    println!(
        "{}",
        texts.text(
            language,
            "workshop.time",
            &[("hours", &hours), ("minutes", &minutes)]
        )
    );
    if let Some(stop) = report.stopped {
        let reason = texts.text(language, stop.key(), &[]);
        println!(
            "{}",
            texts.text(language, "workshop.stopped", &[("reason", &reason)])
        );
    }
    ExitCode::SUCCESS
}
