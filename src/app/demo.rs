//! Synthetic data for offline UI testing (`--features demo`). Never part of releases.

use eframe::egui::ColorImage;

use super::jobs::{Jobs, Msg};
use crate::cfx::analysis::{ArtifactVersions, DetailInfo, ForumProfile, PlayerInfo};
use crate::cfx::proto::{Server, ServerData};
use crate::cfx::server::ServerEntry;

impl Jobs {
    pub fn detail(&self, id: String) {
        let d = detail(&id).map(Box::new).ok_or_else(|| "unknown demo server".to_string());
        self.send(Msg::Detail(id, d));
    }

    pub fn versions(&self, platform: String) {
        self.send(Msg::Versions(platform, Ok(ArtifactVersions { critical: 7290, recommended: 17000, latest: 18000 })));
    }

    pub fn forum(&self, user: String) {
        let profile = forum(&user);
        self.send(Msg::Forum(user, Ok(profile)));
    }
}

fn detail(id: &str) -> Option<DetailInfo> {
    let e = servers().into_iter().find(|e| e.id == id)?;
    let mut d = DetailInfo::from_entry(&e);
    d.owner_name = "demo_owner".into();
    d.owner_id = Some(1_234_567);
    d.owner_profile = "https://forum.cfx.re/u/demo_owner".into();
    d.last_seen = "2026-12-18T19:30:00.000Z".into();
    d.support_status = "supported".into();
    d.private = Some(false);
    d.fallback = Some(false);
    d.banner_url = e.vars.get("banner_detail").cloned();
    d.logo_url = e.logo_url.clone();
    // Every second server hides its player list, like many real ones.
    d.players_hidden = !id.ends_with(['0', '2', '4', '6', '8']);
    if !d.players_hidden {
        d.players = (1..=8).map(|i| PlayerInfo { id: i, name: format!("Player{i}"), ping: 20 + i * 23 }).collect();
    }
    d.raw_json = "{ \"demo\": true }".into();
    Some(d)
}

fn forum(user: &str) -> ForumProfile {
    ForumProfile {
        username: user.into(),
        name: "Demo Owner".into(),
        created_at: "2019-04-02T12:00:00.000Z".into(),
        last_seen_at: "2026-12-18T18:00:00.000Z".into(),
        last_posted_at: "2026-11-30T09:15:00.000Z".into(),
        trust_level: Some(2),
        badge_count: Some(14),
        profile_views: Some(892),
    }
}

/// Procedural logo or banner (keys starting with `banner:`).
pub fn image(key: &str, max_px: u32) -> ColorImage {
    match key.strip_prefix("banner:") {
        Some(id) => banner(id, max_px),
        None => logo(key),
    }
}

fn banner(id: &str, max_px: u32) -> ColorImage {
    let (w, h) = (max_px as usize, max_px as usize / 6);
    let seed = id.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / w as f32;
            let wave = ((x as f32 / 40.0 + (seed % 7) as f32).sin() * 12.0) as i32;
            let band = (y as i32 - h as i32 / 2 - wave).unsigned_abs() < 6;
            let (r, g, b) = if band { (242, 101, 34) } else { ((30.0 + 40.0 * t) as u8, 34, (60.0 + 80.0 * (1.0 - t)) as u8) };
            px.extend([r, g, b, 255]);
        }
    }
    ColorImage::from_rgba_unmultiplied([w, h], &px)
}

/// Procedural logo: gradient tile with a ring, hue derived from the id.
fn logo(id: &str) -> ColorImage {
    let hue = id.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))) % 360;
    let rgb = |h: f32, l: f32| {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * 0.75;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let (r, g, b) = match (h / 60.0) as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        [((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8, 255]
    };
    let mut px = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
            let d = (dx * dx + dy * dy).sqrt();
            let l = if (14.0..19.0).contains(&d) { 0.85 } else { 0.30 + y as f32 / 160.0 };
            px.extend(rgb(hue as f32, l));
        }
    }
    ColorImage::from_rgba_unmultiplied([64, 64], &px)
}

pub fn servers() -> Vec<ServerEntry> {
    let names = [
        "^1Berlin ^7City RP",
        "LA Life | QBCore",
        "Wild West RP",
        "Drift Paradise",
        "Moscow Streets",
        "Paris Nights",
        "Rio Favela RP",
        "Warsaw Drift",
    ];
    let locales = ["de-DE", "en-US", "en-GB", "fr-FR", "ru-RU", "es-ES", "pt-BR", "pl-PL", "de-AT", "nl-NL", "tr-TR", "root-AQ"];
    (0..600)
        .filter_map(|i| {
            let name = names[i % names.len()];
            let vars = [
                ("locale", locales[i % locales.len()].to_string()),
                ("tags", if i % 2 == 0 { "roleplay,esx,economy".into() } else { "drift,racing,qbcore".into() }),
                ("sv_projectName", format!("{name} #{i}")),
                ("sv_projectDesc", "Demo server for UI tests".into()),
                ("onesync_enabled", (i % 3 == 0).to_string()),
                ("sv_enforceGameBuild", ["3095", "2944", "3258"][i % 3].into()),
                ("txAdmin-version", "8.0.1".into()),
                ("premium", "au".into()),
                ("gamename", if i % 7 == 0 { "rdr3".into() } else { "gta5".into() }),
                (
                    "icon_url",
                    if i % 9 == 0 {
                        String::new()
                    } else {
                        format!("https://cfx-server-metadata.cfx-services.net/images/demo-{i}")
                    },
                ),
                ("banner_detail", format!("https://cfx-server-metadata.cfx-services.net/images/banner-{i}")),
            ];
            ServerEntry::from_proto(Server {
                end_point: format!("demo{i:03}"),
                data: Some(ServerData {
                    hostname: name.into(),
                    clients: i32::try_from((i * 37) % 301).unwrap_or(0),
                    sv_maxclients: 300,
                    upvote_power: i32::try_from(i % 40).unwrap_or(0),
                    server: "FXServer-master SERVER v1.0.0.7290 win32".into(),
                    resources: ["es_extended", "oxmysql", "pma-voice", "monitor", "ox_inventory"].map(String::from).to_vec(),
                    vars: vars.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
                    connect_end_points: vec![if i % 3 == 0 {
                        format!("203.0.113.{}:30120", i % 250)
                    } else {
                        format!("https://demo-{i:03}.users.cfx.re/")
                    }],
                    ..Default::default()
                }),
            })
        })
        .collect()
}
