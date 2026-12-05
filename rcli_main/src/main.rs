use clap::{Args, Parser, Subcommand};
use prem_standings::get_prem_standings;
use rcli_config::get_rcli_config;
use wr_rankings::{GenderParam, get_int_rankings};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct RugbyCli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// See rankings for international teams
    #[command(subcommand)]
    Rankings(RankingGenders),
    /// See current standings for competitions
    #[command(subcommand)]
    Standings(CompetitionStandings),
}

#[derive(Subcommand)]
enum RankingGenders {
    /// See men's international rankings
    Mens {
        #[command(flatten)]
        rankings_args: RankingArgs,
    },
    /// See women's international rankings
    Womens {
        #[command(flatten)]
        rankings_args: RankingArgs,
    },
}

#[derive(Args, Debug)]
struct RankingArgs {
    /// The Maximum Number of Teams to Show. Defaults to 30.
    #[arg(short, long, default_value_t = 30)]
    max: u8,
}

#[derive(Args, Debug)]
struct StandingsArgs {
    /// Whether or not to show in table format
    #[arg(short, long, default_value_t = false)]
    table: bool,
}

#[derive(Subcommand)]
enum CompetitionStandings {
    Prem {
        #[command(flatten)]
        standings_args: StandingsArgs,
    },
    Champ,
    Mlr,
    Top14,
    Urc,
    Jtlr,
    SuperRugby,
    Rsa,
    CurrieCup,
}

fn main() {
    let rcli_config = get_rcli_config().expect("Error parsing config.");
    let rugby_cli = RugbyCli::parse();

    match &rugby_cli.command {
        Commands::Rankings(gender) => match &gender {
            RankingGenders::Mens { rankings_args } => {
                let _ = get_int_rankings(GenderParam::MRU, rankings_args.max);
            }
            RankingGenders::Womens { rankings_args } => {
                let _ = get_int_rankings(GenderParam::WRU, rankings_args.max);
            }
        },
        Commands::Standings(competition) => {
            match &competition {
                CompetitionStandings::Prem { standings_args } => {
                    let _ = get_prem_standings(&rcli_config.prem.api_key, standings_args.table);
                }
                _ => todo!(),
            };
        }
    }
}
