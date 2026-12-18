//! All network access goes through this module.
//!
//! HTTPS only, fixed host allowlist, manually checked redirects and hard
//! size/time limits. Optional direct server queries never reach private networks.

use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use ureq::Agent;
use ureq::http::Uri;

pub const API_BASE: &str = "https://frontend.cfx-services.net/api/servers";
const ALLOWED_HOSTS: &[&str] = &["frontend.cfx-services.net", "changelogs-live.fivem.net", "forum.cfx.re"];
/// Official Cfx CDNs that API redirects may point to (e.g. for logos).
const ALLOWED_SUFFIXES: &[&str] = &[".cfx-services.net", ".fivem.net"];
const OPENABLE_HOSTS: &[&str] = &["cfx.re", "forum.cfx.re", "servers.fivem.net"];
/// The Cfx API sits behind Cloudflare and rejects requests that do not look like the
/// official web browser. These are the headers servers.fivem.net itself sends; they
/// reveal nothing about the local system.
const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const BROWSER_HEADERS: &[(&str, &str)] = &[
    ("Accept", "*/*"),
    ("Accept-Language", "en-US,en;q=0.9"),
    ("Origin", "https://servers.fivem.net"),
    ("Referer", "https://servers.fivem.net/"),
];
const MAX_REDIRECTS: usize = 3;

pub const LIMIT_LIST: u64 = 256 * 1024 * 1024;
pub const LIMIT_JSON: u64 = 16 * 1024 * 1024;
pub const LIMIT_ICON: u64 = 2 * 1024 * 1024;
const LIMIT_PROBE: u64 = 8 * 1024 * 1024;

#[derive(Clone)]
pub struct Http {
    api: Agent,
    probe: Agent,
}

impl Default for Http {
    fn default() -> Self {
        let base = |https_only, connect, total| {
            Agent::config_builder()
                .https_only(https_only)
                .max_redirects(0)
                .max_redirects_will_error(false)
                .http_status_as_error(false)
                .user_agent(USER_AGENT)
                .timeout_connect(Some(Duration::from_secs(connect)))
                .timeout_global(Some(Duration::from_secs(total)))
                .build()
                .new_agent()
        };
        Self { api: base(true, 15, 300), probe: base(false, 5, 10) }
    }
}

impl Http {
    /// GET on an allowlisted host; every redirect target is validated again.
    pub fn get(&self, url: &str, limit: u64, progress: &mut dyn FnMut(u64)) -> Result<Vec<u8>, String> {
        let mut current = url.to_string();
        for _ in 0..=MAX_REDIRECTS {
            let uri = check_allowed(&current)?;
            let mut req = self.api.get(&current);
            for (k, v) in BROWSER_HEADERS {
                req = req.header(*k, *v);
            }
            let mut resp = req.call().map_err(|e| format!("connection failed: {e}"))?;
            let status = resp.status().as_u16();
            if (300..400).contains(&status) {
                let loc = resp.headers().get("location").and_then(|v| v.to_str().ok()).ok_or("redirect without location")?;
                current = resolve_redirect(&uri, loc)?;
                continue;
            }
            if status != 200 {
                let blocked = resp.headers().get("cf-mitigated").is_some() || status == 403;
                return Err(if blocked { format!("HTTP {status} (blocked by Cloudflare)") } else { format!("HTTP {status}") });
            }
            return read_limited(resp.body_mut().with_config().limit(limit).reader(), progress);
        }
        Err("too many redirects".into())
    }

    /// Opt-in direct query of `/info.json`, `/dynamic.json` or `/players.json` on a game server.
    pub fn probe(&self, endpoint: &str, path: &str) -> Result<Vec<u8>, String> {
        if !matches!(path, "info.json" | "dynamic.json" | "players.json") {
            return Err("path not allowed".into());
        }
        let url = probe_base(endpoint)? + path;
        let mut resp =
            self.probe.get(&url).header("Accept", "application/json").call().map_err(|e| format!("unreachable: {e}"))?;
        match resp.status().as_u16() {
            200 => read_limited(resp.body_mut().with_config().limit(LIMIT_PROBE).reader(), &mut |_| {}),
            s => Err(format!("HTTP {s}")),
        }
    }
}

fn read_limited(mut reader: impl Read, progress: &mut dyn FnMut(u64)) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(1 << 20);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("read error: {e}"))?;
        if n == 0 {
            return Ok(out);
        }
        out.extend_from_slice(&buf[..n]);
        progress(out.len() as u64);
    }
}

fn check_allowed(url: &str) -> Result<Uri, String> {
    let uri: Uri = url.parse().map_err(|_| "invalid URL".to_string())?;
    let auth = uri.authority().ok_or("URL without host")?;
    if uri.scheme_str() != Some("https") || auth.as_str().contains('@') || auth.port_u16().is_some_and(|p| p != 443) {
        return Err("URL not allowed".into());
    }
    let host = auth.host().to_ascii_lowercase();
    if !ALLOWED_HOSTS.contains(&host.as_str()) && !ALLOWED_SUFFIXES.iter().any(|s| host.ends_with(s)) {
        return Err(format!("host not allowlisted: {host}"));
    }
    Ok(uri)
}

fn resolve_redirect(base: &Uri, location: &str) -> Result<String, String> {
    if location.starts_with("https://") {
        return Ok(location.to_string());
    }
    if location.starts_with('/') && !location.starts_with("//") {
        let host = base.authority().map(|a| a.as_str()).ok_or("base without host")?;
        return Ok(format!("https://{host}{location}"));
    }
    Err("redirect target not allowed".into())
}

/// Base URL for a direct query: public IPs or Cfx proxy hosts only.
pub fn probe_base(endpoint: &str) -> Result<String, String> {
    let ep = endpoint.trim();
    if let Ok(addr) = ep.parse::<SocketAddr>() {
        return if is_public_ip(addr.ip()) { Ok(format!("http://{addr}/")) } else { Err("not a public IP".into()) };
    }
    if let Some(host) = ep.strip_prefix("https://").map(|r| r.trim_end_matches('/')) {
        let ok = host.len() <= 253
            && host.ends_with(".users.cfx.re")
            && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
        if ok {
            return Ok(format!("https://{host}/"));
        }
    }
    Err("endpoint format not supported".into())
}

pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or_else(|| is_public_v6(v6), is_public_v4),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || o[0] == 0
        || o[0] >= 240
        || (o[0] == 100 && (64..128).contains(&o[1]))
        || (o[0] == 198 && (18..20).contains(&o[1]))
        || (o[0] == 192 && o[1] == 0 && o[2] == 0))
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (s[0] & 0xfe00) == 0xfc00
        || (s[0] & 0xffc0) == 0xfe80
        || (s[0] == 0x2001 && s[1] == 0x0db8)
        || (s[0] == 0x0064 && s[1] == 0xff9b)
        || s[0] == 0)
}

/// Normalises a join code (`abc123`, `cfx.re/join/abc123`, `connect cfx.re/join/abc123`).
pub fn parse_join_code(input: &str) -> Option<String> {
    let t = input.trim();
    let t = t.strip_prefix("connect ").unwrap_or(t).trim();
    let code = t.trim_end_matches('/').rsplit('/').next().unwrap_or(t).trim().to_ascii_lowercase();
    ((3..=16).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphanumeric())).then_some(code)
}

pub fn valid_forum_username(name: &str) -> bool {
    (1..=60).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

pub fn url_stream() -> String {
    format!("{API_BASE}/streamRedir/")
}
pub fn url_single(code: &str) -> Option<String> {
    parse_join_code(code).map(|c| format!("{API_BASE}/single/{c}"))
}
pub fn url_icon(code: &str, icon_version: i64) -> Option<String> {
    parse_join_code(code).map(|c| format!("{API_BASE}/icon/{c}/{icon_version}.png"))
}

/// Image URL published by a server (`icon_url`, `banner_detail`): only accepted when it is
/// hosted by Cfx itself (e.g. `cfx-server-metadata.cfx-services.net`), never third parties.
pub fn cfx_image_url(raw: &str) -> Option<String> {
    let url = raw.trim();
    (url.len() <= 512 && check_allowed(url).is_ok()).then(|| url.to_string())
}

/// Server logo: `vars.icon_url` (current API), else the legacy `iconVersion` endpoint.
pub fn logo_url(icon_url: Option<&str>, code: &str, icon_version: i64) -> Option<String> {
    icon_url.and_then(cfx_image_url).or_else(|| (icon_version != 0).then(|| url_icon(code, icon_version)).flatten())
}
pub fn url_versions(platform: &str) -> Option<String> {
    matches!(platform, "win32" | "linux")
        .then(|| format!("https://changelogs-live.fivem.net/api/changelog/versions/{platform}/server"))
}
pub fn url_forum_user(name: &str) -> Option<String> {
    valid_forum_username(name).then(|| format!("https://forum.cfx.re/u/{name}.json"))
}
pub fn join_url(code: &str) -> String {
    format!("https://cfx.re/join/{code}")
}

/// PTR lookup through the system resolver, public IPs only.
pub fn reverse_dns(endpoint: &str) -> Result<String, String> {
    let addr: SocketAddr = endpoint.trim().parse().map_err(|_| "not an IP:port endpoint".to_string())?;
    if !is_public_ip(addr.ip()) {
        return Err("not a public IP".into());
    }
    dns_lookup::lookup_addr(&addr.ip()).map_err(|e| format!("no PTR record ({e})"))
}

/// Only known Cfx pages may be opened in the browser.
pub fn is_safe_to_open(url: &str) -> bool {
    let Ok(uri) = url.parse::<Uri>() else { return false };
    let Some(auth) = uri.authority() else { return false };
    uri.scheme_str() == Some("https")
        && !auth.as_str().contains('@')
        && auth.port().is_none()
        && OPENABLE_HOSTS.contains(&auth.host().to_ascii_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist() {
        assert!(check_allowed("https://frontend.cfx-services.net/api/servers/streamRedir/").is_ok());
        for bad in [
            "http://frontend.cfx-services.net/",
            "https://evil.example/",
            "https://user@frontend.cfx-services.net/",
            "https://frontend.cfx-services.net:8443/",
            "https://frontend.cfx-services.net.evil.example/",
            "https://evilcfx-services.net/",
            "https://owner-abc.users.cfx.re/",
        ] {
            assert!(check_allowed(bad).is_err(), "{bad}");
        }
        assert!(check_allowed("https://cdn.cfx-services.net/icons/x.png").is_ok());
    }

    #[test]
    fn redirects() {
        let base: Uri = "https://frontend.cfx-services.net/api/servers/streamRedir/".parse().unwrap();
        assert_eq!(
            resolve_redirect(&base, "/api/servers/stream/123/").unwrap(),
            "https://frontend.cfx-services.net/api/servers/stream/123/"
        );
        assert!(resolve_redirect(&base, "//evil.example/x").is_err());
        assert!(resolve_redirect(&base, "http://evil.example/").is_err());
        assert!(check_allowed(&resolve_redirect(&base, "https://evil.example/").unwrap()).is_err());
    }

    #[test]
    fn ssrf_protection() {
        for bad in [
            "127.0.0.1:30120",
            "192.168.1.1:80",
            "10.0.0.5:30120",
            "172.16.0.1:1",
            "169.254.169.254:80",
            "100.64.1.1:30120",
            "0.0.0.0:30120",
            "[::1]:30120",
            "[fe80::1]:30120",
            "[fd00::1]:30120",
            "[::ffff:192.168.0.1]:30120",
            "https://evil.example/",
            "https://x.users.cfx.re.evil.example/",
            "https://a@x.users.cfx.re/",
        ] {
            assert!(probe_base(bad).is_err(), "{bad} must be blocked");
        }
        assert_eq!(probe_base("51.75.1.2:30120").unwrap(), "http://51.75.1.2:30120/");
        assert!(probe_base("https://owner-abc123.users.cfx.re/").is_ok());
    }

    #[test]
    fn image_urls() {
        let cfx = "https://cfx-server-metadata.cfx-services.net/images/a325fd7f-b333-4300-ae15-85364750c26e";
        assert_eq!(cfx_image_url(cfx).as_deref(), Some(cfx));
        assert!(cfx_image_url("https://i.imgur.com/x.png").is_none());
        assert!(cfx_image_url("http://cfx-server-metadata.cfx-services.net/images/x").is_none());
        assert_eq!(logo_url(Some(cfx), "abc123", 0).as_deref(), Some(cfx));
        assert_eq!(logo_url(Some("https://evil.example/x.png"), "abc123", 5).unwrap(), format!("{API_BASE}/icon/abc123/5.png"));
        assert!(logo_url(None, "abc123", 0).is_none());
    }

    #[test]
    fn join_codes() {
        assert_eq!(parse_join_code("https://cfx.re/join/AbC123").as_deref(), Some("abc123"));
        assert_eq!(parse_join_code("connect cfx.re/join/xyz789").as_deref(), Some("xyz789"));
        assert_eq!(parse_join_code("../../etc").as_deref(), Some("etc"));
        assert!(parse_join_code("abc?x=1").is_none());
        assert!(parse_join_code("..%2f..").is_none());
        assert!(parse_join_code("").is_none());
    }

    #[test]
    fn openable_urls() {
        assert!(is_safe_to_open("https://cfx.re/join/abc123"));
        assert!(is_safe_to_open("https://forum.cfx.re/u/someone"));
        for bad in ["http://cfx.re/join/abc", "https://cfx.re.evil.example/", "javascript:alert(1)", "file:///C:/Windows"] {
            assert!(!is_safe_to_open(bad), "{bad}");
        }
    }
}
