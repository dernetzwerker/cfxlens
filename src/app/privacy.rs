//! "IP protection" window: Tor / proxy routing for direct queries (and optionally everything).

use eframe::egui::{self, RichText};

use super::App;
use super::jobs::Load;
use crate::cfx::http::{IpCheck, Privacy, Route};
use crate::i18n::fmt;
use crate::ui::theme::{BAD, GOOD, INFO, MUTED, WARN};
use crate::ui::widgets::primary_button;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RouteKind {
    Off,
    Tor,
    Proxy,
}

/// Editable form state; applied to `Http` only on "Apply".
pub(super) struct PrivacyForm {
    pub open: bool,
    kind: RouteKind,
    tor_port: u16,
    proxy_url: String,
    all_traffic: bool,
    rotate: bool,
    error: Option<String>,
    pub ip_check: Option<Load<IpCheck>>,
    pub tor_detect: Option<Load<Option<u16>>>,
}

impl Default for PrivacyForm {
    fn default() -> Self {
        Self {
            open: false,
            kind: RouteKind::Off,
            tor_port: 9150,
            proxy_url: String::new(),
            all_traffic: false,
            rotate: true,
            error: None,
            ip_check: None,
            tor_detect: None,
        }
    }
}

impl PrivacyForm {
    fn to_privacy(&self) -> Privacy {
        let route = match self.kind {
            RouteKind::Off => Route::Direct,
            RouteKind::Tor => Route::Tor { port: self.tor_port },
            RouteKind::Proxy => Route::Proxy(self.proxy_url.trim().to_string()),
        };
        Privacy { route, all_traffic: self.all_traffic, rotate: self.rotate }
    }
}

impl App {
    /// Shield button in the toolbar showing the current state.
    pub(super) fn privacy_button(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        let privacy = self.jobs.http.privacy();
        let (label, color) = match privacy.route {
            Route::Direct => (s.privacy_off.to_string(), MUTED),
            Route::Tor { .. } => (format!("{} · Tor", s.privacy_on), GOOD),
            Route::Proxy(_) => (format!("{} · Proxy", s.privacy_on), GOOD),
        };
        let btn = egui::Button::new(RichText::new(format!("🛡 {label}")).color(color)).selected(privacy.is_protected());
        if ui.add(btn).on_hover_text(s.privacy_title).clicked() {
            self.privacy_form.open = !self.privacy_form.open;
        }
    }

    pub(super) fn privacy_window(&mut self, ctx: &egui::Context) {
        if !self.privacy_form.open {
            return;
        }
        let s = self.s();
        let mut open = true;
        let mut apply = false;
        let mut new_identity = false;
        let mut check = false;
        let mut detect = false;
        let form = &mut self.privacy_form;

        egui::Window::new(format!("🛡  {}", s.privacy_title))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_width(460.0)
            .pivot(egui::Align2::RIGHT_TOP)
            .default_pos([ctx.content_rect().right() - 12.0, 52.0])
            .show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.radio_value(&mut form.kind, RouteKind::Off, s.route_off);
                ui.radio_value(&mut form.kind, RouteKind::Tor, s.route_tor);
                if form.kind == RouteKind::Tor {
                    ui.indent("tor", |ui| {
                        ui.horizontal(|ui| {
                            ui.label(s.tor_port);
                            ui.add(egui::DragValue::new(&mut form.tor_port).range(1..=65535));
                            if ui.button(s.detect_tor).clicked() {
                                detect = true;
                            }
                        });
                        match &form.tor_detect {
                            Some(Load::Loading) => {
                                ui.spinner();
                            }
                            Some(Load::Done(Some(p))) => {
                                ui.label(RichText::new(fmt(s.tor_found, &[p])).color(GOOD));
                            }
                            Some(Load::Done(None)) => {
                                ui.label(RichText::new(s.tor_not_found).color(WARN));
                            }
                            _ => {}
                        }
                        ui.checkbox(&mut form.rotate, s.rotate_ip).on_hover_text(s.rotate_hint);
                    });
                }
                ui.radio_value(&mut form.kind, RouteKind::Proxy, s.route_proxy);
                if form.kind == RouteKind::Proxy {
                    ui.indent("proxy", |ui| {
                        ui.label(s.proxy_url);
                        ui.add(
                            egui::TextEdit::singleline(&mut form.proxy_url).hint_text(s.proxy_hint).desired_width(f32::INFINITY),
                        );
                    });
                }

                ui.separator();
                ui.add_enabled(form.kind != RouteKind::Off, egui::Checkbox::new(&mut form.all_traffic, s.scope_all));
                ui.label(RichText::new(s.scope_hint).size(12.0).color(MUTED));

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if primary_button(ui, s.apply).clicked() {
                        apply = true;
                    }
                    if ui.button(s.check_ip).clicked() {
                        check = true;
                    }
                    if form.kind == RouteKind::Tor && ui.button(s.new_identity).clicked() {
                        new_identity = true;
                    }
                });
                if let Some(e) = &form.error {
                    ui.label(RichText::new(fmt(s.invalid_proxy, &[e])).color(BAD));
                }
                match &form.ip_check {
                    Some(Load::Loading) => {
                        ui.spinner();
                    }
                    Some(Load::Done(r)) => {
                        let tor = if r.is_tor { s.yes } else { s.no };
                        let color = if r.is_tor || form.kind == RouteKind::Proxy { GOOD } else { INFO };
                        ui.label(RichText::new(fmt(s.ip_result, &[&r.ip, &tor])).color(color));
                    }
                    Some(Load::Failed(e)) => {
                        ui.label(RichText::new(fmt(s.ip_check_fail, &[e])).color(BAD));
                    }
                    None => {}
                }

                ui.add_space(6.0);
                ui.label(RichText::new(format!("🔒 {}", s.fail_closed)).size(12.0).color(MUTED));
                ui.label(RichText::new(format!("ℹ {}", s.rdns_off)).size(12.0).color(MUTED));
            });

        if apply || check {
            let privacy = self.privacy_form.to_privacy();
            match self.jobs.http.set_privacy(privacy) {
                Ok(()) => {
                    self.privacy_form.error = None;
                    // Cached direct results came through the old route.
                    self.probes.clear();
                    self.rdns.clear();
                    if apply {
                        self.toast_ok(s.applied);
                    }
                }
                Err(e) => {
                    self.privacy_form.error = Some(e);
                    check = false;
                }
            }
        }
        if new_identity {
            if let Err(e) = self.jobs.http.new_identity() {
                self.privacy_form.error = Some(e);
            }
            self.probes.clear();
        }
        if check {
            self.privacy_form.ip_check = Some(Load::Loading);
            self.jobs.check_ip();
        }
        if detect {
            self.privacy_form.tor_detect = Some(Load::Loading);
            self.jobs.detect_tor();
        }
        self.privacy_form.open = open;
    }
}
