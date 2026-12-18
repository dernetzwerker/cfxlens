//! Preprocessed server list entry.

use std::collections::BTreeMap;

use super::http::parse_join_code;
use super::proto;
use crate::sanitize::clean_line;
use crate::ui::flags::country_from_locale;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Game {
    FiveM,
    RedM,
}

#[derive(Clone, Debug)]
pub struct ServerEntry {
    pub id: String,
    /// `sv_projectName`, falling back to the hostname.
    pub name: String,
    pub hostname: String,
    pub project_desc: String,
    pub clients: i32,
    pub max_clients: i32,
    pub locale: String,
    pub lang: String,
    pub country: String,
    pub tags: Vec<String>,
    pub game: Game,
    pub gamebuild: String,
    pub onesync: bool,
    pub pure_level: u8,
    pub script_hook: bool,
    pub upvote: i32,
    pub burst: i32,
    pub gametype: String,
    pub mapname: String,
    pub server_version: String,
    pub resources: Vec<String>,
    pub connect_end_points: Vec<String>,
    /// Validated logo URL (Cfx-hosted only).
    pub logo_url: Option<String>,
    pub enhanced_host_support: bool,
    pub vars: BTreeMap<String, String>,
    pub(super) resources_lc: Vec<String>,
    pub(super) name_lc: String,
    pub(super) haystack: String,
}

impl ServerEntry {
    pub fn from_proto(s: proto::Server) -> Option<Self> {
        let d = s.data?;
        let id = parse_join_code(&s.end_point)?;
        let vars: BTreeMap<String, String> =
            d.vars.into_iter().take(1024).map(|(k, v)| (clean_line(&k), clean_line(&v))).collect();
        let var = |k: &str| vars.get(k).cloned().unwrap_or_default();

        let hostname = clean_line(&d.hostname);
        let project_name = var("sv_projectName");
        let name = if project_name.is_empty() { hostname.clone() } else { project_name };
        let project_desc = var("sv_projectDesc");
        let locale = var("locale");
        let tags: Vec<String> =
            var("tags").split(',').map(|t| t.trim().to_lowercase()).filter(|t| !t.is_empty()).take(64).collect();
        let resources: Vec<String> = d.resources.iter().take(10_000).map(|r| clean_line(r)).collect();
        let gametype = clean_line(&d.gametype);
        let mapname = clean_line(&d.mapname);
        let haystack = format!("{name} {hostname} {project_desc} {id} {} {gametype} {mapname}", tags.join(" ")).to_lowercase();

        Some(Self {
            lang: locale_lang(&locale),
            country: country_from_locale(&locale),
            game: if var("gamename").eq_ignore_ascii_case("rdr3") { Game::RedM } else { Game::FiveM },
            gamebuild: var("sv_enforceGameBuild"),
            onesync: var("onesync_enabled") == "true",
            pure_level: var("sv_pureLevel").parse().unwrap_or(0),
            script_hook: var("sv_scriptHookAllowed") == "true",
            clients: d.clients.max(0),
            max_clients: d.sv_maxclients.max(0),
            upvote: d.upvote_power,
            burst: d.burst_power,
            server_version: clean_line(&d.server),
            connect_end_points: d.connect_end_points.iter().take(16).map(|e| clean_line(e)).collect(),
            logo_url: super::http::logo_url(vars.get("icon_url").map(String::as_str), &s.end_point, d.icon_version.into()),
            enhanced_host_support: d.enhanced_host_support,
            resources_lc: resources.iter().map(|r| r.to_lowercase()).collect(),
            name_lc: name.to_lowercase(),
            id,
            name,
            hostname,
            project_desc,
            locale,
            tags,
            gametype,
            mapname,
            resources,
            vars,
            haystack,
        })
    }

    pub fn is_full(&self) -> bool {
        self.max_clients > 0 && self.clients >= self.max_clients
    }
}

/// `de-DE` → `de`; `root-AQ` (unset) → empty.
pub fn locale_lang(locale: &str) -> String {
    let l = locale.split(['-', '_']).next().unwrap_or("").to_lowercase();
    if l == "root" || l.len() > 3 { String::new() } else { l }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn entry(id: &str, host: &str, clients: i32, vars: &[(&str, &str)], res: &[&str]) -> ServerEntry {
        ServerEntry::from_proto(proto::Server {
            end_point: id.into(),
            data: Some(proto::ServerData {
                hostname: host.into(),
                clients,
                sv_maxclients: 64,
                vars: vars.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
                resources: res.iter().map(|r| r.to_string()).collect(),
                connect_end_points: vec!["51.75.1.2:30120".into()],
                ..Default::default()
            }),
        })
        .unwrap()
    }

    #[test]
    fn builds_entry() {
        let e = entry("ABC123", "^1Berlin ^7RP", 5, &[("locale", "de-AT"), ("tags", "RP, esx"), ("sv_pureLevel", "1")], &[]);
        assert_eq!((e.id.as_str(), e.name.as_str()), ("abc123", "Berlin RP"));
        assert_eq!((e.lang.as_str(), e.country.as_str()), ("de", "AT"));
        assert_eq!(e.tags, ["rp", "esx"]);
        assert_eq!(e.pure_level, 1);
        assert!(e.logo_url.is_none());
        let e = entry("abc123", "x", 0, &[("icon_url", "https://cfx-server-metadata.cfx-services.net/images/u")], &[]);
        assert_eq!(e.logo_url.as_deref(), Some("https://cfx-server-metadata.cfx-services.net/images/u"));
    }

    #[test]
    fn locale_parsing() {
        assert_eq!(locale_lang("de-DE"), "de");
        assert_eq!(locale_lang("root-AQ"), "");
        assert_eq!(locale_lang(""), "");
    }
}
