//! Localisation. Every language must define every string (enforced by the compiler).

mod de;
mod en;
mod es;
mod fr;
mod names;
mod pl;
mod pt;
mod ru;

use std::fmt::Display;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    De,
    Es,
    Fr,
    Ru,
    Pt,
    Pl,
}

impl Lang {
    /// Order matches the columns in `names.rs`.
    pub const ALL: [Lang; 7] = [Lang::En, Lang::De, Lang::Es, Lang::Fr, Lang::Ru, Lang::Pt, Lang::Pl];

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::Ru => "Русский",
            Lang::Pt => "Português (BR)",
            Lang::Pl => "Polski",
        }
    }

    /// Country code used for the flag icon.
    pub fn flag(self) -> &'static str {
        match self {
            Lang::En => "GB",
            Lang::De => "DE",
            Lang::Es => "ES",
            Lang::Fr => "FR",
            Lang::Ru => "RU",
            Lang::Pt => "BR",
            Lang::Pl => "PL",
        }
    }

    pub fn thousands_sep(self) -> char {
        match self {
            Lang::En => ',',
            Lang::De | Lang::Es | Lang::Pt => '.',
            Lang::Fr | Lang::Ru | Lang::Pl => '\u{a0}',
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &en::STRINGS,
            Lang::De => &de::STRINGS,
            Lang::Es => &es::STRINGS,
            Lang::Fr => &fr::STRINGS,
            Lang::Ru => &ru::STRINGS,
            Lang::Pt => &pt::STRINGS,
            Lang::Pl => &pl::STRINGS,
        }
    }

    pub fn from_locale(tag: &str) -> Lang {
        match tag.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase().as_str() {
            "de" => Lang::De,
            "es" => Lang::Es,
            "fr" => Lang::Fr,
            "ru" => Lang::Ru,
            "pt" => Lang::Pt,
            "pl" => Lang::Pl,
            _ => Lang::En,
        }
    }

    /// OS language, English as fallback. Nothing is persisted.
    pub fn detect() -> Lang {
        sys_locale::get_locale().map(|l| Lang::from_locale(&l)).unwrap_or_default()
    }

    pub fn country_name(self, code: &str) -> &'static str {
        names::country(code).map_or_else(|| self.strings().unknown, |n| n[self as usize])
    }

    pub fn language_name(self, code: &str) -> &'static str {
        names::language(code).map_or_else(|| self.strings().unknown, |n| n[self as usize])
    }
}

/// Replaces each `{}` in `template` with the next argument.
pub fn fmt(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut args = args.iter();
    let mut rest = template;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = args.next() {
            out.push_str(&a.to_string());
        }
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

macro_rules! strings {
    ($($name:ident),* $(,)?) => {
        pub struct Strings {
            $(pub $name: &'static str,)*
            /// Discourse trust levels 0 to 4.
            pub trust_levels: [&'static str; 5],
        }

        impl Strings {
            #[cfg(test)]
            fn entries(&self) -> Vec<(&'static str, &'static str)> {
                vec![$((stringify!($name), self.$name)),*]
            }
        }
    };
}

strings! {
    app_subtitle,
    refresh, refresh_hint, loading_list, list_error,
    join_hint, analyze, invalid_code,
    settings, language, show_logos, show_logos_hint,
    direct_on, direct_off, direct_hint,
    status_servers, status_players, updated_now, updated_ago, skipped, shortcuts, copied,
    filters, active, reset,
    search, search_hint, syntax, syn_and, syn_phrase, syn_exclude, syn_regex, syn_resource, syn_tag, syn_country, syn_lang,
    syn_ip, invalid_regex,
    game, all,
    country, all_countries, unknown,
    language_filter, all_languages,
    tags, tags_include, tags_exclude, popular_tags,
    server, hide_empty, hide_full, only_onesync, only_pure, hide_scripthook, min_players, min_slots, gamebuild,
    sorting, sort_players, sort_boost, sort_name, sort_slots, sort_resources, reverse,
    copy_csv,
    col_name, col_players, col_tags, col_boost, col_code, sort_hint,
    list_failed, list_loading, no_results,
    empty_title, empty_hint, what_you_get, feature_connection, feature_owner, feature_software, feature_copy, privacy_note,
    loading_detail, detail_failed, retry,
    chip_onesync, chip_ver_ok, chip_ver_old, chip_ver_critical, chip_ip_public, chip_cfx_proxy, chip_own_proxy, chip_private_ip,
    copy_all, copy_all_hint, json_hint, join_link, join_link_hint, open_browser, reload,
    fallback_warning,
    tab_overview, tab_vars, tab_resources, tab_players,
    sec_connection, sec_owner, sec_status, sec_software, sec_direct,
    join_code, f8_command, endpoint, not_published, ip_port, reverse_dns,
    ep_direct, ep_private, ep_proxy, ep_other,
    no_owner, name, owner_id, forum_profile, avatar_url, forum_name, display_name, registered, last_online, last_post,
    trust_level, badges, profile_views, open_forum, loading,
    locale, players, self_reported, hostname, project_name, description, gametype, map, last_seen, support_status,
    private, fallback, upvote, burst, enhanced_host, yes, no,
    server_string, branch, platform, build, rating, reference, txadmin,
    rate_critical, rate_outdated, rate_recommended, rate_latest,
    cat_framework, cat_inventory, cat_voice, cat_database, cat_admin, cat_phone, cat_anticheat, anticheat_unknown, stack_note,
    direct_disabled, querying, version, variables, resources, has_icon, steam_ticket, live_players, notice, error,
    no_direct_endpoint,
    filter_vars, filter_resources, copy_list, click_to_copy, copy_players, no_players, id, ping, identifiers_note,
    what_report, what_list, what_json, what_res_list, what_resource, what_players, copy,
    report_title,
    copy_diagnostics, what_diag, players_hidden, players_direct_hint, players_unavailable, players_from_server, logo_error,
    ep_hidden, chip_ip_hidden, suspended_till,
    privacy_title, privacy_off, privacy_on, route_off, route_tor, route_proxy, tor_port, detect_tor, tor_found, tor_not_found, proxy_url, proxy_hint, invalid_proxy, scope_all, scope_hint, rotate_ip, rotate_hint, new_identity, check_ip, ip_result, ip_check_fail, fail_closed, rdns_off, protected_note, apply, applied,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_are_complete_and_consistent() {
        let en = Lang::En.strings().entries();
        for lang in Lang::ALL {
            let s = lang.strings();
            assert!(s.trust_levels.iter().all(|t| !t.is_empty()), "{lang:?} trust levels");
            for ((key, en_val), (_, val)) in en.iter().zip(s.entries()) {
                assert!(!val.trim().is_empty(), "{lang:?}.{key} is empty");
                assert_eq!(en_val.matches("{}").count(), val.matches("{}").count(), "{lang:?}.{key} placeholders differ");
            }
        }
    }

    #[test]
    fn names_and_detection() {
        assert_eq!(Lang::De.country_name("DE"), "Deutschland");
        assert_eq!(Lang::Ru.country_name("DE"), "Германия");
        assert_eq!(Lang::Fr.language_name("de"), "Allemand");
        assert_eq!(Lang::En.country_name("??"), "Unknown");
        assert_eq!(Lang::from_locale("pt-BR"), Lang::Pt);
        assert_eq!(Lang::from_locale("ja-JP"), Lang::En);
        assert_eq!(fmt("{} of {}", &[&1, &"x"]), "1 of x");
        assert_eq!(fmt("{} {}", &[&1]), "1 ");
    }
}
