//! The Websites of the user and of their teams.

use serde_json::{Value, json};
use wiremock::{Request, ResponseTemplate};

use super::{
    State, answers,
    charts::Visitors,
    key_figures::Figures,
    teams::TeamId,
    traffic::{DayCount, HourCount},
};

pub struct Website {
    id: String,
    name: String,
    domain: Option<String>,
    /// The team it belongs to, else the user.
    team: Option<TeamId>,
    pub visitors: Visitors,
    pub figures: Figures,
    pub previous_figures: Figures,
    pub traffic: Vec<DayCount>,
    pub hourly_traffic: Vec<HourCount>,
}

impl Website {
    /// The Website number `number` of the Server. Umami refuses an id that is not a UUID.
    pub fn new(number: usize, name: &str, domain: Option<&str>, team: Option<TeamId>) -> Self {
        Self {
            id: format!("00000000-0000-4000-8000-{number:012}"),
            name: name.to_owned(),
            domain: domain.map(str::to_owned),
            team,
            visitors: Visitors::default(),
            figures: Figures::default(),
            previous_figures: Figures::default(),
            traffic: Vec::new(),
            hourly_traffic: Vec::new(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn rename(&mut self, name: &str) {
        self.name = name.to_owned();
    }

    fn json(&self) -> Value {
        let user = self
            .team
            .is_none()
            .then_some("00000000-0000-4000-9000-000000000001");
        json!({
            "id": self.id,
            "name": self.name,
            "domain": self.domain,
            "userId": user,
            "teamId": self.team,
            "createdAt": "2026-10-17T00:00:00.000Z",
            "deletedAt": null,
        })
    }
}

/// `GET /api/websites`. Any value of `includeTeams` adds the Websites of the teams.
pub fn list(state: &State, request: &Request) -> ResponseTemplate {
    let include_teams = answers::query(request, "includeTeams").is_some();
    let is_listed = |website: &&Website| match &website.team {
        None => true,
        Some(id) => {
            include_teams
                && state
                    .teams
                    .iter()
                    .any(|team| team.id() == *id && team.is_included(state.version))
        }
    };
    let rows: Vec<_> = state
        .websites
        .iter()
        .filter(is_listed)
        .map(Website::json)
        .collect();
    answers::page(state, &rows, request)
}

/// `GET /api/teams/{id}/websites`
pub fn list_of_team(state: &State, team: &str, request: &Request) -> ResponseTemplate {
    let rows: Vec<_> = state
        .websites
        .iter()
        .filter(|website| website.team.as_deref() == Some(team))
        .map(Website::json)
        .collect();
    answers::page(state, &rows, request)
}
