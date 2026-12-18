//! Plain-text report for "Copy all".

use std::fmt::Write as _;

use super::analysis::{
    ArtifactVersions, DetailInfo, EndpointKind, ForumProfile, ProbeResult, StackCategory, UNKNOWN_ANTICHEAT, classify_endpoint,
    detect_stack, element_club, parse_version, rate_version,
};
use super::http::join_url;
use crate::i18n::{Lang, Strings, fmt};
use crate::ui::flags::{country_from_locale, emoji};

pub struct ReportInput<'a> {
    pub detail: &'a DetailInfo,
    pub versions: Option<&'a ArtifactVersions>,
    pub forum: Option<&'a ForumProfile>,
    pub probe: Option<&'a ProbeResult>,
    pub rdns: &'a [(String, String)],
}

pub fn endpoint_label(s: &Strings, ep: &str) -> String {
    match classify_endpoint(ep) {
        EndpointKind::Direct { addr, public: true } => {
            fmt(s.ep_direct, &[&if addr.is_ipv4() { "IPv4" } else { "IPv6" }, &addr.port()])
        }
        EndpointKind::Direct { public: false, .. } => s.ep_private.into(),
        EndpointKind::CfxProxy => s.ep_proxy.into(),
        EndpointKind::Hidden => s.ep_hidden.into(),
        EndpointKind::Other => s.ep_other.into(),
    }
}

pub fn category_label(s: &Strings, c: StackCategory) -> &'static str {
    match c {
        StackCategory::Framework => s.cat_framework,
        StackCategory::Inventory => s.cat_inventory,
        StackCategory::Voice => s.cat_voice,
        StackCategory::Database => s.cat_database,
        StackCategory::Admin => s.cat_admin,
        StackCategory::Phone => s.cat_phone,
        StackCategory::Anticheat => s.cat_anticheat,
    }
}

/// Stack hits with localized labels.
pub fn stack_lines(s: &Strings, resources: &[String]) -> Vec<(&'static str, String)> {
    detect_stack(resources)
        .into_iter()
        .map(|(cat, names)| {
            let names: Vec<&str> =
                names.into_iter().map(|n| if n == UNKNOWN_ANTICHEAT { s.anticheat_unknown } else { n }).collect();
            (category_label(s, cat), names.join(", "))
        })
        .collect()
}

pub fn yes_no(s: &Strings, v: Option<bool>) -> &'static str {
    match v {
        Some(true) => s.yes,
        Some(false) => s.no,
        None => "",
    }
}

struct Out(String);

impl Out {
    fn section(&mut self, title: &str) {
        let _ = writeln!(self.0, "\n[{title}]");
    }
    fn line(&mut self, k: &str, v: impl std::fmt::Display) {
        let v = v.to_string();
        if !v.is_empty() {
            let key = if k.is_empty() { String::new() } else { format!("{k}:") };
            let _ = writeln!(self.0, "{key:<26} {v}");
        }
    }
}

pub fn build(lang: Lang, r: &ReportInput<'_>) -> String {
    let s = lang.strings();
    let d = r.detail;
    let mut o = Out(format!("=== {} ===\n", fmt(s.report_title, &[&d.title()])));

    o.section(s.sec_connection);
    o.line(s.join_code, &d.id);
    o.line(s.join_link, join_url(&d.id));
    o.line(s.f8_command, format!("connect cfx.re/join/{}", d.id));
    for ep in &d.connect_end_points {
        o.line(s.ip_port, format!("{ep}  [{}]", endpoint_label(s, ep)));
    }
    for (ep, host) in r.rdns {
        o.line(s.reverse_dns, format!("{ep} -> {host}"));
    }

    o.section(s.sec_owner);
    if d.owner_name.is_empty() && d.owner_id.is_none() {
        o.0.push_str(s.no_owner);
        o.0.push('\n');
    }
    o.line(s.name, &d.owner_name);
    o.line(s.owner_id, d.owner_id.map(|x| x.to_string()).unwrap_or_default());
    o.line(s.forum_profile, &d.owner_profile);
    o.line(s.avatar_url, &d.owner_avatar);
    o.line("Logo", d.logo_url.as_deref().unwrap_or(""));
    o.line("Banner", d.banner_url.as_deref().unwrap_or(""));
    if let Some(f) = r.forum {
        o.line(s.forum_name, &f.username);
        o.line(s.display_name, &f.name);
        o.line(s.registered, &f.created_at);
        o.line(s.last_online, &f.last_seen_at);
        o.line(s.last_post, &f.last_posted_at);
        o.line(s.trust_level, f.trust_level.and_then(|t| s.trust_levels.get(usize::try_from(t).ok()?)).copied().unwrap_or(""));
        o.line(s.badges, f.badge_count.map(|x| x.to_string()).unwrap_or_default());
    }

    o.section(s.sec_status);
    o.line(s.hostname, &d.hostname);
    o.line(s.project_name, &d.project_name);
    o.line(s.description, &d.project_desc);
    let cc = country_from_locale(d.var("locale"));
    if !cc.is_empty() {
        o.line(s.country, format!("{} {} ({cc})", emoji(&cc), lang.country_name(&cc)));
    }
    o.line(s.locale, d.var("locale"));
    o.line(s.players, format!("{}/{}", d.clients, d.max_clients));
    o.line(s.self_reported, d.self_reported_clients.map(|x| x.to_string()).unwrap_or_default());
    o.line(s.gametype, &d.gametype);
    o.line(s.map, &d.mapname);
    o.line(s.last_seen, &d.last_seen);
    o.line(s.support_status, &d.support_status);
    o.line(s.suspended_till, &d.suspended_till);
    o.line(s.private, yes_no(s, d.private));
    o.line(s.fallback, yes_no(s, d.fallback));
    o.line(s.upvote, d.upvote);
    o.line(s.burst, d.burst);
    o.line("Element Club", element_club(&d.vars).unwrap_or(""));
    o.line(s.enhanced_host, yes_no(s, d.enhanced_host_support));

    o.section(s.sec_software);
    let pv = parse_version(&d.server_version);
    o.line(s.server_string, &d.server_version);
    o.line(s.branch, &pv.branch);
    o.line(s.platform, &pv.platform);
    if let Some(build) = pv.build {
        o.line(s.build, build);
        if let Some(av) = r.versions {
            o.line(s.rating, rating_text(s, rate_version(build, av)));
            o.line("", fmt(s.reference, &[&av.critical, &av.recommended, &av.latest]));
        }
    }
    o.line(s.txadmin, d.var("txAdmin-version"));
    for (cat, names) in stack_lines(s, &d.resources) {
        o.line(cat, names);
    }

    if let Some(p) = r.probe {
        o.section(s.sec_direct);
        o.line(s.endpoint, &p.endpoint);
        if p.info_ok {
            o.line(s.version, &p.server_version);
            o.line(s.variables, p.info_vars);
            o.line(s.resources, p.info_resources);
            o.line(s.steam_ticket, &p.request_steam_ticket);
        }
        if let (Some(c), Some(m)) = (p.dyn_clients, p.dyn_max) {
            o.line(s.live_players, format!("{c}/{m}"));
        }
        for e in &p.errors {
            o.line(s.notice, e);
        }
    }

    o.section(&format!("{} ({})", s.variables, d.vars.len()));
    for (k, v) in &d.vars {
        o.line(k, v);
    }

    o.section(&format!("{} ({})", s.resources, d.resources.len()));
    let mut res = d.resources.clone();
    res.sort_by_key(|a| a.to_lowercase());
    o.0.push_str(&res.join(", "));
    o.0.push('\n');

    let players = effective_players(d, r.probe);
    o.section(&format!("{} ({})", s.players, players.len()));
    if players.is_empty() && d.clients > 0 {
        o.0.push_str(s.players_hidden);
        o.0.push('\n');
    }
    for p in players {
        let _ = writeln!(o.0, "#{:<5} {:<32} {} ms", p.id, p.name, p.ping);
    }
    o.0
}

/// Player list from Cfx, or from the server's own `players.json` (opt-in) when Cfx has none.
pub fn effective_players<'a>(d: &'a DetailInfo, probe: Option<&'a ProbeResult>) -> &'a [super::analysis::PlayerInfo] {
    match probe.and_then(|p| p.players.as_deref()) {
        Some(p) if d.players.is_empty() => p,
        _ => &d.players,
    }
}

pub fn rating_text(s: &Strings, r: super::analysis::VersionRating) -> &'static str {
    use super::analysis::VersionRating::{Critical, Latest, Outdated, Recommended};
    match r {
        Critical => s.rate_critical,
        Outdated => s.rate_outdated,
        Recommended => s.rate_recommended,
        Latest => s.rate_latest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cfx::analysis::parse_detail;
    use crate::cfx::analysis::tests::SAMPLE;

    #[test]
    fn report_is_localized_and_private() {
        let d = parse_detail("abc123", SAMPLE.as_bytes()).unwrap();
        let input = ReportInput { detail: &d, versions: None, forum: None, probe: None, rdns: &[] };
        let de = build(Lang::De, &input);
        assert!(de.contains("51.75.1.2:30120") && de.contains("someowner"));
        assert!(de.contains("🇩🇪 Deutschland (DE)"));
        assert!(build(Lang::Ru, &input).contains("Германия"));
        for lang in Lang::ALL {
            let r = build(lang, &input);
            assert!(!r.contains("license:secret"), "identifiers must never be exported");
            assert!(!r.contains('\u{202e}'));
        }
    }
}
