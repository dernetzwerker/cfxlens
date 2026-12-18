//! Detail analysis: parsing of the Cfx API and derived information.

use std::collections::BTreeMap;
use std::net::SocketAddr;

use serde_json::Value;

use super::http::{cfx_image_url, is_public_ip, logo_url, valid_forum_username};
use super::server::ServerEntry;
use crate::sanitize::{clean_line, escape_invisible};

#[derive(Clone, Debug, Default)]
pub struct PlayerInfo {
    pub id: i64,
    pub name: String,
    pub ping: i64,
}

#[derive(Clone, Debug, Default)]
pub struct DetailInfo {
    pub id: String,
    pub hostname: String,
    pub project_name: String,
    pub project_desc: String,
    pub clients: i64,
    pub self_reported_clients: Option<i64>,
    pub max_clients: i64,
    pub gametype: String,
    pub mapname: String,
    pub server_version: String,
    pub resources: Vec<String>,
    pub vars: BTreeMap<String, String>,
    pub players: Vec<PlayerInfo>,
    pub connect_end_points: Vec<String>,
    pub owner_name: String,
    pub owner_id: Option<i64>,
    pub owner_profile: String,
    pub owner_avatar: String,
    pub last_seen: String,
    pub support_status: String,
    pub private: Option<bool>,
    pub fallback: Option<bool>,
    pub upvote: i64,
    pub burst: i64,
    pub logo_url: Option<String>,
    pub banner_url: Option<String>,
    /// Cfx returned only anonymised placeholder players.
    pub players_hidden: bool,
    pub suspended_till: String,
    pub enhanced_host_support: Option<bool>,
    /// Pretty-printed API response with invisible characters escaped.
    pub raw_json: String,
}

impl DetailInfo {
    pub fn title(&self) -> &str {
        if self.project_name.is_empty() { &self.hostname } else { &self.project_name }
    }

    pub fn var(&self, key: &str) -> &str {
        self.vars.get(key).map_or("", String::as_str)
    }

    pub fn is_redm(&self) -> bool {
        self.var("gamename") == "rdr3"
    }

    /// Fallback built from list data when `/single/` is unavailable.
    pub fn from_entry(s: &ServerEntry) -> Self {
        Self {
            id: s.id.clone(),
            hostname: s.hostname.clone(),
            project_name: s.vars.get("sv_projectName").cloned().unwrap_or_default(),
            project_desc: s.project_desc.clone(),
            clients: s.clients.into(),
            max_clients: s.max_clients.into(),
            gametype: s.gametype.clone(),
            mapname: s.mapname.clone(),
            server_version: s.server_version.clone(),
            resources: s.resources.clone(),
            vars: s.vars.clone(),
            connect_end_points: s.connect_end_points.clone(),
            upvote: s.upvote.into(),
            burst: s.burst.into(),
            logo_url: s.logo_url.clone(),
            banner_url: s.vars.get("banner_detail").and_then(|u| cfx_image_url(u)),
            enhanced_host_support: Some(s.enhanced_host_support),
            ..Default::default()
        }
    }
}

fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => clean_line(x),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn i(v: &Value, k: &str) -> Option<i64> {
    match v.get(k)? {
        Value::Number(n) => n.as_i64(),
        Value::String(x) => x.trim().parse().ok(),
        _ => None,
    }
}

fn b(v: &Value, k: &str) -> Option<bool> {
    match v.get(k)? {
        Value::Bool(x) => Some(*x),
        Value::String(x) => Some(x == "true"),
        _ => None,
    }
}

fn str_list(v: &Value, k: &str, max: usize) -> Vec<String> {
    v.get(k)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).take(max).map(clean_line).collect())
        .unwrap_or_default()
}

/// Player entries; identifiers and IP endpoints are intentionally never read.
fn players_from(v: Option<&Value>) -> Vec<PlayerInfo> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .take(4096)
                .map(|p| PlayerInfo { id: i(p, "id").unwrap_or(-1), name: s(p, "name"), ping: i(p, "ping").unwrap_or(0) })
                .collect()
        })
        .unwrap_or_default()
}

/// True for lists made only of `{"name":"Player","id":0}` placeholders.
fn is_anonymised(players: &[PlayerInfo]) -> bool {
    !players.is_empty() && players.iter().all(|p| p.name == "Player" && p.id == 0)
}

/// `players.json` of a game server (opt-in direct query).
pub fn parse_players(bytes: &[u8]) -> Result<Vec<PlayerInfo>, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| "players.json: not JSON".to_string())?;
    if !v.is_array() {
        return Err("players.json: unexpected format".into());
    }
    Ok(players_from(Some(&v)))
}

pub fn parse_detail(code: &str, bytes: &[u8]) -> Result<DetailInfo, String> {
    let root: Value = serde_json::from_slice(bytes).map_err(|_| "response is not valid JSON".to_string())?;
    let d = root.get("Data").ok_or("server not found")?;
    let vars: BTreeMap<String, String> = d
        .get("vars")
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .take(1024)
                .map(|(k, v)| (clean_line(k), clean_line(v.as_str().map_or_else(|| v.to_string(), str::to_string).as_str())))
                .collect()
        })
        .unwrap_or_default();
    let mut players = players_from(d.get("players"));
    // Cfx now replaces real players with identical "Player" placeholders.
    let players_hidden = is_anonymised(&players);
    if players_hidden {
        players.clear();
    }
    let icon_version = i(d, "iconVersion").unwrap_or(0);
    Ok(DetailInfo {
        id: code.to_string(),
        hostname: s(d, "hostname"),
        project_name: vars.get("sv_projectName").cloned().unwrap_or_default(),
        project_desc: vars.get("sv_projectDesc").cloned().unwrap_or_default(),
        clients: i(d, "clients").unwrap_or(0),
        self_reported_clients: i(d, "selfReportedClients"),
        max_clients: i(d, "sv_maxclients").or_else(|| i(d, "svMaxclients")).unwrap_or(0),
        gametype: s(d, "gametype"),
        mapname: s(d, "mapname"),
        server_version: s(d, "server"),
        resources: str_list(d, "resources", 10_000),
        players,
        connect_end_points: str_list(d, "connectEndPoints", 16),
        owner_name: s(d, "ownerName"),
        owner_id: i(d, "ownerID"),
        owner_profile: s(d, "ownerProfile"),
        owner_avatar: s(d, "ownerAvatar"),
        last_seen: s(d, "lastSeen"),
        support_status: s(d, "support_status"),
        private: b(d, "private"),
        fallback: b(d, "fallback"),
        upvote: i(d, "upvotePower").unwrap_or(0),
        burst: i(d, "burstPower").unwrap_or(0),
        logo_url: logo_url(vars.get("icon_url").map(String::as_str), code, icon_version),
        banner_url: vars.get("banner_detail").and_then(|u| cfx_image_url(u)),
        players_hidden,
        suspended_till: Some(s(d, "suspendedTill")).filter(|t| !t.is_empty() && !t.starts_with("0001")).unwrap_or_default(),
        enhanced_host_support: b(d, "enhancedHostSupport"),
        vars,
        raw_json: escape_invisible(&serde_json::to_string_pretty(&root).unwrap_or_default()),
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EndpointKind {
    Direct {
        addr: SocketAddr,
        public: bool,
    },
    CfxProxy,
    /// Private listing: Cfx.re hides the address entirely.
    Hidden,
    Other,
}

pub fn classify_endpoint(ep: &str) -> EndpointKind {
    if let Ok(addr) = ep.trim().parse::<SocketAddr>() {
        EndpointKind::Direct { addr, public: is_public_ip(addr.ip()) }
    } else if ep.contains("private-placeholder.cfx.re") {
        EndpointKind::Hidden
    } else if ep.contains(".users.cfx.re") {
        EndpointKind::CfxProxy
    } else {
        EndpointKind::Other
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerVersion {
    pub branch: String,
    pub build: Option<u32>,
    pub platform: String,
}

/// e.g. `FXServer-master SERVER v1.0.0.7290 win32`
pub fn parse_version(s: &str) -> ServerVersion {
    let mut v = ServerVersion::default();
    for tok in s.split_whitespace() {
        if let Some(br) = tok.strip_prefix("FXServer-") {
            v.branch = br.to_string();
        } else if let Some(num) = tok.strip_prefix("v1.0.0.") {
            v.build = num.parse().ok();
        } else if matches!(tok, "win32" | "linux") {
            v.platform = tok.to_string();
        }
    }
    v
}

#[derive(Clone, Debug, Default)]
pub struct ArtifactVersions {
    pub critical: u32,
    pub recommended: u32,
    pub latest: u32,
}

pub fn parse_versions(bytes: &[u8]) -> Result<ArtifactVersions, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| "invalid version response".to_string())?;
    let n = |k: &str| i(&v, k).and_then(|x| u32::try_from(x).ok()).unwrap_or(0);
    let r = ArtifactVersions { critical: n("critical"), recommended: n("recommended"), latest: n("latest") };
    if r.latest == 0 { Err("incomplete version data".into()) } else { Ok(r) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionRating {
    Critical,
    Outdated,
    Recommended,
    Latest,
}

pub fn rate_version(build: u32, av: &ArtifactVersions) -> VersionRating {
    if av.critical > 0 && build < av.critical {
        VersionRating::Critical
    } else if av.recommended > 0 && build < av.recommended {
        VersionRating::Outdated
    } else if build >= av.latest {
        VersionRating::Latest
    } else {
        VersionRating::Recommended
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackCategory {
    Framework,
    Inventory,
    Voice,
    Database,
    Admin,
    Phone,
    Anticheat,
}

/// Placeholder name for anticheat resources that are not known by name.
pub const UNKNOWN_ANTICHEAT: &str = "?";

const STACK: &[(StackCategory, &[(&str, &str)])] = &[
    (
        StackCategory::Framework,
        &[
            ("es_extended", "ESX"),
            ("qb-core", "QBCore"),
            ("qbx_core", "Qbox"),
            ("ox_core", "Ox Core"),
            ("nd_core", "ND Core"),
            ("vrp", "vRP"),
            ("vorp_core", "VORP"),
            ("rsg-core", "RSG"),
            ("redem_roleplay", "RedEM:RP"),
        ],
    ),
    (
        StackCategory::Inventory,
        &[
            ("ox_inventory", "ox_inventory"),
            ("qb-inventory", "qb-inventory"),
            ("qs-inventory", "Quasar Inventory"),
            ("ps-inventory", "ps-inventory"),
            ("codem-inventory", "CodeM Inventory"),
            ("core_inventory", "Core Inventory"),
            ("tgiann-inventory", "tgiann-inventory"),
        ],
    ),
    (
        StackCategory::Voice,
        &[
            ("pma-voice", "pma-voice"),
            ("saltychat", "SaltyChat"),
            ("yaca-voice", "YaCA"),
            ("tokovoip_script", "TokoVOIP"),
            ("mumble-voip", "mumble-voip"),
        ],
    ),
    (StackCategory::Database, &[("oxmysql", "oxmysql"), ("mysql-async", "mysql-async"), ("ghmattimysql", "ghmattimysql")]),
    (StackCategory::Admin, &[("monitor", "txAdmin"), ("easyadmin", "EasyAdmin"), ("vmenu", "vMenu"), ("ox_lib", "ox_lib")]),
    (
        StackCategory::Phone,
        &[
            ("lb-phone", "LB Phone"),
            ("qs-smartphone", "Quasar Smartphone"),
            ("qs-smartphone-pro", "Quasar Smartphone Pro"),
            ("gksphone", "GKS Phone"),
            ("npwd", "NPWD"),
            ("qb-phone", "qb-phone"),
            ("yseries", "yPhone"),
        ],
    ),
    (
        StackCategory::Anticheat,
        &[
            ("fiveguard", "FiveGuard"),
            ("finiac", "FiniAC"),
            ("waveshield", "WaveShield"),
            ("electronac", "ElectronAC"),
            ("phoenixac", "PhoenixAC"),
            ("badger-anticheat", "Badger Anticheat"),
        ],
    ),
];

/// Heuristic detection of well-known resources.
pub fn detect_stack(resources: &[String]) -> Vec<(StackCategory, Vec<&'static str>)> {
    let lc: Vec<String> = resources.iter().map(|r| r.to_lowercase()).collect();
    let mut out = Vec::new();
    for (cat, list) in STACK {
        let mut found: Vec<&'static str> = list.iter().filter(|(res, _)| lc.iter().any(|r| r == res)).map(|(_, n)| *n).collect();
        if *cat == StackCategory::Anticheat
            && found.is_empty()
            && lc.iter().any(|r| r.contains("anticheat") || r.contains("anti-cheat"))
        {
            found.push(UNKNOWN_ANTICHEAT);
        }
        if !found.is_empty() {
            out.push((*cat, found));
        }
    }
    out
}

/// Cfx.re Element Club tier from `vars.premium`.
pub fn element_club(vars: &BTreeMap<String, String>) -> Option<&'static str> {
    match vars.get("premium")?.as_str() {
        "pt" => Some("Platinum"),
        "au" => Some("Aurum"),
        "ag" => Some("Argentum"),
        _ => None,
    }
}

#[derive(Clone, Debug, Default)]
pub struct ForumProfile {
    pub username: String,
    pub name: String,
    pub created_at: String,
    pub last_seen_at: String,
    pub last_posted_at: String,
    pub trust_level: Option<i64>,
    pub badge_count: Option<i64>,
    pub profile_views: Option<i64>,
}

pub fn parse_forum(bytes: &[u8]) -> Result<ForumProfile, String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| "invalid forum response".to_string())?;
    let u = v.get("user").ok_or("profile hidden or not found")?;
    Ok(ForumProfile {
        username: s(u, "username"),
        name: s(u, "name"),
        created_at: s(u, "created_at"),
        last_seen_at: s(u, "last_seen_at"),
        last_posted_at: s(u, "last_posted_at"),
        trust_level: i(u, "trust_level"),
        badge_count: i(u, "badge_count"),
        profile_views: i(u, "profile_view_count"),
    })
}

/// Forum username from `ownerProfile` (`https://forum.cfx.re/u/name`), else `ownerName`.
pub fn forum_username(d: &DetailInfo) -> Option<String> {
    let from_profile = d.owner_profile.split("/u/").nth(1).map(|r| r.trim_end_matches('/').to_string()).filter(|n| !n.is_empty());
    let name = from_profile.unwrap_or_else(|| d.owner_name.clone());
    valid_forum_username(&name).then_some(name)
}

#[derive(Clone, Debug, Default)]
pub struct ProbeResult {
    pub endpoint: String,
    pub info_ok: bool,
    /// Decoded `info.json` icon (PNG bytes), used when the Cfx logo is unavailable.
    pub icon: Option<Vec<u8>>,
    pub players: Option<Vec<PlayerInfo>>,
    pub players_error: Option<String>,
    pub server_version: String,
    pub info_vars: usize,
    pub info_resources: usize,
    pub has_icon: bool,
    pub request_steam_ticket: String,
    pub dyn_clients: Option<i64>,
    pub dyn_max: Option<i64>,
    pub errors: Vec<String>,
}

pub fn parse_probe(
    endpoint: &str,
    info: Result<Vec<u8>, String>,
    dynamic: Result<Vec<u8>, String>,
    players: Result<Vec<u8>, String>,
) -> ProbeResult {
    let json = |r: Result<Vec<u8>, String>| {
        r.and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|_| "not JSON (sv_requestParanoia?)".to_string()))
    };
    let mut r = ProbeResult { endpoint: endpoint.to_string(), ..Default::default() };
    match json(info) {
        Ok(v) => {
            r.info_ok = true;
            r.server_version = Some(s(&v, "server")).filter(|x| !x.is_empty()).unwrap_or_else(|| s(&v, "version"));
            r.info_vars = v.get("vars").and_then(Value::as_object).map_or(0, serde_json::Map::len);
            r.info_resources = v.get("resources").and_then(Value::as_array).map_or(0, Vec::len);
            let icon = v.get("icon").and_then(Value::as_str).filter(|x| !x.is_empty() && x.len() <= 1_500_000);
            r.has_icon = icon.is_some();
            r.icon = icon.and_then(|b64| {
                use base64::Engine as _;
                base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()
            });
            r.request_steam_ticket = s(&v, "requestSteamTicket");
        }
        Err(e) => r.errors.push(format!("info.json: {e}")),
    }
    match json(dynamic) {
        Ok(v) => {
            r.dyn_clients = i(&v, "clients");
            r.dyn_max = i(&v, "sv_maxclients");
        }
        Err(e) => r.errors.push(format!("dynamic.json: {e}")),
    }
    match players.and_then(|b| parse_players(&b)) {
        Ok(p) => r.players = Some(p),
        Err(e) => r.players_error = Some(e),
    }
    r
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub const SAMPLE: &str = r#"{"EndPoint":"abc123","Data":{"clients":12,"sv_maxclients":64,
        "hostname":"^1Test ^7RP\u202e","gametype":"RP","mapname":"LS","server":"FXServer-master SERVER v1.0.0.7290 win32",
        "resources":["es_extended","oxmysql","pma-voice","monitor","my-anticheat"],
        "vars":{"sv_projectName":"Test City","locale":"de-DE","premium":"au","txAdmin-version":"8.0.1","sv_maxClients":64},
        "players":[{"name":"^2Bob","id":3,"ping":40,"identifiers":["license:secret"],"endpoint":"1.2.3.4"}],
        "connectEndPoints":["51.75.1.2:30120","https://abc-xyz.users.cfx.re/"],
        "ownerName":"someowner","ownerID":42,"ownerProfile":"https://forum.cfx.re/u/someowner","ownerAvatar":"https://x/a.png",
        "lastSeen":"2026-12-18T10:00:00Z","support_status":"supported","private":false,"fallback":false,
        "upvotePower":5,"burstPower":0,"iconVersion":-123,"selfReportedClients":12}}"#;

    #[test]
    fn parses_detail() {
        let d = parse_detail("abc123", SAMPLE.as_bytes()).unwrap();
        assert_eq!((d.hostname.as_str(), d.title()), ("Test RP", "Test City"));
        assert_eq!(d.owner_id, Some(42));
        assert_eq!(d.players[0].name, "Bob");
        assert_eq!(d.var("sv_maxClients"), "64");
        assert_eq!(d.connect_end_points.len(), 2);
        assert_eq!(forum_username(&d).as_deref(), Some("someowner"));
        assert_eq!(element_club(&d.vars), Some("Aurum"));
        assert!(!d.raw_json.contains('\u{202e}'));
        let stack = detect_stack(&d.resources);
        assert!(stack.contains(&(StackCategory::Framework, vec!["ESX"])));
        assert!(stack.contains(&(StackCategory::Anticheat, vec![UNKNOWN_ANTICHEAT])));
    }

    #[test]
    fn current_api_shape() {
        // Shape of /single/ as served in December 2026.
        let json = br#"{"EndPoint":"oax6pvv","Data":{"hostname":"Liberty 99","clients":2,"sv_maxclients":64,
            "vars":{"icon_url":"https://cfx-server-metadata.cfx-services.net/images/a325fd7f",
                    "banner_detail":"https://cfx-server-metadata.cfx-services.net/images/c2c0831b"},
            "players":[{"endpoint":"127.0.0.1:1234","id":0,"identifiers":[],"name":"Player","ping":0},
                       {"endpoint":"127.0.0.1:1234","id":0,"identifiers":[],"name":"Player","ping":0}],
            "ownerName":"liberty99","suspendedTill":"0001-01-01T00:00:00Z"}}"#;
        let d = parse_detail("oax6pvv", json).unwrap();
        assert_eq!(d.logo_url.as_deref(), Some("https://cfx-server-metadata.cfx-services.net/images/a325fd7f"));
        assert_eq!(d.banner_url.as_deref(), Some("https://cfx-server-metadata.cfx-services.net/images/c2c0831b"));
        assert!(d.players_hidden && d.players.is_empty());
        assert!(d.suspended_till.is_empty());
    }

    #[test]
    fn versions() {
        let v = parse_version("FXServer-master SERVER v1.0.0.7290 win32");
        assert_eq!(v, ServerVersion { branch: "master".into(), build: Some(7290), platform: "win32".into() });
        let av = ArtifactVersions { critical: 7290, recommended: 17000, latest: 18000 };
        assert_eq!(rate_version(7000, &av), VersionRating::Critical);
        assert_eq!(rate_version(8000, &av), VersionRating::Outdated);
        assert_eq!(rate_version(17500, &av), VersionRating::Recommended);
        assert_eq!(rate_version(18000, &av), VersionRating::Latest);
    }

    #[test]
    fn endpoints() {
        assert!(matches!(classify_endpoint("51.75.1.2:30120"), EndpointKind::Direct { public: true, .. }));
        assert!(matches!(classify_endpoint("192.168.0.2:30120"), EndpointKind::Direct { public: false, .. }));
        assert_eq!(classify_endpoint("https://a-b.users.cfx.re/"), EndpointKind::CfxProxy);
        assert_eq!(classify_endpoint("play.example.com:30120"), EndpointKind::Other);
        assert_eq!(classify_endpoint("private-placeholder.cfx.re"), EndpointKind::Hidden);
    }

    #[test]
    fn probe_players_and_icon() {
        let info = br#"{"server":"FXServer-master v1.0.0.1","vars":{},"resources":[],"icon":"iVBORw0KGgo="}"#.to_vec();
        let players = br#"[{"id":1,"name":"^1Al","ping":30,"identifiers":["license:secret"],"endpoint":"1.2.3.4"}]"#.to_vec();
        let r = parse_probe("1.2.3.4:30120", Ok(info), Err("HTTP 403".into()), Ok(players));
        assert!(r.info_ok && r.has_icon);
        assert_eq!(r.icon.as_deref(), Some(&b"\x89PNG\r\n\x1a\n"[..]));
        let p = r.players.unwrap();
        assert_eq!((p[0].id, p[0].name.as_str(), p[0].ping), (1, "Al", 30));
        assert!(format!("{p:?}").find("secret").is_none());
        let r = parse_probe("x", Err("e".into()), Err("e".into()), Err("HTTP 401".into()));
        assert_eq!(r.players_error.as_deref(), Some("HTTP 401"));
        assert!(parse_players(b"{}").is_err());
    }

    #[test]
    fn invalid_input() {
        assert!(parse_detail("x", b"<html>").is_err());
        assert!(parse_detail("x", b"{}").is_err());
        assert!(parse_forum(b"{}").is_err());
        assert!(parse_versions(b"{}").is_err());
    }
}
