#![allow(dead_code)]

use std::fmt::Formatter;

use cli_table::{Cell, CellStruct, Table, print_stdout};
use serde::Deserialize;
use time::OffsetDateTime;

#[derive(Deserialize, Debug)]
pub struct PremStandingsResponse {
    #[allow(non_snake_case)]
    data: ResponseStructure,
    metadata: Metadata,
    status: String,
}

#[derive(Deserialize, Debug)]
pub struct Metadata {
    #[allow(non_snake_case)]
    createdAt: String,
}

#[derive(Deserialize, Debug)]
pub struct ResponseStructure {
    id: String,
    provider: String,
    annotation: Option<String>,
    competition: CompetitionDetail,
    competition_id: Option<u16>,
    groups: Vec<GroupInfo>,
    pools: Option<String>,
    #[allow(non_snake_case)]
    seasonId: u32,
}

#[derive(Deserialize, Debug)]
pub struct CompetitionDetail {
    #[allow(non_snake_case)]
    longName: String,
    name: String,
    round: u8,
    #[allow(non_snake_case)]
    shortName: String,
}

#[derive(Deserialize, Debug)]
pub struct GroupInfo {
    id: Option<String>,
    name: String,
    teams: Vec<TeamStanding>,
}

#[derive(Deserialize, Debug)]
pub struct TeamStanding {
    bonus: u8,
    byes: u8,
    drawn: u8,
    #[allow(non_snake_case)]
    imageUrl: String,
    #[allow(non_snake_case)]
    imageUrls: ImageUrls,
    #[allow(non_snake_case)]
    losingBonus: u8,
    lost: u8,
    name: String,
    played: u8,
    points: u8,
    #[allow(non_snake_case)]
    pointsAgainst: u16,
    #[allow(non_snake_case)]
    pointsDiff: i16,
    #[allow(non_snake_case)]
    pointsFor: u16,
    #[allow(non_snake_case)]
    poolName: Option<String>,
    position: u8,
    #[allow(non_snake_case)]
    previousPosition: Option<u8>,
    #[allow(non_snake_case)]
    previousPositionDate: Option<String>,
    #[allow(non_snake_case)]
    teamId: u16,
    #[allow(non_snake_case)]
    triesAgainst: u8,
    #[allow(non_snake_case)]
    triesBonus: u8,
    #[allow(non_snake_case)]
    triesFor: u8,
    won: u8,
}

impl std::fmt::Display for TeamStanding {
    fn fmt(&self, _: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        print!(
            "{} - {} {} {} {} {} {} {} {} {}, {}",
            self.position,
            self.name,
            self.played,
            self.won,
            self.lost,
            self.drawn,
            self.pointsFor,
            self.pointsAgainst,
            self.pointsDiff,
            self.bonus,
            self.points
        );
        Ok(())
    }
}

#[derive(Deserialize, Debug)]
pub struct ImageUrls {
    #[allow(non_snake_case)]
    ON_LIGHT: Option<String>,
    #[allow(non_snake_case)]
    DEFAULT: String,
}

pub fn get_prem_standings(
    api_key: &String,
    table_format: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let year = OffsetDateTime::now_utc().year();
    let url = format!(
        "https://rugby-union-feeds.incrowdsports.com/v1/tables/1011?provider=rugbyviz&season={}01",
        year
    );
    let mut binding = ureq::get(url)
        .header("X-APP-ID", "web")
        .header("X-REALM", "prl")
        .header("X-API-KEY", api_key)
        .call()?;

    let resp = binding
        .body_mut()
        .read_json::<PremStandingsResponse>()
        .unwrap();
    let mut table_collection: Vec<Vec<CellStruct>> = vec![];

    if !table_format {
        println!("Pos Team GP W D L For Against Diff Bonus P");
        println!("------------------------------------------");
    }

    for team in &resp.data.groups[0].teams {
        if table_format {
            table_collection.push(vec![
                team.position.cell(),
                team.name.clone().cell(),
                team.played.cell(),
                team.won.cell(),
                team.drawn.cell(),
                team.lost.cell(),
                team.pointsFor.cell(),
                team.pointsAgainst.cell(),
                team.pointsDiff.cell(),
                team.bonus.cell(),
                team.points.cell(),
            ]);
        } else {
            println!("{}", team);
        }
    }

    if table_format {
        let table = table_collection.table().title(vec![
            "", "Team", "GP", "W", "D", "L", "For", "Against", "Diff", "Bonus", "Points",
        ]);
        let _ = print_stdout(table);
    }
    Ok(())
}
