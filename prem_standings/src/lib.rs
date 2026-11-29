use std::fmt::Formatter;

use time::OffsetDateTime;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct PremStandingsResponse {
    data: ResponseStructure,
    metadata: Metadata,
    status: String
}

#[derive(Deserialize, Debug)]
pub struct Metadata {
    createdAt: String
}

#[derive(Deserialize, Debug)]
pub struct ResponseStructure {
    id: String,
    provider: String,
    annotation: Option<String>,
    competition: CompetitionDetail,
    competitionid: Option<u16>,
    groups: Vec<GroupInfo>,
    pools: Option<String>,
    seasonId: u32
}

#[derive(Deserialize, Debug)]
pub struct CompetitionDetail {
    longName: String,
    name: String,
    round: u8,
    shortName: String
}

#[derive(Deserialize, Debug)]
pub struct GroupInfo {
    id: Option<String>,
    name: String,
    teams: Vec<TeamStanding>
}

#[derive(Deserialize, Debug)]
pub struct TeamStanding {
    bonus: u8,
    byes: u8,
    drawn: u8,
    imageUrl: String,
    imageUrls: ImageUrls,
    losingBonus: u8,
    lost: u8,
    name: String,
    played: u8,
    points: u8,
    pointsAgainst: u16,
    pointsDiff: i16,
    pointsFor: u16,
    poolName: Option<String>,
    position: u8,
    previousPosition: Option<u8>,
    previousPositionDate: Option<String>,
    teamId: u16,
    triesAgainst: u8,
    triesBonus: u8,
    triesFor: u8,
    won: u8
}

impl std::fmt::Display for TeamStanding {
    fn fmt(&self, _: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        print!("{} - {} {} {} {} {} {} {} {} {}, {}", self.position, self.name, self.played, self.won, self.lost, self.drawn, self.pointsFor, self.pointsAgainst, self.pointsDiff, self.bonus, self.points);
    Ok(())
    }
}

#[derive(Deserialize, Debug)]
pub struct ImageUrls {
    ON_LIGHT: Option<String>,
    DEFAULT: String
}

pub fn get_prem_standings() -> Result<(), Box<dyn std::error::Error>> {
    let year = OffsetDateTime::now_utc().year();
    let url = format!("https://rugby-union-feeds.incrowdsports.com/v1/tables/1011?provider=rugbyviz&season={}01", year);
    let mut binding = ureq::get(url)
        .header("X-APP-ID", "web")
        .header("X-REALM", "prl")
        .header("X-API-KEY", "zDiLQ9o18oVrwn30etwT")
        .call()?;

    let resp = binding.body_mut().read_json::<PremStandingsResponse>().unwrap();
   
    for team_standing in &resp.data.groups[0].teams {
        println!("{}", team_standing);
    }
    Ok(())
}
