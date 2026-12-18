//! Application state and frame loop. Views live in the sibling modules.

#[cfg(feature = "demo")]
mod demo;
mod detail;
mod icons;
mod jobs;
mod privacy;
mod sidebar;
mod table;
mod toolbar;

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

use eframe::egui::{self, Key, TextureHandle};

use crate::cfx::analysis::{self, ArtifactVersions, DetailInfo, EndpointKind, ForumProfile, ProbeResult};
use crate::cfx::filter::{self, Filters, Query, SortKey};
use crate::cfx::http::{self, Http};
use crate::cfx::report;
use crate::cfx::server::ServerEntry;
use crate::i18n::{Lang, Strings, fmt};
use crate::ui::flags::Flags;
use crate::ui::theme;
use icons::IconCache;
use jobs::{Jobs, Load, Msg};

const MAX_CACHED_DETAILS: usize = 300;
const MAX_DIAG: usize = 60;
static HEADER_LOGO: &[u8] = include_bytes!("../../assets/logo/logo-64.png");

enum ListState {
    Idle,
    Loading(u64),
    Loaded { at: Instant, skipped: usize },
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Overview,
    Vars,
    Resources,
    Players,
}

struct Toast {
    text: String,
    at: Instant,
    ok: bool,
}

/// Dropdown values with counts, rebuilt when the list loads.
#[derive(Default)]
struct Options {
    langs: Vec<(String, usize)>,
    countries: Vec<(String, usize)>,
    tags: Vec<(String, usize)>,
    builds: Vec<(String, usize)>,
}

pub struct App {
    jobs: Jobs,
    rx: Receiver<Msg>,
    icons: IconCache,
    flags: Option<Flags>,
    header_logo: Option<TextureHandle>,

    lang: Lang,
    show_logos: bool,
    allow_direct: bool,

    list_state: ListState,
    servers: Vec<ServerEntry>,
    index: HashMap<String, usize>,
    options: Options,
    filters: Filters,
    query: Query,
    filtered: Vec<usize>,
    filtered_players: i64,
    total_players: i64,

    selected: Option<String>,
    tab: Tab,
    details: HashMap<String, Load<DetailInfo>>,
    versions: HashMap<String, Load<ArtifactVersions>>,
    forum: HashMap<String, Load<ForumProfile>>,
    probes: HashMap<String, Load<ProbeResult>>,
    rdns: HashMap<String, Load<String>>,

    manual_code: String,
    res_filter: String,
    var_filter: String,
    toast: Option<Toast>,
    /// Recent failures for "Copy diagnostics" (no personal data).
    diag: VecDeque<(Instant, String)>,
    privacy_form: privacy::PrivacyForm,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        theme::apply(&ctx);
        let (tx, rx) = channel();
        let jobs = Jobs { http: Http::default(), tx, ctx: ctx.clone() };
        let header_logo = crate::ui::decode_image(HEADER_LOGO, 64)
            .ok()
            .map(|img| ctx.load_texture("app-logo", img, egui::TextureOptions::LINEAR));
        let mut app = Self {
            icons: IconCache::new(&jobs),
            flags: Flags::load(&ctx),
            header_logo,
            jobs,
            rx,
            lang: Lang::detect(),
            show_logos: true,
            allow_direct: false,
            list_state: ListState::Idle,
            servers: Vec::new(),
            index: HashMap::new(),
            options: Options::default(),
            filters: Filters::default(),
            query: Query::default(),
            filtered: Vec::new(),
            filtered_players: 0,
            total_players: 0,
            selected: None,
            tab: Tab::Overview,
            details: HashMap::new(),
            versions: HashMap::new(),
            forum: HashMap::new(),
            probes: HashMap::new(),
            rdns: HashMap::new(),
            manual_code: String::new(),
            res_filter: String::new(),
            var_filter: String::new(),
            toast: None,
            diag: VecDeque::new(),
            privacy_form: privacy::PrivacyForm::default(),
        };
        app.start();
        app
    }

    fn start(&mut self) {
        #[cfg(feature = "demo")]
        self.jobs.send(Msg::ListDone(Ok((demo::servers(), 0))));
        #[cfg(not(feature = "demo"))]
        self.load_list();
    }

    fn s(&self) -> &'static Strings {
        self.lang.strings()
    }

    fn load_list(&mut self) {
        if !matches!(self.list_state, ListState::Loading(_)) {
            self.list_state = ListState::Loading(0);
            self.jobs.server_list();
        }
    }

    fn load_detail(&mut self, id: &str) {
        if self.details.len() > MAX_CACHED_DETAILS {
            self.details.clear();
        }
        self.details.insert(id.to_string(), Load::Loading);
        self.jobs.detail(id.to_string());
    }

    /// Follow-up requests once detail (or fallback) data is known.
    fn after_detail(&mut self, d: &DetailInfo) {
        let platform = analysis::parse_version(&d.server_version).platform;
        if !platform.is_empty() && !self.versions.contains_key(&platform) {
            self.versions.insert(platform.clone(), Load::Loading);
            self.jobs.versions(platform);
        }
        if let Some(user) = analysis::forum_username(d).filter(|u| !self.forum.contains_key(u)) {
            self.forum.insert(user.clone(), Load::Loading);
            self.jobs.forum(user);
        }
        self.run_direct(&d.id, &d.connect_end_points);
    }

    /// Opt-in direct query + reverse DNS; targets are validated in `http`.
    fn run_direct(&mut self, id: &str, endpoints: &[String]) {
        if !self.allow_direct {
            return;
        }
        for ep in endpoints {
            if http::probe_base(ep).is_ok() && !self.probes.contains_key(ep) {
                self.probes.insert(ep.clone(), Load::Loading);
                self.jobs.probe(id.to_string(), ep.clone());
            }
            if matches!(analysis::classify_endpoint(ep), EndpointKind::Direct { public: true, .. }) && !self.rdns.contains_key(ep)
            {
                self.rdns.insert(ep.clone(), Load::Loading);
                self.jobs.rdns(ep.clone());
            }
        }
    }

    fn handle_messages(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::ListProgress(n) => {
                    if matches!(self.list_state, ListState::Loading(_)) {
                        self.list_state = ListState::Loading(n);
                    }
                }
                Msg::ListDone(Ok((list, skipped))) => self.set_servers(list, skipped),
                Msg::ListDone(Err(e)) => {
                    self.note("server list", &e);
                    self.list_state = ListState::Failed(e);
                }
                Msg::Detail(id, Ok(d)) => {
                    self.after_detail(&d);
                    self.details.insert(id, Load::Done(*d));
                }
                Msg::Detail(id, Err(e)) => {
                    self.note(&format!("detail {id}"), &e);
                    if let Some(fallback) = self.entry(&id).map(DetailInfo::from_entry) {
                        self.after_detail(&fallback);
                    }
                    self.details.insert(id, Load::Failed(e));
                }
                Msg::Icon(id, r) => {
                    if let Err(e) = &r {
                        self.note(&format!("logo {id}"), e);
                    }
                    self.icons.finish(ctx, id, r);
                }
                Msg::Versions(p, r) => {
                    if let Err(e) = &r {
                        self.note(&format!("versions {p}"), e);
                    }
                    self.versions.insert(p, r.into());
                }
                Msg::Forum(u, r) => {
                    if let Err(e) = &r {
                        self.note("forum profile", e);
                    }
                    self.forum.insert(u, r.into());
                }
                Msg::Probe(id, ep, r) => {
                    for e in r.errors.iter().chain(&r.players_error) {
                        self.note(&format!("direct {id}"), e);
                    }
                    if let Some(icon) = &r.icon {
                        self.icons.offer(ctx, &id, icon);
                    }
                    self.probes.insert(ep, Load::Done(*r));
                }
                Msg::Rdns(ep, r) => {
                    self.rdns.insert(ep, r.into());
                }
                Msg::IpCheck(r) => {
                    if let Err(e) = &r {
                        self.note("ip check", e);
                    }
                    self.privacy_form.ip_check = Some(r.into());
                }
                Msg::TorDetected(port) => self.privacy_form.tor_detect = Some(Load::Done(port)),
            }
        }
    }

    fn note(&mut self, what: &str, err: &str) {
        if self.diag.len() >= MAX_DIAG {
            self.diag.pop_front();
        }
        self.diag.push_back((Instant::now(), format!("[{what}] {err}")));
    }

    fn diagnostics(&self) -> String {
        let state = match &self.list_state {
            ListState::Idle => "idle".to_string(),
            ListState::Loading(n) => format!("loading ({n} bytes)"),
            ListState::Loaded { skipped, .. } => format!("loaded {} servers, {skipped} skipped", self.servers.len()),
            ListState::Failed(e) => format!("failed: {e}"),
        };
        let mut out = format!(
            "CfxLens {} diagnostics\nOS: {} {}\nServer list: {state}\nIP protection: {}\nDirect query: {}\nLogos: {} ({} of {} listed servers publish one)\n\nRecent errors ({}):\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            privacy_label(&self.jobs.http.privacy()),
            if self.allow_direct { "on" } else { "off" },
            if self.show_logos { "on" } else { "off" },
            self.servers.iter().filter(|s| s.logo_url.is_some()).count(),
            self.servers.len(),
            self.diag.len(),
        );
        for (at, line) in self.diag.iter().rev() {
            out.push_str(&format!("- {:>4}s ago {line}\n", at.elapsed().as_secs()));
        }
        out
    }

    fn set_servers(&mut self, list: Vec<ServerEntry>, skipped: usize) {
        self.list_state = ListState::Loaded { at: Instant::now(), skipped };
        self.index = list.iter().enumerate().map(|(i, s)| (s.id.clone(), i)).collect();
        self.total_players = list.iter().map(|s| i64::from(s.clients)).sum();

        self.options = Options {
            langs: filter::count_values(list.iter().map(|s| s.lang.as_str()).filter(|l| !l.is_empty())),
            countries: filter::count_values(list.iter().map(|s| s.country.as_str()).filter(|c| !c.is_empty())),
            tags: filter::count_values(list.iter().flat_map(|s| s.tags.iter().map(String::as_str)))
                .into_iter()
                .take(300)
                .collect(),
            builds: filter::count_values(list.iter().map(|s| s.gamebuild.as_str()).filter(|b| !b.is_empty())),
        };
        self.servers = list;
        self.refilter(true);
    }

    fn refilter(&mut self, query_changed: bool) {
        if query_changed {
            self.query = filter::parse_query(&self.filters.query);
        }
        self.filtered = filter::apply(&self.servers, &self.filters, &self.query);
        self.filtered_players = self.filtered.iter().map(|&i| i64::from(self.servers[i].clients)).sum();
    }

    fn entry(&self, id: &str) -> Option<&ServerEntry> {
        self.index.get(id).map(|&i| &self.servers[i])
    }

    fn select(&mut self, id: String) {
        if !self.details.contains_key(&id) {
            self.load_detail(&id);
        }
        if self.selected.as_deref() != Some(id.as_str()) {
            self.res_filter.clear();
            self.var_filter.clear();
        }
        self.selected = Some(id);
    }

    fn set_sort(&mut self, key: SortKey) {
        if self.filters.sort == key {
            self.filters.sort_desc = !self.filters.sort_desc;
        } else {
            self.filters.sort = key;
            self.filters.sort_desc = key.default_desc();
        }
        self.refilter(false);
    }

    /// Endpoints of the selection (detail data, else list data).
    fn selected_endpoints(&self) -> Vec<String> {
        let Some(id) = &self.selected else { return Vec::new() };
        match self.details.get(id).and_then(Load::done) {
            Some(d) => d.connect_end_points.clone(),
            None => self.entry(id).map(|e| e.connect_end_points.clone()).unwrap_or_default(),
        }
    }

    fn copy(&mut self, ctx: &egui::Context, text: String, what: &str) {
        ctx.copy_text(text);
        self.toast = Some(Toast { text: format!("✔ {}", fmt(self.s().copied, &[&what])), at: Instant::now(), ok: true });
    }

    fn toast_ok(&mut self, text: &str) {
        self.toast = Some(Toast { text: format!("✔ {text}"), at: Instant::now(), ok: true });
    }

    fn error_toast(&mut self, text: &str) {
        self.toast = Some(Toast { text: format!("✖ {text}"), at: Instant::now(), ok: false });
    }

    fn open_url(ctx: &egui::Context, url: &str) {
        if http::is_safe_to_open(url) {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
    }

    fn num(&self, n: i64) -> String {
        crate::ui::fmt_num(n, self.lang.thousands_sep())
    }

    fn report(&self, d: &DetailInfo) -> String {
        let rdns: Vec<(String, String)> = d
            .connect_end_points
            .iter()
            .filter_map(|ep| self.rdns.get(ep).and_then(Load::done).map(|h| (ep.clone(), h.clone())))
            .collect();
        let input = report::ReportInput {
            detail: d,
            versions: self.versions.get(&analysis::parse_version(&d.server_version).platform).and_then(Load::done),
            forum: analysis::forum_username(d).and_then(|u| self.forum.get(&u)).and_then(Load::done),
            probe: d.connect_end_points.iter().find_map(|ep| self.probes.get(ep).and_then(Load::done)),
            rdns: &rdns,
        };
        report::build(self.lang, &input)
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (refresh, find, esc) =
            ctx.input(|i| (i.key_pressed(Key::F5), i.modifiers.command && i.key_pressed(Key::F), i.key_pressed(Key::Escape)));
        if refresh {
            self.load_list();
        }
        if find {
            ctx.memory_mut(|m| m.request_focus(sidebar::search_id()));
        }
        if esc && ctx.memory(|m| m.focused().is_none()) {
            self.selected = None;
        }
    }
}

/// Route summary for diagnostics; never includes proxy credentials or addresses.
fn privacy_label(p: &http::Privacy) -> String {
    let route = match &p.route {
        http::Route::Direct => "off".to_string(),
        http::Route::Tor { port } => format!("tor:{port}"),
        http::Route::Proxy(_) => "proxy".to_string(),
    };
    format!("{route}, all traffic: {}, rotate: {}", p.all_traffic, p.rotate)
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_messages(&ctx);
        self.shortcuts(&ctx);

        let bar = |y| egui::Frame::new().fill(theme::BG).inner_margin(egui::Margin::symmetric(12, y));
        let side = egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(12, 8));
        egui::Panel::top("toolbar").frame(bar(8)).show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status").frame(bar(4)).show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("filters")
            .frame(side)
            .resizable(true)
            .default_size(260.0)
            .min_size(230.0)
            .max_size(420.0)
            .show(ui, |ui| self.sidebar(ui));
        egui::Panel::right("details")
            .frame(side)
            .resizable(true)
            .default_size(540.0)
            .min_size(400.0)
            .max_size(1100.0)
            .show(ui, |ui| self.detail_panel(ui));
        self.privacy_window(&ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(egui::Margin::symmetric(8, 6)))
            .show(ui, |ui| self.server_table(ui));
    }
}
