//! All network access goes through this module.
//!
//! HTTPS only, fixed host allowlist, manually checked redirects and hard
//! size/time limits. Optional direct server queries never reach private networks.
//! Optional IP protection routes traffic through Tor or a user proxy (fail-closed).

use std::hash::{BuildHasher, Hasher};
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime};

use ureq::http::Uri;
use ureq::{Agent, Proxy};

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
const IP_CHECK_URL: &str = "https://check.torproject.org/api/ip";
pub const TOR_PORTS: [u16; 2] = [9150, 9050];

/// Where traffic goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Direct,
    Tor {
        port: u16,
    },
    /// User proxy/VPN, e.g. `socks5://127.0.0.1:1080` or `http://host:3128`.
    Proxy(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Privacy {
    pub route: Route,
    /// Also route the Cfx API (list, details, logos). Direct queries are always routed.
    pub all_traffic: bool,
    /// Tor only: a fresh circuit (exit IP) for every server.
    pub rotate: bool,
}

impl Default for Privacy {
    fn default() -> Self {
        Self { route: Route::Direct, all_traffic: false, rotate: true }
    }
}

impl Privacy {
    pub fn is_protected(&self) -> bool {
        self.route != Route::Direct
    }
}

struct Inner {
    privacy: Privacy,
    /// Tor isolation token for non-rotating traffic; changed by "new identity".
    session: String,
    api: Agent,
}

/// Cheap to clone; all clones share the current routing configuration.
#[derive(Clone)]
pub struct Http {
    inner: Arc<RwLock<Inner>>,
}

impl Default for Http {
    fn default() -> Self {
        let privacy = Privacy::default();
        let session = random_token();
        let api = build_agent(true, false, None);
        Self { inner: Arc::new(RwLock::new(Inner { privacy, session, api })) }
    }
}

fn random_token() -> String {
    // RandomState is seeded from the OS RNG; good enough for Tor isolation tokens.
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    format!("{:016x}", h.finish())
}

fn build_agent(https_only: bool, slow: bool, proxy: Option<Proxy>) -> Agent {
    let (connect, total) = match (https_only, slow) {
        (true, false) => (15, 300),
        (true, true) => (40, 400),
        (false, false) => (5, 10),
        (false, true) => (30, 60),
    };
    let direct = proxy.is_none();
    let mut cfg = Agent::config_builder()
        .https_only(https_only)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .user_agent(USER_AGENT)
        .timeout_connect(Some(Duration::from_secs(connect)))
        .timeout_global(Some(Duration::from_secs(total)));
    // A protected route never falls back to the environment or a direct connection.
    if !direct {
        cfg = cfg.proxy(proxy);
    }
    cfg.build().new_agent()
}

/// Proxy for a route; Tor gets `user:pass` so it isolates circuits per token.
fn proxy_for(route: &Route, token: &str) -> Result<Option<Proxy>, String> {
    match route {
        Route::Direct => Ok(None),
        Route::Tor { port } => Proxy::new(&format!("socks5h://cfxlens:{token}@127.0.0.1:{port}"))
            .map(Some)
            .map_err(|e| format!("invalid Tor proxy: {e}")),
        Route::Proxy(url) => parse_user_proxy(url).map(Some),
    }
}

/// Accepts socks5/socks5h/http proxies; socks5 is upgraded to socks5h so DNS never leaks.
pub fn parse_user_proxy(url: &str) -> Result<Proxy, String> {
    let url = url.trim();
    let (scheme, rest) = url.split_once("://").ok_or("missing scheme (socks5:// or http://)")?;
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "socks5" | "socks5h" | "socks" => "socks5h",
        "http" => "http",
        other => return Err(format!("unsupported proxy scheme: {other}")),
    };
    if rest.is_empty() || rest.len() > 255 || rest.contains(['/', ' ', '?', '#']) {
        return Err("invalid proxy address".into());
    }
    Proxy::new(&format!("{scheme}://{rest}")).map_err(|e| format!("invalid proxy address: {e}"))
}

/// Looks for a local Tor SOCKS port (Tor Browser 9150, Tor service 9050).
pub fn detect_tor() -> Option<u16> {
    TOR_PORTS
        .into_iter()
        .find(|p| TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], *p)), Duration::from_millis(400)).is_ok())
}

/// One server's direct queries: same exit for all paths, a fresh one per server when rotating.
pub struct ProbeSession {
    agent: Agent,
}

impl ProbeSession {
    pub fn get(&self, endpoint: &str, path: &str) -> Result<Vec<u8>, String> {
        if !matches!(path, "info.json" | "dynamic.json" | "players.json") {
            return Err("path not allowed".into());
        }
        let url = probe_base(endpoint)? + path;
        let mut resp =
            self.agent.get(&url).header("Accept", "application/json").call().map_err(|e| format!("unreachable: {e}"))?;
        match resp.status().as_u16() {
            200 => read_limited(resp.body_mut().with_config().limit(LIMIT_PROBE).reader(), &mut |_| {}),
            s => Err(format!("HTTP {s}")),
        }
    }
}

/// Result of the "check visible IP" button.
#[derive(Clone, Debug)]
pub struct IpCheck {
    pub ip: String,
    pub is_tor: bool,
}

impl Http {
    /// Validates and applies a new routing configuration for all clones.
    pub fn set_privacy(&self, privacy: Privacy) -> Result<(), String> {
        let mut inner = self.inner.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        let proxy = proxy_for(&privacy.route, &inner.session)?;
        inner.api = build_agent(true, privacy.is_protected(), if privacy.all_traffic { proxy } else { None });
        inner.privacy = privacy;
        Ok(())
    }

    pub fn privacy(&self) -> Privacy {
        self.inner.read().unwrap_or_else(std::sync::PoisonError::into_inner).privacy.clone()
    }

    /// New Tor circuit for non-rotating traffic.
    pub fn new_identity(&self) -> Result<(), String> {
        let privacy = {
            let mut inner = self.inner.write().unwrap_or_else(std::sync::PoisonError::into_inner);
            inner.session = random_token();
            inner.privacy.clone()
        };
        self.set_privacy(privacy)
    }

    fn api(&self) -> Agent {
        self.inner.read().unwrap_or_else(std::sync::PoisonError::into_inner).api.clone()
    }

    /// Agent for direct queries; always routed when protection is on.
    pub fn probe_session(&self) -> Result<ProbeSession, String> {
        let inner = self.inner.read().unwrap_or_else(std::sync::PoisonError::into_inner);
        let p = &inner.privacy;
        let token = if p.rotate && matches!(p.route, Route::Tor { .. }) { random_token() } else { inner.session.clone() };
        let proxy = proxy_for(&p.route, &token)?;
        Ok(ProbeSession { agent: build_agent(false, p.is_protected(), proxy) })
    }

    /// Shows which IP the outside world sees on the direct-query route.
    pub fn check_ip(&self) -> Result<IpCheck, String> {
        let session = self.probe_session()?;
        let mut resp = session.agent.get(IP_CHECK_URL).call().map_err(|e| format!("connection failed: {e}"))?;
        if resp.status().as_u16() != 200 {
            return Err(format!("HTTP {}", resp.status().as_u16()));
        }
        let body = read_limited(resp.body_mut().with_config().limit(64 * 1024).reader(), &mut |_| {})?;
        let v: serde_json::Value = serde_json::from_slice(&body).map_err(|_| "invalid response".to_string())?;
        let ip = v.get("IP").and_then(|x| x.as_str()).unwrap_or("?");
        Ok(IpCheck {
            ip: crate::sanitize::clean_line(ip),
            is_tor: v.get("IsTor").and_then(serde_json::Value::as_bool).unwrap_or(false),
        })
    }

    /// GET on an allowlisted host; every redirect target is validated again.
    pub fn get(&self, url: &str, limit: u64, progress: &mut dyn FnMut(u64)) -> Result<Vec<u8>, String> {
        let mut current = url.to_string();
        for _ in 0..=MAX_REDIRECTS {
            let uri = check_allowed(&current)?;
            let mut req = self.api().get(&current);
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
    fn proxies() {
        assert!(parse_user_proxy("socks5://127.0.0.1:1080").is_ok());
        assert!(parse_user_proxy("http://user:pass@proxy.example:3128").is_ok());
        assert!(parse_user_proxy("127.0.0.1:1080").is_err());
        assert!(parse_user_proxy("ftp://x:1").is_err());
        assert!(parse_user_proxy("socks5://host/path").is_err());
        assert_ne!(random_token(), random_token());
    }

    #[test]
    fn privacy_switching() {
        let http = Http::default();
        assert!(!http.privacy().is_protected());
        let tor = Privacy { route: Route::Tor { port: 9150 }, all_traffic: false, rotate: true };
        http.set_privacy(tor.clone()).unwrap();
        assert_eq!(http.clone().privacy(), tor, "clones share the configuration");
        assert!(http.set_privacy(Privacy { route: Route::Proxy("nope".into()), ..Privacy::default() }).is_err());
        assert_eq!(http.privacy(), tor, "invalid config leaves the previous one active");
    }

    #[test]
    fn fail_closed_when_proxy_is_down() {
        // Port 9 (discard) on localhost is closed: the request must fail instead of going direct.
        let http = Http::default();
        http.set_privacy(Privacy { route: Route::Tor { port: 9 }, all_traffic: true, rotate: true }).unwrap();
        let session = http.probe_session().unwrap();
        assert!(session.get("51.75.1.2:30120", "info.json").is_err());
        assert!(http.get("https://frontend.cfx-services.net/api/servers/single/abc123", 1024, &mut |_| {}).is_err());
    }

    /// Minimal SOCKS5 server that records (username, password, target) and refuses the connect.
    fn fake_socks(conns: usize) -> (u16, std::sync::mpsc::Receiver<(String, String, String)>) {
        use std::io::{Read as _, Write as _};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(conns) {
                let mut c = stream.unwrap();
                let mut b = [0u8; 2];
                c.read_exact(&mut b).unwrap();
                let mut methods = vec![0u8; b[1] as usize];
                c.read_exact(&mut methods).unwrap();
                assert!(methods.contains(&2), "client must offer user/pass auth for Tor isolation");
                c.write_all(&[5, 2]).unwrap();
                let field = |c: &mut std::net::TcpStream| {
                    let mut len = [0u8; 1];
                    c.read_exact(&mut len).unwrap();
                    let mut v = vec![0u8; len[0] as usize];
                    c.read_exact(&mut v).unwrap();
                    String::from_utf8(v).unwrap()
                };
                let mut ver = [0u8; 1];
                c.read_exact(&mut ver).unwrap();
                let (user, pass) = (field(&mut c), field(&mut c));
                c.write_all(&[1, 0]).unwrap();
                let mut head = [0u8; 4];
                c.read_exact(&mut head).unwrap();
                let target = match head[3] {
                    1 => {
                        let mut a = [0u8; 4];
                        c.read_exact(&mut a).unwrap();
                        std::net::Ipv4Addr::from(a).to_string()
                    }
                    3 => format!("dns:{}", field(&mut c)),
                    t => format!("atyp{t}"),
                };
                let mut port = [0u8; 2];
                c.read_exact(&mut port).unwrap();
                let _ = c.write_all(&[5, 5, 0, 1, 0, 0, 0, 0, 0, 0]);
                tx.send((user, pass, format!("{target}:{}", u16::from_be_bytes(port)))).unwrap();
            }
        });
        (port, rx)
    }

    #[test]
    fn traffic_goes_through_tor_with_isolation() {
        let (port, rx) = fake_socks(4);
        let http = Http::default();
        http.set_privacy(Privacy { route: Route::Tor { port }, all_traffic: true, rotate: true }).unwrap();

        // Two servers -> two different isolation tokens (different Tor exits).
        assert!(http.probe_session().unwrap().get("51.75.1.2:30120", "info.json").is_err());
        assert!(http.probe_session().unwrap().get("51.75.9.9:30120", "info.json").is_err());
        let a = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let b = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(a.2, "51.75.1.2:30120");
        assert_eq!(b.2, "51.75.9.9:30120");
        assert_ne!(a.1, b.1, "each server must get its own Tor circuit");

        // API traffic: the hostname is resolved by the proxy (socks5h) -> no local DNS leak.
        assert!(http.get("https://frontend.cfx-services.net/api/servers/single/abc123", 1024, &mut |_| {}).is_err());
        let c = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(c.2, "dns:frontend.cfx-services.net:443");

        // Without rotation all direct queries share one identity.
        http.set_privacy(Privacy { route: Route::Tor { port }, all_traffic: false, rotate: false }).unwrap();
        assert!(http.probe_session().unwrap().get("51.75.1.2:30120", "info.json").is_err());
        let d = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(d.1, http.inner.read().unwrap().session);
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
