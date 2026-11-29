use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::model::{
    Competition, Cup, CupRound, CupTie, Group, NewsArticle, RosterMeta, Season, Seed, Source, Team,
    TeamParticipation, TeamRegistry,
};

#[derive(Debug, Deserialize)]
struct KnockoutAdditions {
    #[serde(default)]
    teams: Vec<Team>,
    #[serde(default)]
    participations: Vec<TeamParticipation>,
    #[serde(default)]
    cups: Vec<KnockoutCup>,
}

#[derive(Debug, Deserialize)]
struct KnockoutCup {
    competition_id: String,
    season_id: String,
    #[serde(default)]
    rounds: Vec<CupRound>,
    #[serde(default)]
    ties: Vec<CupTie>,
}

fn repair_team_text(mut text: String) -> String {
    for (bad, good) in [
        ("Hj�rring", "Hjørring"),
        ("H�jene", "Højene"),
        ("Austr�tt", "Austrått"),
        ("Vr�/B�rglum", "Vrå/Børglum"),
        ("His�y", "Hisøy"),
        ("Vig�r", "Vigør"),
        ("B�chen", "Büchen"),
        ("V�ganes", "Våganes"),
        ("Hasle-L�ren", "Hasle-Løren"),
    ] {
        text = text.replace(bad, good);
    }
    text = text
        .replace("LePa/vihre�", "LePa/vihreä")
        .replace("K�Pa", "KäPa")
        .replace("K�pyl�", "Käpylä")
        .replace("�sane", "Åsane")
        .replace("L�venstad", "Løvenstad")
        .replace("�vrevoll", "Øvrevoll")
        .replace("Ellings�y", "Ellingsøy")
        .replace("Stab�k", "Stabæk")
        .replace("Kjels�s", "Kjelsås")
        .replace("Hasle-L�ren", "Hasle-Løren")
        .replace("Oak If T�nsberg", "Oak IF Tønsberg")
        .replace("By�sen", "Byåsen")
        .replace("V�lerenga", "Vålerenga")
        .replace("Flor�", "Florø")
        .replace("Saeb�", "Sæbø")
        .replace("S�reide", "Søreide")
        .replace("H�dd", "Hødd")
        .replace("B�kkelagets", "Bækkelagets")
        .replace("H�ybr�ten", "Høybråten")
        .replace("H�vik", "Høvik")
        .replace("K�pa", "Kåpa")
        .replace("Ã¸", "ø")
        .replace("Ã¥", "å")
        .replace("Ã¦", "æ")
        .replace("Ã˜", "Ø")
        .replace("Ã…", "Å")
        .replace("Ã¤", "ä")
        .replace("Ã¡", "á")
        .replace("Ã³", "ó")
        .replace("Ã±", "ñ");
    for suffix in [
        " (Ae/I)",
        " (Ae/II)",
        " (Ae/III)",
        " (Be/I)",
        " (Be/II)",
        " (Be/III)",
        " (Ce/I)",
        " (Ce/II)",
        " (Ce/III)",
        " (Ce/IV)",
        " (De/I)",
        " (De/II)",
        " (De/III)",
    ] {
        if text.ends_with(suffix) {
            text.truncate(text.len() - suffix.len());
            break;
        }
    }
    text
}

fn repair_knockout_additions(additions: &mut KnockoutAdditions) {
    for team in &mut additions.teams {
        team.display_name = repair_team_text(team.display_name.clone());
    }
    for cup in &mut additions.cups {
        for tie in &mut cup.ties {
            tie.home_name = repair_team_text(tie.home_name.clone());
            tie.away_name = repair_team_text(tie.away_name.clone());
            tie.winner_name = tie.winner_name.clone().map(repair_team_text);
        }
    }
}

fn normalize_round_order(cup: &mut Cup) {
    for round in &mut cup.rounds {
        round.sort_order = match round.name.as_str() {
            "Final" => 6,
            "Semi-finals" => 5,
            "Quarter-finals" => 4,
            "Round of 8" => 3,
            "Round of 16" => 2,
            "Round of 32" => 1,
            "Group stage" => 0,
            _ => round.sort_order,
        };
    }
}

fn sanitize_data(seed: &mut Seed, registry: &mut TeamRegistry) {
    for competition in &mut seed.competitions {
        for season in &mut competition.seasons {
            let Some(cup) = season.cup.as_mut() else {
                continue;
            };
            match competition.id.as_str() {
                "dallas-cup" if season.id == "dallas-cup-2026" => cup.ties.retain(|tie| {
                    tie.home_name != "Oklahoma Energy FC 14B Pre-ECNL"
                        && tie.away_name != "Opponent not published"
                }),
                "micfootball" if season.id == "micfootball-2026" => {
                    cup.ties.retain(|tie| {
                        tie.round_id.as_deref() != Some("final")
                            || (tie.home_name == "FC Barcelona"
                                && tie.away_name == "Real Madrid CF")
                    });
                }
                "dana-cup" if season.id == "dana-cup-2026" => {
                    cup.ties.retain(|tie| {
                        tie.round_id.as_deref() != Some("final") || tie.note.contains("B13")
                    });
                }
                "donosti-cup" if season.id == "donosti-cup-2026" => {
                    cup.ties.retain(|tie| {
                        !((tie.home_name == "El Arca Tijuana" && tie.away_name == "Set11 Esports")
                            || (tie.home_name == "Aravaca Soccer Selection"
                                && tie.away_name == "CE Llevant Academy"))
                    });
                }
                _ => {}
            }
        }
    }

    registry.participations.retain(|participation| {
        !((participation.competition_id == "dallas-cup"
            && participation.season_id == "dallas-cup-2026"
            && participation.team_id == "dallas-oklahoma-energy-u12")
            || (participation.competition_id == "donosti-cup"
                && participation.season_id == "donosti-cup-2026"
                && matches!(
                    participation.team_id.as_str(),
                    "donosti-el-arca-tijuana"
                        | "donosti-set11-esports"
                        | "donosti-aravaca"
                        | "donosti-ce-llevant"
                ))
            || (participation.competition_id == "norway-cup"
                && participation.season_id == "norway-cup-2026"
                && matches!(participation.team_id.as_str(), "ril-j17" | "kfum-oslo")))
    });

    let mut team_ids = HashSet::new();
    registry.teams.retain(|team| {
        let stale = matches!(
            team.team_id.as_str(),
            "dallas-oklahoma-energy-u12"
                | "donosti-el-arca-tijuana"
                | "donosti-set11-esports"
                | "donosti-aravaca"
                | "donosti-ce-llevant"
                | "ril-j17"
                | "kfum-oslo"
        );
        !stale && team_ids.insert(team.team_id.clone())
    });

    let mut participation_ids = HashSet::new();
    registry
        .participations
        .retain(|participation| participation_ids.insert(participation.participation_id.clone()));
}

#[derive(Debug, Clone)]
pub struct SearchEntry {
    pub team_id: String,
    pub team_name: String,
    pub competition_id: String,
    pub competition_name: String,
    pub competition_short: String,
    pub group_id: String,
    pub group_name: String,
    pub season_id: String,
    pub season_label: String,
}

#[derive(Debug, Clone)]
pub struct AppData {
    pub seed: Seed,
    pub competitions: HashMap<String, Competition>,
    pub news: HashMap<String, NewsArticle>,
    pub sources: HashMap<String, Source>,
    pub team_registry: TeamRegistry,
    pub search_index: Vec<SearchEntry>,
}

impl AppData {
    #[allow(clippy::collapsible_if)]
    pub fn from_path(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read seed file {}", path.display()))?;
        let mut seed: Seed = serde_json::from_str(&raw)
            .with_context(|| format!("cannot parse seed JSON {}", path.display()))?;
        let registry_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("team_registry.json");
        let mut team_registry = if registry_path.exists() {
            let registry_raw = std::fs::read_to_string(&registry_path)
                .with_context(|| format!("cannot read {}", registry_path.display()))?;
            serde_json::from_str(&registry_raw)
                .with_context(|| format!("cannot parse {}", registry_path.display()))?
        } else {
            TeamRegistry::default()
        };
        let additions_path = registry_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("team_registry_additions.json");
        if additions_path.exists() {
            let additions_raw = std::fs::read_to_string(&additions_path)
                .with_context(|| format!("cannot read {}", additions_path.display()))?;
            let additions: TeamRegistry = serde_json::from_str(&additions_raw)
                .with_context(|| format!("cannot parse {}", additions_path.display()))?;
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
        }

        let knockout_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("knockout_additions.json");
        if knockout_path.exists() {
            let knockout_raw = std::fs::read_to_string(&knockout_path)
                .with_context(|| format!("cannot read {}", knockout_path.display()))?;
            let mut additions: KnockoutAdditions = serde_json::from_str(&knockout_raw)
                .with_context(|| format!("cannot parse {}", knockout_path.display()))?;
            repair_knockout_additions(&mut additions);
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
            for cup_addition in additions.cups {
                if let Some(competition) = seed
                    .competitions
                    .iter_mut()
                    .find(|competition| competition.id == cup_addition.competition_id)
                {
                    if let Some(season) = competition
                        .seasons
                        .iter_mut()
                        .find(|season| season.id == cup_addition.season_id)
                    {
                        if let Some(cup) = season.cup.as_mut() {
                            for round in cup_addition.rounds {
                                if !cup.rounds.iter().any(|existing| existing.id == round.id) {
                                    cup.rounds.push(round);
                                }
                            }
                            cup.ties.extend(cup_addition.ties);
                            normalize_round_order(cup);
                        }
                    }
                }
            }
        }

        let donosti_knockout_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("donosti_knockout_additions.json");
        if donosti_knockout_path.exists() {
            let knockout_raw = std::fs::read_to_string(&donosti_knockout_path)
                .with_context(|| format!("cannot read {}", donosti_knockout_path.display()))?;
            let mut additions: KnockoutAdditions = serde_json::from_str(&knockout_raw)
                .with_context(|| format!("cannot parse {}", donosti_knockout_path.display()))?;
            repair_knockout_additions(&mut additions);
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
            for cup_addition in additions.cups {
                if let Some(competition) = seed
                    .competitions
                    .iter_mut()
                    .find(|competition| competition.id == cup_addition.competition_id)
                {
                    if let Some(season) = competition
                        .seasons
                        .iter_mut()
                        .find(|season| season.id == cup_addition.season_id)
                    {
                        if let Some(cup) = season.cup.as_mut() {
                            for round in cup_addition.rounds {
                                if !cup.rounds.iter().any(|existing| existing.id == round.id) {
                                    cup.rounds.push(round);
                                }
                            }
                            cup.ties.extend(cup_addition.ties);
                            normalize_round_order(cup);
                        }
                    }
                }
            }
        }

        let gothia_knockout_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("gothia_knockout_additions.json");
        if gothia_knockout_path.exists() {
            let knockout_raw = std::fs::read_to_string(&gothia_knockout_path)
                .with_context(|| format!("cannot read {}", gothia_knockout_path.display()))?;
            let mut additions: KnockoutAdditions = serde_json::from_str(&knockout_raw)
                .with_context(|| format!("cannot parse {}", gothia_knockout_path.display()))?;
            repair_knockout_additions(&mut additions);
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
            for cup_addition in additions.cups {
                if let Some(competition) = seed
                    .competitions
                    .iter_mut()
                    .find(|competition| competition.id == cup_addition.competition_id)
                {
                    if let Some(season) = competition
                        .seasons
                        .iter_mut()
                        .find(|season| season.id == cup_addition.season_id)
                    {
                        if let Some(cup) = season.cup.as_mut() {
                            for round in cup_addition.rounds {
                                if !cup.rounds.iter().any(|existing| existing.id == round.id) {
                                    cup.rounds.push(round);
                                }
                            }
                            cup.ties.extend(cup_addition.ties);
                            normalize_round_order(cup);
                        }
                    }
                }
            }
        }
        let norway_knockout_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("norway_knockout_additions.json");
        if norway_knockout_path.exists() {
            let knockout_raw = std::fs::read_to_string(&norway_knockout_path)
                .with_context(|| format!("cannot read {}", norway_knockout_path.display()))?;
            let mut additions: KnockoutAdditions = serde_json::from_str(&knockout_raw)
                .with_context(|| format!("cannot parse {}", norway_knockout_path.display()))?;
            repair_knockout_additions(&mut additions);
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
            for cup_addition in additions.cups {
                if let Some(competition) = seed
                    .competitions
                    .iter_mut()
                    .find(|competition| competition.id == cup_addition.competition_id)
                {
                    if let Some(season) = competition
                        .seasons
                        .iter_mut()
                        .find(|season| season.id == cup_addition.season_id)
                    {
                        if let Some(cup) = season.cup.as_mut() {
                            for round in cup_addition.rounds {
                                if !cup.rounds.iter().any(|existing| existing.id == round.id) {
                                    cup.rounds.push(round);
                                }
                            }
                            cup.ties.extend(cup_addition.ties);
                            normalize_round_order(cup);
                        }
                    }
                }
            }
        }

        let micfootball_knockout_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("micfootball_knockout_additions.json");
        if micfootball_knockout_path.exists() {
            let knockout_raw = std::fs::read_to_string(&micfootball_knockout_path)
                .with_context(|| format!("cannot read {}", micfootball_knockout_path.display()))?;
            let mut additions: KnockoutAdditions = serde_json::from_str(&knockout_raw)
                .with_context(|| format!("cannot parse {}", micfootball_knockout_path.display()))?;
            repair_knockout_additions(&mut additions);
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
            for cup_addition in additions.cups {
                if let Some(competition) = seed
                    .competitions
                    .iter_mut()
                    .find(|competition| competition.id == cup_addition.competition_id)
                {
                    if let Some(season) = competition
                        .seasons
                        .iter_mut()
                        .find(|season| season.id == cup_addition.season_id)
                    {
                        if let Some(cup) = season.cup.as_mut() {
                            for round in cup_addition.rounds {
                                if !cup.rounds.iter().any(|existing| existing.id == round.id) {
                                    cup.rounds.push(round);
                                }
                            }
                            cup.ties.extend(cup_addition.ties);
                            normalize_round_order(cup);
                        }
                    }
                }
            }
        }

        let helsinki_knockout_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("helsinki_knockout_additions.json");
        if helsinki_knockout_path.exists() {
            let knockout_raw = std::fs::read_to_string(&helsinki_knockout_path)
                .with_context(|| format!("cannot read {}", helsinki_knockout_path.display()))?;
            let mut additions: KnockoutAdditions = serde_json::from_str(&knockout_raw)
                .with_context(|| format!("cannot parse {}", helsinki_knockout_path.display()))?;
            repair_knockout_additions(&mut additions);
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
            for cup_addition in additions.cups {
                if let Some(competition) = seed
                    .competitions
                    .iter_mut()
                    .find(|competition| competition.id == cup_addition.competition_id)
                {
                    if let Some(season) = competition
                        .seasons
                        .iter_mut()
                        .find(|season| season.id == cup_addition.season_id)
                    {
                        if let Some(cup) = season.cup.as_mut() {
                            for round in cup_addition.rounds {
                                if !cup.rounds.iter().any(|existing| existing.id == round.id) {
                                    cup.rounds.push(round);
                                }
                            }
                            cup.ties.extend(cup_addition.ties);
                            normalize_round_order(cup);
                        }
                    }
                }
            }
        }

        let target_usa_cup_knockout_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("target_usa_cup_knockout_additions.json");
        if target_usa_cup_knockout_path.exists() {
            let knockout_raw = std::fs::read_to_string(&target_usa_cup_knockout_path)
                .with_context(|| {
                    format!("cannot read {}", target_usa_cup_knockout_path.display())
                })?;
            let mut additions: KnockoutAdditions = serde_json::from_str(&knockout_raw)
                .with_context(|| {
                    format!("cannot parse {}", target_usa_cup_knockout_path.display())
                })?;
            repair_knockout_additions(&mut additions);
            team_registry.teams.extend(additions.teams);
            team_registry
                .participations
                .extend(additions.participations);
            for cup_addition in additions.cups {
                if let Some(competition) = seed
                    .competitions
                    .iter_mut()
                    .find(|competition| competition.id == cup_addition.competition_id)
                {
                    if let Some(season) = competition
                        .seasons
                        .iter_mut()
                        .find(|season| season.id == cup_addition.season_id)
                    {
                        if let Some(cup) = season.cup.as_mut() {
                            for round in cup_addition.rounds {
                                if !cup.rounds.iter().any(|existing| existing.id == round.id) {
                                    cup.rounds.push(round);
                                }
                            }
                            cup.ties.extend(cup_addition.ties);
                            normalize_round_order(cup);
                        }
                    }
                }
            }
        }

        for competition in &mut seed.competitions {
            if competition.id == "dallas-cup" {
                for season in &mut competition.seasons {
                    if season.id == "dallas-cup-2026" {
                        if let Some(cup) = season.cup.as_mut() {
                            cup.ties.retain(|tie| {
                                tie.home_name != "Oklahoma Energy FC 14B Pre-ECNL"
                                    && tie.away_name != "Opponent not published"
                            });
                        }
                    }
                }
            }
            if competition.id == "micfootball" {
                for season in &mut competition.seasons {
                    if season.id == "micfootball-2026" {
                        if let Some(cup) = season.cup.as_mut() {
                            cup.ties.retain(|tie| {
                                tie.round_id.as_deref() != Some("final")
                                    || [tie.home_name.as_str(), tie.away_name.as_str()].iter().any(
                                        |name| {
                                            let name = name.to_ascii_lowercase();
                                            name.contains("u12")
                                                || name.contains("barcelona")
                                                    && name.contains("real madrid")
                                        },
                                    )
                                    || (tie.home_name == "FC Barcelona"
                                        && tie.away_name == "Real Madrid CF")
                            });
                        }
                    }
                }
            }
            if competition.id == "dana-cup" {
                for season in &mut competition.seasons {
                    if season.id == "dana-cup-2026" {
                        if let Some(cup) = season.cup.as_mut() {
                            cup.ties.retain(|tie| {
                                tie.round_id.as_deref() != Some("final") || tie.note.contains("B13")
                            });
                        }
                    }
                }
            }
            if competition.id == "donosti-cup" {
                for season in &mut competition.seasons {
                    if season.id == "donosti-cup-2026" {
                        if let Some(cup) = season.cup.as_mut() {
                            cup.ties.retain(|tie| {
                                !((tie.home_name == "El Arca Tijuana"
                                    && tie.away_name == "Set11 Esports")
                                    || (tie.home_name == "Aravaca Soccer Selection"
                                        && tie.away_name == "CE Llevant Academy"))
                            });
                        }
                    }
                }
            }
        }
        sanitize_data(&mut seed, &mut team_registry);
        Ok(Self::from_seed_with_registry(seed, team_registry))
    }

    pub fn from_seed(seed: Seed) -> Self {
        Self::from_seed_with_registry(seed, TeamRegistry::default())
    }

    pub fn from_seed_with_registry(mut seed: Seed, mut team_registry: TeamRegistry) -> Self {
        sanitize_data(&mut seed, &mut team_registry);
        let competitions: HashMap<String, Competition> = seed
            .competitions
            .iter()
            .chain(seed.legacy.iter())
            .cloned()
            .map(|c| (c.id.clone(), c))
            .collect();
        let news = seed
            .news
            .iter()
            .cloned()
            .map(|n| (n.id.clone(), n))
            .collect();
        let sources = seed
            .sources
            .iter()
            .cloned()
            .map(|s| (s.id.clone(), s))
            .collect();

        let teams_by_id: HashMap<&str, &Team> = team_registry
            .teams
            .iter()
            .map(|team| (team.team_id.as_str(), team))
            .collect();
        let mut search_index = Vec::new();
        let mut seen = HashSet::new();
        for participation in &team_registry.participations {
            let Some(competition) = competitions.get(&participation.competition_id) else {
                continue;
            };
            if !competition.active {
                continue;
            }
            let Some(season) = competition
                .seasons
                .iter()
                .find(|season| season.id == participation.season_id)
            else {
                continue;
            };
            let Some(team) = teams_by_id.get(participation.team_id.as_str()) else {
                continue;
            };
            let group_id = participation
                .group_id
                .clone()
                .unwrap_or_else(|| "overall".to_string());
            let group_name = season
                .groups
                .iter()
                .find(|group| group.id == group_id)
                .map(|group| group.name.clone())
                .unwrap_or_else(|| "Team list".to_string());
            let key = format!(
                "{}|{}|{}|{}",
                team.team_id, competition.id, season.id, group_id
            );
            if !seen.insert(key) {
                continue;
            }
            search_index.push(SearchEntry {
                team_id: team.team_id.clone(),
                team_name: team.display_name.clone(),
                competition_id: competition.id.clone(),
                competition_name: competition.name.clone(),
                competition_short: competition.short_name.clone(),
                group_id,
                group_name,
                season_id: season.id.clone(),
                season_label: season.label.clone(),
            });
        }

        // Fallback for installations that have not yet generated a team registry.
        if search_index.is_empty() {
            for competition in seed.competitions.iter().filter(|c| c.active) {
                for season in &competition.seasons {
                    for group in &season.groups {
                        for row in &group.standings {
                            search_index.push(SearchEntry {
                                team_id: row.team_id.clone(),
                                team_name: row.team_name.clone(),
                                competition_id: competition.id.clone(),
                                competition_name: competition.name.clone(),
                                competition_short: competition.short_name.clone(),
                                group_id: group.id.clone(),
                                group_name: group.name.clone(),
                                season_id: season.id.clone(),
                                season_label: season.label.clone(),
                            });
                        }
                    }
                }
            }
        }
        search_index.sort_by(|a, b| {
            a.team_name
                .to_lowercase()
                .cmp(&b.team_name.to_lowercase())
                .then_with(|| a.competition_name.cmp(&b.competition_name))
                .then_with(|| a.group_name.cmp(&b.group_name))
        });

        Self {
            seed,
            competitions,
            news,
            sources,
            team_registry,
            search_index,
        }
    }

    pub fn competition(&self, id: &str) -> Option<&Competition> {
        self.competitions.get(id)
    }

    pub fn active_competitions(&self) -> impl Iterator<Item = &Competition> {
        self.seed
            .competitions
            .iter()
            .chain(self.seed.legacy.iter())
            .filter(|c| c.active)
    }

    pub fn season<'a>(
        &self,
        competition: &'a Competition,
        requested: Option<&str>,
    ) -> Option<&'a Season> {
        requested
            .and_then(|id| competition.seasons.iter().find(|s| s.id == id))
            .or_else(|| competition.seasons.iter().find(|s| s.is_current))
            .or_else(|| competition.seasons.first())
    }

    pub fn news_for(&self, season: &Season) -> Vec<&NewsArticle> {
        season
            .news_ids
            .iter()
            .filter_map(|id| self.news.get(id))
            .collect()
    }

    pub fn sources_for(&self, competition: &Competition, season: &Season) -> Vec<&Source> {
        let mut ids = competition.source_ids.clone();
        ids.extend(season.source_ids.iter().cloned());
        ids.sort();
        ids.dedup();
        ids.iter().filter_map(|id| self.sources.get(id)).collect()
    }

    pub fn group<'a>(&self, season: &'a Season, requested: Option<&str>) -> Option<&'a Group> {
        requested
            .and_then(|id| season.groups.iter().find(|g| g.id == id))
            .or_else(|| season.groups.first())
    }

    pub fn roster_for(&self, competition_id: &str, season_id: &str) -> Option<&RosterMeta> {
        self.team_registry
            .rosters
            .iter()
            .find(|roster| roster.competition_id == competition_id && roster.season_id == season_id)
    }

    pub fn teams_for<'a>(
        &'a self,
        competition_id: &str,
        season_id: &str,
        group_id: Option<&str>,
    ) -> Vec<(&'a Team, &'a TeamParticipation)> {
        let teams_by_id: HashMap<&str, &Team> = self
            .team_registry
            .teams
            .iter()
            .map(|team| (team.team_id.as_str(), team))
            .collect();
        let mut rows: Vec<(&Team, &TeamParticipation)> = self
            .team_registry
            .participations
            .iter()
            .filter(|participation| {
                participation.competition_id == competition_id
                    && participation.season_id == season_id
                    && group_id.is_none_or(|wanted| {
                        participation.group_id.as_deref().unwrap_or("overall") == wanted
                    })
            })
            .filter_map(|participation| {
                teams_by_id
                    .get(participation.team_id.as_str())
                    .map(|team| (*team, participation))
            })
            .collect();
        rows.sort_by(|a, b| {
            let round_rank = |participation: &TeamParticipation| {
                let text = format!(
                    "{} {}",
                    participation.notes.to_lowercase(),
                    participation
                        .source_title
                        .as_deref()
                        .unwrap_or_default()
                        .to_lowercase()
                );
                if text.contains("champion") {
                    5
                } else if text.contains("final") {
                    4
                } else if text.contains("semi-final") || text.contains("semifinal") {
                    3
                } else if text.contains("quarter-final") || text.contains("quarterfinal") {
                    2
                } else if text.contains("group") {
                    1
                } else {
                    0
                }
            };
            round_rank(b.1).cmp(&round_rank(a.1)).then_with(|| {
                a.0.display_name
                    .to_lowercase()
                    .cmp(&b.0.display_name.to_lowercase())
            })
        });
        rows
    }

    pub fn search(&self, query: &str) -> Vec<&SearchEntry> {
        let q = query.trim().to_lowercase();
        if q.len() < 2 {
            return Vec::new();
        }
        let competition_order = |entry: &SearchEntry| {
            self.competitions
                .get(&entry.competition_id)
                .map(|competition| competition.sort_order)
                .unwrap_or(i32::MAX)
        };
        let is_current_season = |entry: &SearchEntry| {
            self.competitions
                .get(&entry.competition_id)
                .and_then(|competition| {
                    competition
                        .seasons
                        .iter()
                        .find(|season| season.id == entry.season_id)
                })
                .is_some_and(|season| season.is_current)
        };
        let mut matches: Vec<&SearchEntry> = self
            .search_index
            .iter()
            .filter(|entry| entry.team_name.to_lowercase().contains(&q))
            .collect();
        matches.sort_by(|a, b| {
            let a_prefix = a.team_name.to_lowercase().starts_with(&q);
            let b_prefix = b.team_name.to_lowercase().starts_with(&q);
            b_prefix
                .cmp(&a_prefix)
                .then_with(|| competition_order(a).cmp(&competition_order(b)))
                .then_with(|| is_current_season(b).cmp(&is_current_season(a)))
                .then_with(|| a.team_name.to_lowercase().cmp(&b.team_name.to_lowercase()))
                .then_with(|| a.group_name.cmp(&b.group_name))
        });
        matches.truncate(20);
        matches
    }
}
