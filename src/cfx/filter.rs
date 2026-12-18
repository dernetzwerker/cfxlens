//! Filters, search query syntax and sorting.

use std::collections::HashMap;

use regex::{Regex, RegexBuilder};

use super::server::{Game, ServerEntry};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameFilter {
    FiveM,
    RedM,
    All,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortKey {
    Players,
    Boost,
    Name,
    Slots,
    Resources,
}

impl SortKey {
    pub const ALL: [SortKey; 5] = [SortKey::Players, SortKey::Boost, SortKey::Name, SortKey::Slots, SortKey::Resources];

    /// Names sort ascending by default, everything else descending.
    pub fn default_desc(self) -> bool {
        self != SortKey::Name
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Filters {
    pub query: String,
    pub game: GameFilter,
    pub lang: String,
    pub country: String,
    pub tags_include: String,
    pub tags_exclude: String,
    pub hide_empty: bool,
    pub hide_full: bool,
    pub min_players: i32,
    pub min_slots: i32,
    pub gamebuild: String,
    pub only_onesync: bool,
    pub only_pure: bool,
    pub hide_scripthook: bool,
    pub sort: SortKey,
    pub sort_desc: bool,
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            query: String::new(),
            game: GameFilter::FiveM,
            lang: String::new(),
            country: String::new(),
            tags_include: String::new(),
            tags_exclude: String::new(),
            hide_empty: false,
            hide_full: false,
            min_players: 0,
            min_slots: 0,
            gamebuild: String::new(),
            only_onesync: false,
            only_pure: false,
            hide_scripthook: false,
            sort: SortKey::Players,
            sort_desc: true,
        }
    }
}

impl Filters {
    /// Number of active filters (sorting excluded).
    pub fn active_count(&self) -> usize {
        let d = Filters::default();
        [
            !self.query.trim().is_empty(),
            self.game != d.game,
            !self.lang.is_empty(),
            !self.country.is_empty(),
            !self.tags_include.trim().is_empty(),
            !self.tags_exclude.trim().is_empty(),
            self.hide_empty,
            self.hide_full,
            self.min_players > 0,
            self.min_slots > 0,
            !self.gamebuild.is_empty(),
            self.only_onesync,
            self.only_pure,
            self.hide_scripthook,
        ]
        .into_iter()
        .filter(|b| *b)
        .count()
    }
}

#[derive(Debug)]
enum Term {
    Text(String),
    Regex(Regex),
    Resource(String),
    Tag(String),
    Lang(String),
    Country(String),
    Endpoint(String),
}

#[derive(Debug, Default)]
pub struct Query {
    include: Vec<Term>,
    exclude: Vec<Term>,
    /// Offending pattern of an invalid regex.
    pub invalid_regex: Option<String>,
}

/// `word` · `"exact phrase"` · `-exclude` · `~regex` · `res:` · `tag:` · `lang:` · `land:`/`country:` · `ip:`
pub fn parse_query(q: &str) -> Query {
    let mut out = Query::default();
    for raw in tokenize(q) {
        let (neg, tok) = match raw.strip_prefix('-') {
            Some(rest) if !rest.is_empty() => (true, rest.to_string()),
            _ => (false, raw),
        };
        let term = if let Some(re) = tok.strip_prefix('~') {
            match RegexBuilder::new(re).case_insensitive(true).size_limit(1 << 20).dfa_size_limit(1 << 20).build() {
                Ok(r) => Term::Regex(r),
                Err(_) => {
                    out.invalid_regex = Some(re.to_string());
                    continue;
                }
            }
        } else if let Some((k, v)) = tok.split_once(':').filter(|(_, v)| !v.is_empty()) {
            let v = v.to_lowercase();
            match k.to_lowercase().as_str() {
                "res" | "resource" => Term::Resource(v),
                "tag" => Term::Tag(v),
                "lang" | "locale" => Term::Lang(v),
                "land" | "country" => Term::Country(v.to_uppercase()),
                "ip" | "endpoint" => Term::Endpoint(v),
                _ => Term::Text(tok.to_lowercase()),
            }
        } else {
            Term::Text(tok.to_lowercase())
        };
        if neg { out.exclude.push(term) } else { out.include.push(term) }
    }
    out
}

fn tokenize(q: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in q.chars().take(1024) {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.truncate(32);
    out
}

fn matches(t: &Term, s: &ServerEntry) -> bool {
    match t {
        Term::Text(x) => s.haystack.contains(x.as_str()),
        Term::Regex(r) => r.is_match(&s.haystack),
        Term::Resource(x) => s.resources_lc.iter().any(|r| r.contains(x.as_str())),
        Term::Tag(x) => s.tags.iter().any(|t| t.contains(x.as_str())),
        Term::Lang(x) => s.locale.to_lowercase().starts_with(x.as_str()),
        Term::Country(x) => s.country == *x,
        Term::Endpoint(x) => s.connect_end_points.iter().any(|e| e.to_lowercase().contains(x.as_str())),
    }
}

fn csv_list(s: &str) -> Vec<String> {
    s.split(',').map(|t| t.trim().to_lowercase()).filter(|t| !t.is_empty()).collect()
}

/// Returns indices of matching servers, sorted.
pub fn apply(servers: &[ServerEntry], f: &Filters, q: &Query) -> Vec<usize> {
    let inc_tags = csv_list(&f.tags_include);
    let exc_tags = csv_list(&f.tags_exclude);
    let keep = |s: &ServerEntry| {
        let game_ok = match f.game {
            GameFilter::FiveM => s.game == Game::FiveM,
            GameFilter::RedM => s.game == Game::RedM,
            GameFilter::All => true,
        };
        game_ok
            && (f.lang.is_empty() || s.lang == f.lang)
            && (f.country.is_empty() || s.country == f.country)
            && !(f.hide_empty && s.clients == 0)
            && !(f.hide_full && s.is_full())
            && s.clients >= f.min_players
            && s.max_clients >= f.min_slots
            && (f.gamebuild.is_empty() || s.gamebuild == f.gamebuild)
            && (!f.only_onesync || s.onesync)
            && (!f.only_pure || s.pure_level > 0)
            && !(f.hide_scripthook && s.script_hook)
            && inc_tags.iter().all(|t| s.tags.contains(t))
            && !exc_tags.iter().any(|t| s.tags.contains(t))
            && q.include.iter().all(|t| matches(t, s))
            && !q.exclude.iter().any(|t| matches(t, s))
    };
    let mut idx: Vec<usize> = (0..servers.len()).filter(|&i| keep(&servers[i])).collect();
    idx.sort_by(|&a, &b| {
        let (x, y) = (&servers[a], &servers[b]);
        let ord = match f.sort {
            SortKey::Players => x.clients.cmp(&y.clients).then(x.upvote.cmp(&y.upvote)),
            SortKey::Boost => x.upvote.cmp(&y.upvote).then(x.clients.cmp(&y.clients)),
            SortKey::Name => x.name_lc.cmp(&y.name_lc),
            SortKey::Slots => x.max_clients.cmp(&y.max_clients),
            SortKey::Resources => x.resources.len().cmp(&y.resources.len()),
        };
        if f.sort_desc { ord.reverse() } else { ord }
    });
    idx
}

/// Value counts for dropdowns, most frequent first.
pub fn count_values<'a>(it: impl Iterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut m: HashMap<&str, usize> = HashMap::new();
    for v in it {
        *m.entry(v).or_default() += 1;
    }
    let mut v: Vec<(String, usize)> = m.into_iter().map(|(k, c)| (k.to_string(), c)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cfx::server::tests::entry;

    fn sample() -> Vec<ServerEntry> {
        vec![
            entry("aaa111", "^1Berlin RP", 50, &[("locale", "de-DE"), ("tags", "roleplay,esx,deutsch")], &["es_extended"]),
            entry("bbb222", "LA Life", 0, &[("locale", "en-US"), ("tags", "roleplay,qbcore")], &["qb-core"]),
            entry("ccc333", "Wild West", 10, &[("locale", "en-US"), ("gamename", "rdr3")], &["vorp_core"]),
            entry("ddd444", "Full House", 64, &[("locale", "de-AT"), ("onesync_enabled", "true")], &[]),
        ]
    }

    fn ids(s: &[ServerEntry], f: &Filters) -> Vec<String> {
        apply(s, f, &parse_query(&f.query)).into_iter().map(|i| s[i].id.clone()).collect()
    }

    #[test]
    fn filters() {
        let s = sample();
        let mut f = Filters::default();
        assert_eq!(ids(&s, &f), ["ddd444", "aaa111", "bbb222"]);
        f.lang = "de".into();
        assert_eq!(ids(&s, &f), ["ddd444", "aaa111"]);
        f.hide_full = true;
        assert_eq!(ids(&s, &f), ["aaa111"]);
        assert_eq!(ids(&s, &Filters { country: "AT".into(), ..Default::default() }), ["ddd444"]);
        assert_eq!(ids(&s, &Filters { game: GameFilter::RedM, ..Default::default() }), ["ccc333"]);
        let f = Filters { game: GameFilter::All, hide_empty: true, only_onesync: true, ..Default::default() };
        assert_eq!(ids(&s, &f), ["ddd444"]);
        let f = Filters { tags_include: "roleplay".into(), tags_exclude: "qbcore".into(), ..Default::default() };
        assert_eq!(ids(&s, &f), ["aaa111"]);
        assert_eq!(f.active_count(), 2);
    }

    #[test]
    fn query_syntax() {
        let s = sample();
        let f = |q: &str| Filters { query: q.into(), game: GameFilter::All, ..Default::default() };
        assert_eq!(ids(&s, &f("berlin")), ["aaa111"]);
        assert_eq!(ids(&s, &f("res:qb-core")), ["bbb222"]);
        assert_eq!(ids(&s, &f("roleplay -esx")), ["bbb222"]);
        assert_eq!(ids(&s, &f("~^(la|wild)")), ["ccc333", "bbb222"]);
        assert_eq!(ids(&s, &f("\"full house\"")), ["ddd444"]);
        assert_eq!(ids(&s, &f("tag:qbcore")), ["bbb222"]);
        assert_eq!(ids(&s, &f("land:at")), ["ddd444"]);
        assert_eq!(ids(&s, &f("ip:51.75")).len(), 4);
        assert!(parse_query("~(unclosed").invalid_regex.is_some());
    }
}
