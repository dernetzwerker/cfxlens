//! Background work. Each job runs on its own thread and reports back via `Msg`.

use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::cfx::analysis::{self, ArtifactVersions, DetailInfo, ForumProfile, ProbeResult};
use crate::cfx::http::{self, Http};
use crate::cfx::proto;
use crate::cfx::server::ServerEntry;

pub enum Load<T> {
    Loading,
    Done(T),
    Failed(String),
}

impl<T> Load<T> {
    pub fn done(&self) -> Option<&T> {
        match self {
            Load::Done(t) => Some(t),
            _ => None,
        }
    }
}

impl<T> From<Result<T, String>> for Load<T> {
    fn from(r: Result<T, String>) -> Self {
        r.map_or_else(Load::Failed, Load::Done)
    }
}

pub enum Msg {
    ListProgress(u64),
    ListDone(Result<(Vec<ServerEntry>, usize), String>),
    Detail(String, Result<Box<DetailInfo>, String>),
    Icon(String, Result<egui::ColorImage, String>),
    Versions(String, Result<ArtifactVersions, String>),
    Forum(String, Result<ForumProfile, String>),
    /// (server id, endpoint, result)
    Probe(String, String, Box<ProbeResult>),
    Rdns(String, Result<String, String>),
    IpCheck(Result<http::IpCheck, String>),
    TorDetected(Option<u16>),
}

#[derive(Clone)]
pub struct Jobs {
    pub http: Http,
    pub tx: Sender<Msg>,
    pub ctx: egui::Context,
}

impl Jobs {
    pub fn send(&self, msg: Msg) {
        let _ = self.tx.send(msg);
        self.ctx.request_repaint();
    }

    fn run(&self, job: impl FnOnce(&Http) -> Msg + Send + 'static) {
        let this = self.clone();
        std::thread::spawn(move || {
            let msg = job(&this.http);
            this.send(msg);
        });
    }

    fn get(http: &Http, url: Option<String>, limit: u64) -> Result<Vec<u8>, String> {
        http.get(&url.ok_or("invalid input")?, limit, &mut |_| {})
    }

    pub fn server_list(&self) {
        let this = self.clone();
        std::thread::spawn(move || {
            let mut last = Instant::now();
            let res = this
                .http
                .get(&http::url_stream(), http::LIMIT_LIST, &mut |n| {
                    if last.elapsed() > Duration::from_millis(100) {
                        last = Instant::now();
                        this.send(Msg::ListProgress(n));
                    }
                })
                .map(|bytes| {
                    let (raw, skipped) = proto::decode_stream(&bytes);
                    (raw.into_iter().filter_map(ServerEntry::from_proto).collect(), skipped)
                });
            this.send(Msg::ListDone(res));
        });
    }

    pub fn probe(&self, id: String, endpoint: String) {
        self.run(move |h| {
            let r = match h.probe_session() {
                Ok(session) => {
                    let get = |path| session.get(&endpoint, path);
                    analysis::parse_probe(&endpoint, get("info.json"), get("dynamic.json"), get("players.json"))
                }
                Err(e) => analysis::parse_probe(&endpoint, Err(e.clone()), Err(e.clone()), Err(e)),
            };
            Msg::Probe(id, endpoint, Box::new(r))
        });
    }

    pub fn check_ip(&self) {
        self.run(|h| Msg::IpCheck(h.check_ip()));
    }

    pub fn detect_tor(&self) {
        self.run(|_| Msg::TorDetected(http::detect_tor()));
    }

    pub fn rdns(&self, endpoint: String) {
        self.run(move |_| {
            let r = http::reverse_dns(&endpoint);
            Msg::Rdns(endpoint, r)
        });
    }
}

/// Real network fetches; `demo.rs` provides offline replacements.
#[cfg(not(feature = "demo"))]
impl Jobs {
    pub fn detail(&self, id: String) {
        self.run(move |h| {
            let r =
                Self::get(h, http::url_single(&id), http::LIMIT_JSON).and_then(|b| analysis::parse_detail(&id, &b)).map(Box::new);
            Msg::Detail(id, r)
        });
    }

    pub fn versions(&self, platform: String) {
        self.run(move |h| {
            let r = Self::get(h, http::url_versions(&platform), http::LIMIT_JSON).and_then(|b| analysis::parse_versions(&b));
            Msg::Versions(platform, r)
        });
    }

    pub fn forum(&self, user: String) {
        self.run(move |h| {
            let r = Self::get(h, http::url_forum_user(&user), http::LIMIT_JSON).and_then(|b| analysis::parse_forum(&b));
            Msg::Forum(user, r)
        });
    }
}
