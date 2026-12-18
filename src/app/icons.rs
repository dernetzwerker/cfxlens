//! Image cache (server logos, banners) backed by a small worker pool.
//!
//! Only visible rows request logos. The queue is LIFO and bounded, so fast
//! scrolling loads what is on screen first and drops stale requests.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, TextureHandle};

use super::jobs::{Jobs, Msg};
use crate::cfx::http;
use crate::ui::decode_image;

const WORKERS: usize = 4;
const MAX_QUEUE: usize = 96;
const MAX_CACHED: usize = 3000;
const RETRY_AFTER: Duration = Duration::from_secs(30);
/// Logos are stored at this size (list rows and detail header).
pub const LOGO_PX: u32 = 64;
/// Banners are scaled to fit this box.
pub const BANNER_PX: u32 = 1024;

enum Slot {
    Pending(Instant),
    Ready(TextureHandle),
    Missing(String),
}

struct Job {
    key: String,
    url: String,
    max_px: u32,
}

#[derive(Default)]
struct Queue {
    jobs: Mutex<VecDeque<Job>>,
    ready: Condvar,
}

pub struct IconCache {
    slots: HashMap<String, Slot>,
    queue: Arc<Queue>,
    #[cfg(feature = "demo")]
    demo_tx: Jobs,
}

impl IconCache {
    pub fn new(jobs: &Jobs) -> Self {
        let queue = Arc::new(Queue::default());
        for _ in 0..WORKERS {
            let (queue, jobs) = (queue.clone(), jobs.clone());
            std::thread::spawn(move || worker(&queue, &jobs));
        }
        Self {
            slots: HashMap::new(),
            queue,
            #[cfg(feature = "demo")]
            demo_tx: jobs.clone(),
        }
    }

    /// Returns the image if loaded, otherwise schedules it. `url == None` means none is published.
    pub fn get(&mut self, key: &str, url: Option<&str>, max_px: u32) -> Option<&TextureHandle> {
        let Some(url) = url else {
            self.slots.entry(key.to_string()).or_insert_with(|| Slot::Missing("no logo published".into()));
            return None;
        };
        let stale = match self.slots.get(key) {
            None => true,
            Some(Slot::Pending(at)) => at.elapsed() > RETRY_AFTER,
            Some(_) => false,
        };
        if stale {
            if self.slots.len() >= MAX_CACHED {
                self.slots.clear();
            }
            self.slots.insert(key.to_string(), Slot::Pending(Instant::now()));
            self.enqueue(Job { key: key.to_string(), url: url.to_string(), max_px });
        }
        match self.slots.get(key) {
            Some(Slot::Ready(t)) => Some(t),
            _ => None,
        }
    }

    #[cfg(feature = "demo")]
    fn enqueue(&self, job: Job) {
        let img = super::demo::image(&job.key, job.max_px);
        self.demo_tx.send(Msg::Icon(job.key, Ok(img)));
    }

    #[cfg(not(feature = "demo"))]
    fn enqueue(&self, job: Job) {
        let mut q = self.queue.jobs.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        q.push_back(job);
        while q.len() > MAX_QUEUE {
            q.pop_front();
        }
        self.queue.ready.notify_one();
    }

    pub fn finish(&mut self, ctx: &egui::Context, key: String, result: Result<egui::ColorImage, String>) {
        let slot = match result {
            Ok(img) => Slot::Ready(ctx.load_texture(format!("img-{key}"), img, egui::TextureOptions::LINEAR)),
            // Rate limits and network hiccups are retried after RETRY_AFTER.
            Err(e) if is_transient(&e) => Slot::Pending(Instant::now()),
            Err(e) => Slot::Missing(e),
        };
        self.slots.insert(key, slot);
    }

    /// Fallback logo from the server's own `info.json`; never replaces a loaded logo.
    pub fn offer(&mut self, ctx: &egui::Context, key: &str, bytes: &[u8]) {
        if matches!(self.slots.get(key), Some(Slot::Ready(_))) {
            return;
        }
        if let Ok(img) = decode_image(bytes, LOGO_PX) {
            self.finish(ctx, key.to_string(), Ok(img));
        }
    }

    /// Why an image is missing, if known.
    pub fn error(&self, key: &str) -> Option<&str> {
        match self.slots.get(key) {
            Some(Slot::Missing(e)) => Some(e),
            _ => None,
        }
    }

    pub fn forget(&mut self, key: &str) {
        self.slots.remove(key);
    }
}

pub fn banner_key(id: &str) -> String {
    format!("banner:{id}")
}

fn is_transient(err: &str) -> bool {
    ["HTTP 429", "HTTP 5", "connection failed", "read error"].iter().any(|t| err.contains(t))
}

fn worker(queue: &Queue, jobs: &Jobs) {
    loop {
        let job = {
            let mut q = queue.jobs.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            loop {
                if let Some(job) = q.pop_back() {
                    break job;
                }
                q = queue.ready.wait(q).unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        let result = jobs.http.get(&job.url, http::LIMIT_ICON, &mut |_| {}).and_then(|bytes| decode_image(&bytes, job.max_px));
        jobs.send(Msg::Icon(job.key, result));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn transient_errors() {
        assert!(super::is_transient("HTTP 429"));
        assert!(super::is_transient("HTTP 503"));
        assert!(super::is_transient("connection failed: timeout"));
        assert!(!super::is_transient("HTTP 404"));
        assert!(!super::is_transient("HTTP 403 (blocked by Cloudflare)"));
    }
}
