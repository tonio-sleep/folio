<div align="center">

# Folio 3.0

**A flagship book & manga lookup, Studio Reader, and local library manager. Every edition in one calm desktop window.**

![License: MIT](https://img.shields.io/badge/license-MIT-blue)
![Platform: Windows | macOS | Linux](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D6)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust-B7410E?logo=rust&logoColor=white)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
![Svelte 5](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/folio-light.webp">
  <img src="docs/images/folio-dark.webp" alt="Folio 3.0 workspace with collapsible sidebar, Continue Reading shelf, and Glass cover gallery" width="880">
</picture>

</div>

Folio searches open-access book archives, scientific preprints, and MangaDex in one distraction-free desktop workspace. Browse high-resolution covers in Grid or List mode, organize titles into custom Shelves with reading statuses and bookmarks, read manga or EPUB/CBZ/PDF files inside the built-in **Studio Reader**, and download zero-duplicate volumes directly to your chosen folder.

Built with Rust, Tauri 2, and Svelte 5, inspired by the calm, contrast-checked aesthetic of [Lumina](https://github.com/Aseloth99/lumina).

## What’s New in v3.0

- **Collapsible Glass Sidebar & Custom Collections**: Navigate Discover, Books, Manga, Papers, **Continue Reading**, Library, Favorites, and unlimited custom Shelves (`+` inline creator), plus quick **Open Local File (`Ctrl+O`)** and download folder shortcuts.
- **Spotlight Command Palette (`Ctrl+K`)**: Jump straight to any title in your library, re-run recent searches, search all open catalogs, toggle 18+ filters, switch themes, or open local files without touching the mouse.
- **Supercharged Federated Search**:
  - **Multi-source chip filtering** (combine any subset of Gutenberg, Open Library, Internet Archive, Standard Ebooks, MangaDex, arXiv, and Custom OPDS feeds).
  - **Smart cross-source relevance ranking** so exact title matches rank #1 across every provider.
  - **Direct MangaDex URL / UUID paste**: paste any `mangadex.org/title/…` link directly into the search bar.
  - **Focused Search Popover** with recent searches and quick topic/genre chips, quick **`18+` toggle pill**, **Grid / Compact List view (`V`)**, and **Load More Results** pagination.
- **Continue Reading, Reading Status & Bookmarks**: Automatic frosted-glass Continue Reading strip with progress bars and one-click Resume; assign `Unread`, `Reading`, `Plan to Read`, `On Hold`, or `Completed` statuses and pin unlimited page/chapter bookmarks (`B`).
- **Studio Reader (Manga & E-Books)**:
  - **Manga Studio**: Single / Double (with Cover Page Offset) / Seamless or Spaced Long Strip modes, `Fit Height` / `Fit Width` / `1:1 Original`, zoom `50%–240%`, background 4-page preloading, **Reading Comfort** sliders (Brightness, Contrast, Warm Night Tint), **Immersive HUD (`H`)**, **Fullscreen (`F11`)**, and **offline local `.cbz` archive playback** via `folio-img://cbz`.
  - **E-Book Studio**: Real local or streamed EPUB/HTML/TXT parser with navigable **Table of Contents**, **In-Book Full-Text Search (`Ctrl+F`)** with jump-to-match highlights, **Typography Studio (`Aa`)** (4 paper themes: Obsidian, Slate, Sepia, Paper; Serif/Sans/Mono; font size, line height, column width, text align), and estimated chapter reading time.
- **Zero-Duplicate MangaDex Volumes & Native Folder Picker**: Full paginated chapter feeds grouped by volume, canonical deduplication across scanlation groups and 0-page external links, 6-way concurrent downloads, one-click **Download Volume** (per-chapter `.cbz` folder or merged single-volume `.cbz`), and **Open in Explorer**.
- **Two Designs, Ten WCAG AA Accents**: Frosted Glass and Neumorphic designs in System, Dark, or Light mode, verified by automated contrast tests.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio-detail-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/folio-detail-light.webp">
  <img src="docs/images/folio-detail-dark.webp" alt="Title details with reading status, custom shelves, saved bookmarks, and deduplicated MangaDex volumes" width="880">
</picture>
</div>

## Sources & Formats

All built-in providers use official public or open-access APIs with zero API keys required.

| Source | Category | Formats & Capabilities |
|---|---|---|
| **Project Gutenberg** (Gutendex) | Books | `EPUB`, `Kindle`, `HTML`, `TXT`, cover art, 70,000+ public-domain editions |
| **Open Library** | Books | ISBN & edition lookup, ratings, cover art, open-access Internet Archive links |
| **Internet Archive** | Books | Public-domain digitized texts in `EPUB`, `PDF`, and `TXT` |
| **Standard Ebooks** | Books | Finely typeset public-domain `EPUB` catalog via OPDS |
| **MangaDex** (v5 API) | Manga | Direct URL/title lookup, configurable content rating filter (`Safe`–`18+`), cover art, deduplicated volumes, `CBZ` packager |
| **arXiv** | Papers | Open-access scientific papers & monographs with direct `PDF` downloads |
| **Custom OPDS** | Books & Comics | Plug in any OPDS 1.2 Atom catalog (Calibre, Kavita, Komga, Feedbooks, etc.) |
| **Local Disk (`Ctrl+O`)** | Offline | Open local `.epub`, `.cbz`, `.pdf`, `.txt`, and `.html` files straight into Studio Reader |

<div align="center">
<img src="docs/images/folio-reader-dark.webp" alt="Folio Studio Reader with Reading Comfort popover, Fit modes, Bookmarks, and floating filmstrip dock" width="880">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio-neumorphic-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/folio-neumorphic-light.webp">
  <img src="docs/images/folio-neumorphic-dark.webp" alt="Folio 3.0 in Neumorphic design" width="880">
</picture>
</div>

## Keyboard Shortcuts

Press `?` anywhere in Folio to open the full shortcut reference.

| Keys | Action |
|---|---|
| `Ctrl+K` | Open Spotlight Command Palette |
| `/` | Focus global search bar & quick topics |
| `Ctrl+O` | Open local EPUB, CBZ, PDF, or TXT file |
| `[` | Toggle collapsible Sidebar (or previous chapter in Reader) |
| `V` | Switch Grid / Compact List gallery view |
| `G` | Toggle grouping by source in the gallery |
| `F` | Toggle Favorites shelf |
| `D` | Open Downloads drawer |
| `Ctrl+,` | Open Settings |
| `←` `→`, `Space` | Previous / next page or chapter in Studio Reader |
| `[` `]` | Previous / next chapter in Studio Reader |
| `H` | Toggle Immersive HUD (hide reader toolbars) |
| `B` | Pin a bookmark at the current page or chapter |
| `Ctrl+F` | Full-text search inside e-book |
| `+` `-` `0` | Zoom in, zoom out, reset fit |
| `F11` | Toggle fullscreen reading mode |
| `Esc` | Close popover/modal, exit reader, or return to gallery |

## Command Line (for scripts and AI)

`folio --cli <command> [options]` runs headless without opening a window and emits structured JSON Lines on stdout.

| Command | What it does |
|---|---|
| `search <query> [--kind book\|manga\|paper] [--limit N]` | Federated lookup across all enabled open sources and custom OPDS feeds |
| `chapters <mangadex-id> [lang]` | Lists deduplicated MangaDex chapters, volumes, scanlation groups, and page counts |
| `library` | Outputs all locally saved books, statuses, collections, bookmarks, SHA-256 hashes, and reading progress |
| `sources` | Lists registered built-in catalog providers |
| `help` / `version` | Prints command schema or version as JSON |

```bash
folio --cli search "frankenstein" --kind book --limit 5 | jq '.result.items[].title'
```

## Installation

**Windows (10 / 11 x64).** Download **`Folio.exe`** (portable, no installer needed) or the Windows setup installer from [GitHub Releases](https://github.com/tonio-sleep/folio/releases/latest). It uses the built-in Microsoft Edge WebView2 Runtime already included in Windows 10 and 11.

## Building from Source

Requirements: [Rust](https://rustup.rs) (edition 2024) and [Node.js](https://nodejs.org) 22 or newer. On Linux, Tauri 2 also requires the standard WebKitGTK development headers.

```bash
git clone https://github.com/tonio-sleep/folio.git
cd folio
npm ci
```

**Browser preview mode** (runs the full Svelte 5 interface with a built-in dev proxy for live APIs and instant curated fallback):

```bash
npm run dev
```

**Native desktop app** (Tauri 2 + Rust backend):

```bash
npm run tauri dev
# or build a release binary:
npm run tauri build
```

**Tests & type-checking:**

```bash
cargo test -p fl-core -p fl-sources -p fl-library
npm run check
npm test
npm run build
```

## Architecture

| Folder | What is in it |
|---|---|
| `crates/fl-core` | Shared domain models, smart relevance ranking, MangaDex URL extraction, chapter deduplication, reading-progress math |
| `crates/fl-sources` | Async providers for Gutendex, Open Library, Internet Archive, Standard Ebooks, arXiv, MangaDex, generic OPDS 1.2, and EPUB/CBZ readers |
| `crates/fl-library` | Local JSON library store (statuses, collections, bookmarks), streaming downloader with SHA-256 checksums, and zero-duplicate `.cbz` volume archiver |
| `src-tauri` | Cross-platform Tauri 2 desktop shell, `folio-img://` cover & local CBZ protocol, native file/folder pickers, IPC commands, and headless `--cli` mode |
| `src` | Svelte 5 + TypeScript v3 workspace with Glass & Neumorphic themes, collapsible Sidebar, Command Palette, Grid/List Gallery, Detail View, and Studio Reader |
| `tests` | Node test suite verifying WCAG AA contrast across all ten accent palettes |

## License

[MIT](LICENSE)
