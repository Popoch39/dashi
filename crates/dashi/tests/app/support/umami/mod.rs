//! A simulated Umami, over real HTTP. It behaves as the servers the API was confirmed against: the
//! tests say what it holds and how it fares, not what it answers.

mod answers;
mod charts;
mod key_figures;
mod stranger;
mod teams;
mod traffic;
mod websites;

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use tokio::runtime::{Builder, Runtime};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate, matchers};

use charts::Visitors;
pub use key_figures::Figures;
pub use stranger::Stranger;
pub use teams::Role;
use teams::{Team, TeamId};
pub use traffic::{DayCount, HourCount};
use websites::Website;

/// Real time given to a request to come.
const PATIENCE: Duration = Duration::from_secs(10);

/// wiremock serves from a thread of its own; the runtime only drives the calls that set it up.
pub struct Umami {
    runtime: Runtime,
    server: MockServer,
    state: Arc<Mutex<State>>,
}

/// The versions whose answers differ.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    /// Too old: it has no API keys, so it refuses any.
    V2_19_0,
    /// The oldest supported one.
    V3_4_0,
    #[default]
    V3_5_1,
}

/// What the simulated Umami holds, and how it fares.
#[derive(Default)]
struct State {
    version: Version,
    /// The sub-path it lives under, such as `/analytics`.
    base_path: String,
    websites: Vec<Website>,
    /// How many Websites were ever added, those deleted since included.
    websites_added: usize,
    teams: Vec<Team>,
    /// The most rows it puts in a page, whatever is asked.
    page_limit: Option<usize>,
    delay: Duration,
    /// What the path of a slower route holds, and how long it takes.
    slow_route: Option<(&'static str, Duration)>,
    /// The names of the Websites whose curves it leaves out.
    without_figures: HashSet<String>,
    trouble: Option<Trouble>,
}

impl State {
    fn website_mut(&mut self, name: &str) -> &mut Website {
        let website = self.websites.iter_mut().find(|known| known.name() == name);
        website.expect("the Website was added")
    }
}

/// What can go wrong.
enum Trouble {
    /// Every route answers this status.
    Down(u16),
    /// The routes whose path holds `part` answer this status.
    RouteDown { part: &'static str, status: u16 },
    /// The route of the figures of several Websites refuses the API key, which others accept.
    ChartsRefused,
    /// Every route redirects to another address.
    Moved(String),
    /// The API key was revoked.
    Revoked,
    /// Something else answers at its address.
    Replaced(Stranger),
}

impl Umami {
    /// The one API key it accepts.
    pub const API_KEY: &str = "umami_TestOnly0000000000000000000000";

    /// Starts a v3.5.1 that holds nothing.
    pub fn start() -> Self {
        let runtime = Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime for the simulated Umami");
        let state = Arc::<Mutex<State>>::default();
        let server = runtime.block_on(async {
            let server = MockServer::start().await;
            Mock::given(matchers::any())
                .respond_with(Routes(state.clone()))
                .mount(&server)
                .await;
            server
        });
        Self {
            runtime,
            server,
            state,
        }
    }

    /// Its URL, without a trailing slash.
    pub fn url(&self) -> String {
        format!("{}{}", self.server.uri(), self.state().base_path)
    }

    pub fn set_version(&self, version: Version) {
        self.state().version = version;
    }

    /// Moves it under a sub-path, such as `/analytics`.
    pub fn set_base_path(&self, path: &str) {
        self.state().base_path = path.to_owned();
    }

    /// Makes it put at most `rows` rows in a page, whatever is asked.
    pub fn limit_pages(&self, rows: usize) {
        self.state().page_limit = Some(rows);
    }

    /// Makes every answer take `delay`.
    pub fn slow_down(&self, delay: Duration) {
        self.state().delay = delay;
    }

    /// Makes the routes whose path holds `part` take `delay`, and nothing else.
    pub fn slow_down_route(&self, part: &'static str, delay: Duration) {
        self.state().slow_route = Some((part, delay));
    }

    /// Makes the figures of the cards take `delay`, and nothing else.
    pub fn slow_down_charts(&self, delay: Duration) {
        self.slow_down_route("/charts", delay);
    }

    /// Makes every route answer `status`.
    pub fn break_down(&self, status: u16) {
        self.state().trouble = Some(Trouble::Down(status));
    }

    /// Makes the routes of the teams answer `status`.
    pub fn break_teams(&self, status: u16) {
        self.break_route("/teams", status);
    }

    /// Makes the routes whose path holds `part` answer `status`.
    pub fn break_route(&self, part: &'static str, status: u16) {
        self.state().trouble = Some(Trouble::RouteDown { part, status });
    }

    /// Makes the route of the figures of the cards answer `status`.
    pub fn break_charts(&self, status: u16) {
        self.break_route("/charts", status);
    }

    /// Makes the route of the cards refuse the API key, which the others still accept.
    pub fn refuse_charts(&self) {
        self.state().trouble = Some(Trouble::ChartsRefused);
    }

    /// Leaves the figures of the Websites named `name` out of the answers.
    pub fn leave_out_figures(&self, name: &str) {
        self.state().without_figures.insert(name.to_owned());
    }

    /// Makes every route redirect to the same one under `url`.
    pub fn redirect_to(&self, url: String) {
        self.state().trouble = Some(Trouble::Moved(url));
    }

    /// Revokes the API key.
    pub fn revoke_key(&self) {
        self.state().trouble = Some(Trouble::Revoked);
    }

    /// Puts something that is not Umami at its address.
    pub fn replace_with(&self, stranger: Stranger) {
        self.state().trouble = Some(Trouble::Replaced(stranger));
    }

    /// Ends the trouble it was in.
    pub fn recover(&self) {
        self.state().trouble = None;
    }

    /// Adds a Website of the user.
    pub fn add_website(&self, name: &str, domain: impl Into<Option<&'static str>>) {
        self.insert_website(name, domain.into(), None);
    }

    /// Adds a team the user belongs to.
    pub fn add_team(&self, name: &str, role: Role) -> TeamId {
        let mut state = self.state();
        let team = Team::new(state.teams.len(), name, role);
        let id = team.id();
        state.teams.push(team);
        id
    }

    /// Adds a Website of `team`.
    pub fn add_team_website(&self, team: &TeamId, name: &str, domain: &'static str) {
        self.insert_website(name, Some(domain), Some(team.clone()));
    }

    /// Gives the Website named `name` distinct `visitors` over the last 7 days, seen again and
    /// again in `half_days`.
    pub fn set_visitors(&self, name: &str, visitors: u64, half_days: &[u64]) {
        self.state().website_mut(name).visitors = Visitors::new(visitors, half_days);
    }

    fn insert_website(&self, name: &str, domain: Option<&str>, team: Option<TeamId>) {
        let mut state = self.state();
        let website = Website::new(state.websites_added, name, domain, team);
        state.websites.push(website);
        state.websites_added += 1;
    }

    /// Sets what it counted on the Website `name`, over the Period asked for and over the one
    /// before.
    pub fn set_figures(&self, name: &str, figures: Figures, previous: Figures) {
        let mut state = self.state();
        let website = state.website_mut(name);
        website.figures = figures;
        website.previous_figures = previous;
    }

    /// Sets what it counted each day on the Website `name`. It leaves the other days out.
    pub fn set_traffic(&self, name: &str, traffic: &[DayCount]) {
        let mut state = self.state();
        let website = state.websites.iter_mut().find(|known| known.name() == name);
        website.expect("the Website was added").traffic = traffic.to_vec();
    }

    /// Sets what it counted each hour on the Website `name`. It leaves the other hours out.
    pub fn set_hourly_traffic(&self, name: &str, traffic: &[HourCount]) {
        self.state().website_mut(name).hourly_traffic = traffic.to_vec();
    }

    /// Gives the Website `name` another name.
    pub fn rename_website(&self, name: &str, new_name: &str) {
        self.state().website_mut(name).rename(new_name);
    }

    /// Deletes the Website `name`.
    pub fn delete_website(&self, name: &str) {
        self.state().websites.retain(|known| known.name() != name);
    }

    /// The path of every request received, in order.
    pub fn requested_paths(&self) -> Vec<String> {
        self.received_requests()
            .iter()
            .map(|request| request.url.path().to_owned())
            .collect()
    }

    /// Waits in real time until it received a request for `path`.
    #[track_caller]
    pub fn wait_for_request(&self, path: &str) {
        let deadline = Instant::now() + PATIENCE;
        while !self.requested_paths().iter().any(|asked| asked == path) {
            assert!(Instant::now() < deadline, "{path} was never asked for");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Waits in real time until it received a request more than `count`.
    #[track_caller]
    pub fn wait_for_request_after(&self, count: usize) {
        self.wait_for_requests("", count + 1);
    }

    /// Waits in real time until it received `count` requests for a path that ends with `ending`.
    /// What it answers them is settled by then, however long it takes to send it.
    #[track_caller]
    pub fn wait_for_requests(&self, ending: &str, count: usize) {
        let deadline = Instant::now() + PATIENCE;
        while self.parameters_of(ending).len() < count {
            assert!(Instant::now() < deadline, "no request {count} for {ending}");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// The parameters of every request received for a path that ends with `ending`, in order.
    pub fn parameters_of(&self, ending: &str) -> Vec<HashMap<String, String>> {
        self.received_requests()
            .iter()
            .filter(|request| request.url.path().ends_with(ending))
            .map(|request| request.url.query_pairs().into_owned().collect())
            .collect()
    }

    fn received_requests(&self) -> Vec<Request> {
        self.runtime
            .block_on(self.server.received_requests())
            .expect("wiremock records the requests")
    }

    fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().expect("no test panics holding the state")
}

/// Answers every request from the state of the moment.
struct Routes(Arc<Mutex<State>>);

impl Respond for Routes {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let state = lock(&self.0);
        let delay = match state.slow_route {
            Some((part, slower)) if request.url.path().contains(part) => state.delay.max(slower),
            _ => state.delay,
        };
        route(&state, request).set_delay(delay)
    }
}

fn route(state: &State, request: &Request) -> ResponseTemplate {
    let Some(path) = request.url.path().strip_prefix(&state.base_path) else {
        return answers::not_found();
    };
    match &state.trouble {
        Some(Trouble::Down(status)) => return ResponseTemplate::new(*status),
        Some(Trouble::RouteDown { part, status }) if path.contains(part) => {
            return ResponseTemplate::new(*status);
        }
        Some(Trouble::ChartsRefused) if path.ends_with("/charts") => {
            return answers::unauthorized(state.version);
        }
        Some(Trouble::Moved(url)) => {
            return ResponseTemplate::new(308)
                .insert_header("location", format!("{url}{path}").as_str());
        }
        Some(Trouble::Revoked) => return answers::unauthorized(state.version),
        Some(Trouble::Replaced(stranger)) => return stranger.answer(),
        _ => {}
    }
    if !answers::is_authorized(state.version, request) {
        return answers::unauthorized(state.version);
    }
    let segments: Vec<_> = path.split('/').skip(1).collect();
    match segments.as_slice() {
        ["api", "websites"] => websites::list(state, request),
        ["api", "websites", "charts"] => charts::list(state, request),
        ["api", "websites", website, "stats"] => key_figures::of_website(state, website, request),
        ["api", "websites", website, "pageviews"] => traffic::of_website(state, website, request),
        ["api", "me", "teams"] => teams::list(state, request),
        ["api", "teams", team, "websites"] => websites::list_of_team(state, team, request),
        _ => answers::not_found(),
    }
}
