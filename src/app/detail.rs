//! Detail panel for the selected server.

use eframe::egui::{self, Color32, RichText, vec2};

use super::icons::{BANNER_PX, LOGO_PX, banner_key};
use super::jobs::Load;
use super::{App, Tab};
use crate::cfx::analysis::{self, DetailInfo, EndpointKind, ProbeResult, VersionRating};
use crate::cfx::http::join_url;
use crate::cfx::report::{effective_players, endpoint_label, rating_text, stack_lines, yes_no};
use crate::i18n::{Strings, fmt};
use crate::ui::flags::country_from_locale;
use crate::ui::short_date;
use crate::ui::theme::{ACCENT, BAD, GOOD, INFO, MUTED, WARN};
use crate::ui::widgets::{CopyRequest, Fields, card, chip, player_bar, primary_button, server_logo};

/// Actions collected while drawing and applied afterwards.
#[derive(Default)]
struct Actions {
    copy: CopyRequest,
    open: Option<String>,
    reload: bool,
    rerun_direct: bool,
    enable_direct: bool,
}

fn rating_color(r: VersionRating) -> Color32 {
    match r {
        VersionRating::Critical => BAD,
        VersionRating::Outdated => WARN,
        VersionRating::Recommended | VersionRating::Latest => GOOD,
    }
}

impl App {
    fn empty_detail(&self, ui: &mut egui::Ui) {
        let s = self.s();
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            if let Some(logo) = &self.header_logo {
                ui.add(egui::Image::new(logo).fit_to_exact_size(vec2(72.0, 72.0)));
            }
            ui.label(RichText::new(s.empty_title).size(20.0).strong());
            ui.add_space(4.0);
            ui.label(RichText::new(s.empty_hint).color(MUTED));
        });
        ui.add_space(20.0);
        card(ui, Some(s.what_you_get), |ui| {
            for (icon, text) in
                [("🌐", s.feature_connection), ("👤", s.feature_owner), ("🧩", s.feature_software), ("📋", s.feature_copy)]
            {
                ui.label(format!("{icon}  {text}"));
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(s.privacy_note).size(12.0).color(MUTED));
    }

    pub(super) fn detail_panel(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        let Some(id) = self.selected.clone() else {
            self.empty_detail(ui);
            return;
        };

        let fallback: DetailInfo;
        let (d, warning) = match self.details.get(&id) {
            None | Some(Load::Loading) => {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(fmt(s.loading_detail, &[&id])).color(MUTED));
                });
                return;
            }
            Some(Load::Failed(e)) => match self.index.get(&id).map(|&i| &self.servers[i]) {
                Some(entry) => {
                    fallback = DetailInfo::from_entry(entry);
                    (&fallback, Some(e.clone()))
                }
                None => {
                    ui.add_space(20.0);
                    card(ui, Some(s.detail_failed), |ui| ui.label(RichText::new(e).color(BAD)));
                    if ui.button(format!("⟳  {}", s.retry)).clicked() {
                        self.load_detail(&id);
                    }
                    return;
                }
            },
            Some(Load::Done(d)) => (d, None),
        };

        let mut act = Actions::default();
        let mut tab = self.tab;

        ui.add_space(6.0);
        let (logo, banner) = if self.show_logos {
            let logo = self.icons.get(&d.id, d.logo_url.as_deref(), LOGO_PX).cloned();
            let banner = d.banner_url.as_deref().and_then(|u| self.icons.get(&banner_key(&d.id), Some(u), BANNER_PX).cloned());
            (logo, banner)
        } else {
            (None, None)
        };
        if let Some(b) = &banner {
            let w = ui.available_width();
            let [bw, bh] = b.resolution();
            let h = (w * bh as f32 / bw.max(1) as f32).min(160.0);
            ui.add(egui::Image::new(b).fit_to_exact_size(vec2(w, h)).maintain_aspect_ratio(true).corner_radius(10.0));
            ui.add_space(4.0);
        }
        card(ui, None, |ui| self.header(ui, d, logo.as_ref()));

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, &format!("📋  {}", s.copy_all)).on_hover_text(s.copy_all_hint).clicked() {
                act.copy = Some((self.report(d), s.what_report.into()));
            }
            if ui.button("{ }  JSON").on_hover_text(s.json_hint).clicked() {
                act.copy = Some((d.raw_json.clone(), s.what_json.into()));
            }
            if ui.button(format!("🔗  {}", s.join_link)).on_hover_text(s.join_link_hint).clicked() {
                act.copy = Some((join_url(&d.id), s.join_link.into()));
            }
            if ui.button("🌐").on_hover_text(s.open_browser).clicked() {
                act.open = Some(join_url(&d.id));
            }
            if ui.button("⟳").on_hover_text(s.reload).clicked() {
                act.reload = true;
            }
        });

        if let Some(w) = &warning {
            ui.add_space(4.0);
            egui::Frame::new().fill(WARN.linear_multiply(0.12)).corner_radius(6.0).inner_margin(8.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("⚠  {}", s.fallback_warning)).color(WARN));
                ui.label(RichText::new(w).size(11.5).color(MUTED));
                if ui.small_button(s.retry).clicked() {
                    act.reload = true;
                }
            });
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (t, label) in [
                (Tab::Overview, s.tab_overview.to_string()),
                (Tab::Vars, format!("{} ({})", s.tab_vars, d.vars.len())),
                (Tab::Resources, format!("{} ({})", s.tab_resources, d.resources.len())),
                (Tab::Players, format!("{} ({})", s.tab_players, effective_players(d, self.probe_of(d)).len())),
            ] {
                ui.selectable_value(&mut tab, t, label);
            }
        });
        ui.separator();

        // Taken out so the closure can borrow `self` immutably.
        let mut var_filter = std::mem::take(&mut self.var_filter);
        let mut res_filter = std::mem::take(&mut self.res_filter);
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let mut copied = None;
            let mut f = Fields::new(s.copy, &mut copied);
            match tab {
                Tab::Overview => self.overview(ui, d, &mut f, &mut act),
                Tab::Vars => {
                    ui.add(
                        egui::TextEdit::singleline(&mut var_filter)
                            .hint_text(format!("🔍  {}", s.filter_vars))
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(4.0);
                    let q = var_filter.to_lowercase();
                    f.grid(ui, "vars", |f, ui| {
                        for (k, v) in d
                            .vars
                            .iter()
                            .filter(|(k, v)| q.is_empty() || k.to_lowercase().contains(&q) || v.to_lowercase().contains(&q))
                        {
                            f.kv(ui, k, v);
                        }
                    });
                }
                Tab::Resources => {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut res_filter)
                                .hint_text(format!("🔍  {}", s.filter_resources))
                                .desired_width(240.0),
                        );
                        if ui.small_button(format!("📋  {}", s.copy_list)).clicked() {
                            *f.copied = Some((d.resources.join("\n"), s.what_res_list.into()));
                        }
                    });
                    ui.label(RichText::new(s.click_to_copy).size(11.5).color(MUTED));
                    ui.add_space(4.0);
                    let q = res_filter.to_lowercase();
                    let mut res: Vec<&String> =
                        d.resources.iter().filter(|r| q.is_empty() || r.to_lowercase().contains(&q)).collect();
                    res.sort_by_key(|r| r.to_lowercase());
                    ui.horizontal_wrapped(|ui| {
                        for r in res {
                            if ui.add(egui::Button::new(RichText::new(r.as_str()).monospace().size(12.0)).small()).clicked() {
                                *f.copied = Some((r.clone(), s.what_resource.into()));
                            }
                        }
                    });
                }
                Tab::Players => self.players(ui, s, d, &mut f, &mut act),
            }
            ui.add_space(10.0);
            if copied.is_some() {
                act.copy = copied;
            }
        });

        self.var_filter = var_filter;
        self.res_filter = res_filter;
        self.tab = tab;
        self.apply(ui.ctx(), &id, act);
    }

    fn apply(&mut self, ctx: &egui::Context, id: &str, act: Actions) {
        if let Some((text, what)) = act.copy {
            self.copy(ctx, text, &what);
        }
        if let Some(url) = act.open {
            Self::open_url(ctx, &url);
        }
        if act.rerun_direct || act.reload {
            for ep in self.selected_endpoints() {
                self.probes.remove(&ep);
                self.rdns.remove(&ep);
            }
        }
        if act.enable_direct {
            self.allow_direct = true;
        }
        if act.rerun_direct || act.enable_direct {
            let eps = self.selected_endpoints();
            self.run_direct(id, &eps);
        }
        if act.reload {
            self.icons.forget(id);
            self.icons.forget(&banner_key(id));
            self.load_detail(id);
        }
    }

    fn header(&self, ui: &mut egui::Ui, d: &DetailInfo, logo: Option<&egui::TextureHandle>) {
        let s = self.s();
        ui.horizontal(|ui| {
            let resp = server_logo(ui, logo, d.title(), 64.0);
            if let Some(e) = self.icons.error(&d.id).filter(|_| logo.is_none()) {
                resp.on_hover_text(fmt(s.logo_error, &[&e]));
            }
            ui.vertical(|ui| {
                ui.add(egui::Label::new(RichText::new(d.title()).size(19.0).strong()).wrap());
                if !d.project_desc.is_empty() {
                    ui.add(egui::Label::new(RichText::new(&d.project_desc).color(MUTED)).wrap());
                }
            });
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let country = country_from_locale(d.var("locale"));
            if !country.is_empty() {
                if let Some(f) = &self.flags {
                    f.show(ui, &country, 14.0, "");
                }
                chip(ui, self.lang.country_name(&country), INFO);
            }
            let (game, color) = if d.is_redm() { ("RedM", WARN) } else { ("FiveM", ACCENT) };
            chip(ui, game, color);
            if d.var("onesync_enabled") == "true" {
                chip(ui, s.chip_onesync, GOOD);
            }
            if let Some(tier) = analysis::element_club(&d.vars) {
                chip(ui, format!("Element Club {tier}"), Color32::from_rgb(200, 170, 255));
            }
            if let Some(r) = self.rating(d) {
                let label = match r {
                    VersionRating::Critical => s.chip_ver_critical,
                    VersionRating::Outdated => s.chip_ver_old,
                    _ => s.chip_ver_ok,
                };
                chip(ui, label, rating_color(r)).on_hover_text(rating_text(s, r));
            }
            if let Some(ep) = d.connect_end_points.first() {
                let (label, color) = match analysis::classify_endpoint(ep) {
                    EndpointKind::Direct { public: true, .. } => (s.chip_ip_public, WARN),
                    EndpointKind::Direct { public: false, .. } => (s.chip_private_ip, BAD),
                    EndpointKind::CfxProxy => (s.chip_cfx_proxy, GOOD),
                    EndpointKind::Hidden => (s.chip_ip_hidden, GOOD),
                    EndpointKind::Other => (s.chip_own_proxy, MUTED),
                };
                chip(ui, label, color);
            }
        });
        ui.add_space(6.0);
        player_bar(ui, d.clients, d.max_clients, vec2(ui.available_width(), 20.0));
    }

    fn rating(&self, d: &DetailInfo) -> Option<VersionRating> {
        let v = analysis::parse_version(&d.server_version);
        let av = self.versions.get(&v.platform).and_then(Load::done)?;
        Some(analysis::rate_version(v.build?, av))
    }

    fn overview(&self, ui: &mut egui::Ui, d: &DetailInfo, f: &mut Fields<'_>, act: &mut Actions) {
        let s = self.s();

        card(ui, Some(&format!("🌐  {}", s.sec_connection)), |ui| {
            f.grid(ui, "conn", |f, ui| {
                f.kv(ui, s.join_code, &d.id);
                f.kv(ui, s.join_link, &join_url(&d.id));
                f.kv(ui, s.f8_command, &format!("connect cfx.re/join/{}", d.id));
                if d.connect_end_points.is_empty() {
                    f.note(ui, s.endpoint, s.not_published, MUTED);
                }
                for ep in &d.connect_end_points {
                    f.kv(ui, s.ip_port, ep);
                    f.note(ui, "", &endpoint_label(s, ep), MUTED);
                    match self.rdns.get(ep) {
                        Some(Load::Loading) => f.note(ui, s.reverse_dns, "…", MUTED),
                        Some(Load::Done(h)) => f.kv(ui, s.reverse_dns, h),
                        Some(Load::Failed(e)) => f.note(ui, s.reverse_dns, e, MUTED),
                        None => {}
                    }
                }
            });
        });
        ui.add_space(6.0);

        card(ui, Some(&format!("👤  {}", s.sec_owner)), |ui| {
            if d.owner_name.is_empty() && d.owner_id.is_none() {
                ui.label(RichText::new(s.no_owner).color(MUTED));
            }
            f.grid(ui, "owner", |f, ui| {
                f.kv(ui, s.name, &d.owner_name);
                f.kv(ui, s.owner_id, &d.owner_id.map(|x| x.to_string()).unwrap_or_default());
                f.kv(ui, s.forum_profile, &d.owner_profile);
                f.kv(ui, s.avatar_url, &d.owner_avatar);
                let Some(user) = analysis::forum_username(d) else { return };
                match self.forum.get(&user) {
                    Some(Load::Done(p)) => {
                        let trust =
                            p.trust_level.and_then(|t| s.trust_levels.get(usize::try_from(t).ok()?)).copied().unwrap_or("");
                        f.kv(ui, s.forum_name, &p.username);
                        f.kv(ui, s.display_name, &p.name);
                        f.kv(ui, s.registered, &short_date(&p.created_at));
                        f.kv(ui, s.last_online, &short_date(&p.last_seen_at));
                        f.kv(ui, s.last_post, &short_date(&p.last_posted_at));
                        f.kv(ui, s.trust_level, trust);
                        f.kv(ui, s.badges, &p.badge_count.map(|x| x.to_string()).unwrap_or_default());
                        f.kv(ui, s.profile_views, &p.profile_views.map(|x| x.to_string()).unwrap_or_default());
                    }
                    Some(Load::Loading) => f.note(ui, s.forum_profile, s.loading, MUTED),
                    Some(Load::Failed(e)) => f.note(ui, s.forum_profile, e, MUTED),
                    None => {}
                }
            });
            if crate::cfx::http::is_safe_to_open(&d.owner_profile) && ui.small_button(format!("🌐  {}", s.open_forum)).clicked()
            {
                act.open = Some(d.owner_profile.clone());
            }
        });
        ui.add_space(6.0);

        card(ui, Some(&format!("📊  {}", s.sec_status)), |ui| {
            f.grid(ui, "status", |f, ui| {
                let country = country_from_locale(d.var("locale"));
                if !country.is_empty() {
                    f.kv(ui, s.country, &format!("{} ({country})", self.lang.country_name(&country)));
                }
                f.kv(ui, s.locale, d.var("locale"));
                f.kv(ui, s.players, &format!("{}/{}", d.clients, d.max_clients));
                f.kv(ui, s.self_reported, &d.self_reported_clients.map(|x| x.to_string()).unwrap_or_default());
                f.kv(ui, s.hostname, &d.hostname);
                f.kv(ui, s.gametype, &d.gametype);
                f.kv(ui, s.map, &d.mapname);
                f.kv(ui, s.last_seen, &short_date(&d.last_seen));
                f.kv(ui, s.support_status, &d.support_status);
                f.kv(ui, s.suspended_till, &short_date(&d.suspended_till));
                f.kv(ui, s.private, yes_no(s, d.private));
                f.kv(ui, s.fallback, yes_no(s, d.fallback));
                f.kv(ui, s.upvote, &self.num(d.upvote));
                f.kv(ui, s.burst, &self.num(d.burst));
                f.kv(ui, s.enhanced_host, yes_no(s, d.enhanced_host_support));
            });
        });
        ui.add_space(6.0);

        card(ui, Some(&format!("🧩  {}", s.sec_software)), |ui| {
            let v = analysis::parse_version(&d.server_version);
            f.grid(ui, "software", |f, ui| {
                f.kv(ui, s.server_string, &d.server_version);
                f.kv(ui, s.branch, &v.branch);
                f.kv(ui, s.platform, &v.platform);
                if let Some(build) = v.build {
                    f.kv(ui, s.build, &build.to_string());
                    match self.versions.get(&v.platform) {
                        Some(Load::Done(av)) => {
                            let r = analysis::rate_version(build, av);
                            f.note(ui, s.rating, rating_text(s, r), rating_color(r));
                            f.note(ui, "", &fmt(s.reference, &[&av.critical, &av.recommended, &av.latest]), MUTED);
                        }
                        Some(Load::Loading) => f.note(ui, s.rating, s.loading, MUTED),
                        Some(Load::Failed(e)) => f.note(ui, s.rating, e, MUTED),
                        None => {}
                    }
                }
                f.kv(ui, s.txadmin, d.var("txAdmin-version"));
                for (cat, names) in stack_lines(s, &d.resources) {
                    f.kv(ui, cat, &names);
                }
            });
            ui.label(RichText::new(s.stack_note).size(11.0).color(MUTED));
        });
        ui.add_space(6.0);

        card(ui, Some(&format!("🛰  {}", s.sec_direct)), |ui| self.direct_section(ui, s, d, f, act));
    }

    fn direct_section(&self, ui: &mut egui::Ui, s: &Strings, d: &DetailInfo, f: &mut Fields<'_>, act: &mut Actions) {
        if !self.allow_direct {
            ui.label(RichText::new(s.direct_disabled).color(MUTED));
            return;
        }
        let mut any = false;
        for ep in &d.connect_end_points {
            let Some(state) = self.probes.get(ep) else { continue };
            any = true;
            match state {
                Load::Loading => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(fmt(s.querying, &[ep]));
                    });
                }
                Load::Done(p) => f.grid(ui, ("probe", ep), |f, ui| {
                    f.kv(ui, s.endpoint, &p.endpoint);
                    if p.info_ok {
                        f.kv(ui, s.version, &p.server_version);
                        f.kv(ui, s.variables, &p.info_vars.to_string());
                        f.kv(ui, s.resources, &p.info_resources.to_string());
                        f.kv(ui, s.has_icon, if p.has_icon { s.yes } else { s.no });
                        f.kv(ui, s.steam_ticket, &p.request_steam_ticket);
                    }
                    if let (Some(c), Some(m)) = (p.dyn_clients, p.dyn_max) {
                        f.kv(ui, s.live_players, &format!("{c}/{m}"));
                    }
                    match (&p.players, &p.players_error) {
                        (Some(list), _) => f.kv(ui, "players.json", &list.len().to_string()),
                        (None, Some(e)) => f.note(ui, "players.json", e, WARN),
                        _ => {}
                    }
                    for e in &p.errors {
                        f.note(ui, s.notice, e, WARN);
                    }
                }),
                Load::Failed(e) => f.grid(ui, ("probe-err", ep), |f, ui| f.note(ui, s.error, e, BAD)),
            }
        }
        if !any {
            ui.label(RichText::new(s.no_direct_endpoint).color(MUTED));
            if ui.small_button(s.retry).clicked() {
                act.rerun_direct = true;
            }
        }
    }

    /// Probe result of the first endpoint that was queried directly.
    fn probe_of(&self, d: &DetailInfo) -> Option<&ProbeResult> {
        d.connect_end_points.iter().find_map(|ep| self.probes.get(ep).and_then(Load::done))
    }

    fn players(&self, ui: &mut egui::Ui, s: &Strings, d: &DetailInfo, f: &mut Fields<'_>, act: &mut Actions) {
        let probe = self.probe_of(d);
        let players = effective_players(d, probe);
        if players.is_empty() {
            let hidden = d.players_hidden || d.clients > 0;
            ui.label(RichText::new(if hidden { s.players_hidden } else { s.no_players }).color(MUTED));
            if hidden && !self.allow_direct {
                ui.add_space(4.0);
                ui.label(RichText::new(s.players_direct_hint).color(WARN));
                if ui.button(format!("🔓  {}", s.direct_on)).clicked() {
                    act.enable_direct = true;
                }
            }
            if let Some(e) = probe.and_then(|p| p.players_error.as_deref()) {
                ui.label(RichText::new(fmt(s.players_unavailable, &[&e])).color(BAD));
            }
        } else {
            ui.horizontal(|ui| {
                if ui.small_button(format!("📋  {}", s.copy_players)).clicked() {
                    let text = players.iter().map(|p| format!("{}\t{}\t{}", p.id, p.name, p.ping)).collect::<Vec<_>>().join("\n");
                    *f.copied = Some((text, s.what_players.into()));
                }
                if d.players.is_empty() {
                    ui.label(RichText::new(s.players_from_server).size(11.5).color(INFO));
                }
            });
            egui::Grid::new("players").num_columns(3).striped(true).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
                for h in [s.id, s.name, s.ping] {
                    ui.label(RichText::new(h).color(MUTED));
                }
                ui.end_row();
                let mut list: Vec<_> = players.iter().collect();
                list.sort_by_key(|p| p.id);
                for p in list {
                    ui.label(RichText::new(p.id.to_string()).monospace());
                    ui.label(&p.name);
                    let color = match p.ping {
                        ..80 => GOOD,
                        80..160 => WARN,
                        _ => BAD,
                    };
                    ui.label(RichText::new(format!("{} ms", p.ping)).color(color));
                    ui.end_row();
                }
            });
        }
        ui.add_space(6.0);
        ui.label(RichText::new(s.identifiers_note).size(11.0).color(MUTED));
    }
}
