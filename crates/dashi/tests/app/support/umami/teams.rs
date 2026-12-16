//! The teams of the user.

use serde_json::json;
use wiremock::{Request, ResponseTemplate};

use super::{State, Version, answers};

pub type TeamId = String;

/// What the user is in a team.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Member,
}

pub struct Team {
    id: TeamId,
    name: String,
    role: Role,
}

impl Team {
    /// The team number `number` of the Server.
    pub fn new(number: usize, name: &str, role: Role) -> Self {
        Self {
            id: format!("00000000-0000-4000-a000-{number:012}"),
            name: name.to_owned(),
            role,
        }
    }

    pub fn id(&self) -> TeamId {
        self.id.clone()
    }

    /// Whether `includeTeams` covers the team. v3.4.0 leaves out those the user is a plain
    /// member of.
    pub fn is_included(&self, version: Version) -> bool {
        version != Version::V3_4_0 || self.role == Role::Owner
    }
}

/// `GET /api/me/teams`
pub fn list(state: &State, request: &Request) -> ResponseTemplate {
    let rows: Vec<_> = state
        .teams
        .iter()
        .map(|team| json!({"id": team.id, "name": team.name, "logoUrl": null, "members": []}))
        .collect();
    answers::page(state, &rows, request)
}
