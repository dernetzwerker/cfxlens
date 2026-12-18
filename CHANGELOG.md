# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [2.1.1] - 2026-12-19

### Changed
- README (English and German) rewritten for 2.1: IP protection guide, new graphics and screenshots, legal notice.
- UI texts in all languages no longer use dashes.

## [2.1.0] - 2026-12-19

### Added
- **IP protection** (🛡 in the top bar): route direct queries: optionally all traffic: through Tor
  (Tor Browser / Tor service, auto-detected) or your own SOCKS5/HTTP proxy or VPN.
- **New random IP for every server** via Tor stream isolation, plus "New identity".
- "Check visible IP" button (via `check.torproject.org`, only when clicked).
- Fail-closed design: if Tor or the proxy is unreachable nothing is sent; DNS is resolved by the proxy
  (SOCKS5h) and reverse DNS is disabled while protection is on.

## [2.0.2] - 2026-12-18

### Fixed
- **Server logos:** the Cfx API no longer sends `iconVersion`; logos are now taken from `vars.icon_url`
  (WebP on `cfx-server-metadata.cfx-services.net`). The legacy endpoint remains as a fallback.
- **Player list:** Cfx now returns anonymised `"Player"` placeholders. These are detected and reported as
  hidden instead of being listed; the real list is available via the opt-in direct query.

### Added
- Server banner (`vars.banner_detail`) in the detail view: loaded only when hosted by Cfx.
- "Suspended until" (`suspendedTill`) in the status section and report.

## [2.0.1] - 2026-12-18

### Fixed
- Server logos and details: requests now carry the same browser headers as servers.fivem.net, which the
  Cloudflare-protected Cfx API requires.
- Logos: PNG, JPEG, WebP and GIF are decoded; redirects to official Cfx CDNs are followed; servers without a
  logo (`iconVersion` 0) are no longer requested; rate limits are retried instead of giving up.
- Player list: when Cfx.re does not publish it, it can be read from the server's own `players.json`
  (opt-in direct query, identifiers are never read). Protected lists (`sv_playersToken`) are explained.

### Added
- Logo fallback from the server's `info.json` when direct query is enabled.
- "Copy diagnostics" in the settings menu: recent network errors to attach to bug reports.
- Private listings (`private-placeholder.cfx.re`) are recognised as "IP hidden".

## [2.0.0] - 2026-12-18

### Added
- Server logos in the list and the detail view, loaded lazily for visible rows only.
- Seven UI languages: English, Deutsch, Español, Français, Русский, Português (BR), Polski: detected from the OS.
- Localized country and language names (Unicode CLDR).
- App logo, window icon and Windows executable metadata.
- GitHub workflows for CI, dependency audit and releases.

### Changed
- Codebase restructured into `cfx`, `i18n`, `ui` and `app` modules.
- The analysis report follows the selected UI language.

## [1.1.0] - 2026-12-18

### Added
- Country flags in the list, filters and detail view; flag emoji in copied text.
- Redesigned interface with tabs, chips, player bars, status bar and keyboard shortcuts.

## [1.0.0] - 2026-12-18

### Added
- Initial release: server browser with filters, detailed Cfx analysis and one-click copy.
