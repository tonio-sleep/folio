<div align="center">

# Folio

**A fast, calm book & manga lookup, reader, and library manager. Every edition in one clean window.**

![License: MIT](https://img.shields.io/badge/license-MIT-blue)
![Platform: Windows | macOS | Linux](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D6)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust-B7410E?logo=rust&logoColor=white)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)
![Svelte 5](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/folio-light.webp">
  <img src="docs/images/folio-dark.webp" alt="Folio cover gallery in Glass design" width="860">
</picture>

</div>

Folio searches open-access book archives, scientific preprints, and MangaDex in one distraction-free desktop interface. Browse high-resolution covers, inspect chapter feeds, read manga or ebooks inside the built-in viewer, and download verified EPUB, PDF, TXT, or CBZ archives directly to your local library.

Built with Rust, Tauri 2, and Svelte 5, following a quiet, keyboard-first design inspired by [Lumina](https://github.com/Aseloth99/lumina).

## Highlights

- **Fast progressive federated lookup** (`/`): queries Project Gutenberg, Open Library, Internet Archive, Standard Ebooks, arXiv, MangaDex, and custom OPDS catalogs concurrently with 5-minute TTL caching, live streaming batches, and shimmer loading states.
- **Disk-cached high-res covers**: routes all book and manga cover artwork through a native disk-cached `folio-img://` proxy with zero-Referer MangaDex support and automatic Open Library multi-tier fallback (`cover_i` → `olid` → `ISBN`).
- **Zero-duplicate MangaDex volumes & fast downloads**: full paginated chapter feeds grouped cleanly by volume, automatic canonical deduplication across scanlation groups and 0-page external links, 6-way concurrent page downloads, and one-click **Download Volume** (per-chapter `.cbz` folder or merged single-volume `.cbz`) plus **Download All Volumes**.
- **Native folder picker & clean library organization**: choose any download folder directly from Settings, the title sheet, or the status bar (`Books/`, `Papers/`, `Manga/<Series>/Volume X/`), and open saved items straight in Windows Explorer.
- **Real built-in EPUB, PDF & Manga reader**: parses real local or streamed EPUB/HTML/TXT books with a navigable Table of Contents, displays open-access PDFs inline, and reads manga with background 3-page preloading, Single / Double / Long Strip modes, RTL / LTR page turns, and a Lumina-style floating filmstrip dock.
- **Two designs**, Glass and Neumorphic, each in System, Dark, or Light theme, with ten WCAG AA contrast-checked accent colors.
- **A command line** for scripts and AI agents (`--cli`, JSON Lines output).

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio-detail-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/folio-detail-light.webp">
  <img src="docs/images/folio-detail-dark.webp" alt="Title details, download formats, and MangaDex chapter table" width="860">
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
| **MangaDex** (v5 API) | Manga | Catalog search, cover art, chapter feeds, built-in reader, `CBZ` chapter packager |
| **arXiv** | Papers | Open-access scientific papers & monographs with direct `PDF` downloads |
| **Custom OPDS** | Books & Comics | Plug in any OPDS 1.2 Atom catalog (Calibre, Kavita, Komga, Feedbooks, etc.) |

<div align="center">
<img src="docs/images/folio-reader-dark.webp" alt="Built-in distraction-free manga reader with floating glass filmstrip dock" width="860">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio-neumorphic-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/folio-neumorphic-light.webp">
  <img src="docs/images/folio-neumorphic-dark.webp" alt="Settings sheet in Neumorphic design with ten accent colors" width="860">
</picture>
</div>

## Keyboard Shortcuts

Press `?` anywhere in Folio to open the shortcut reference.

| Keys | Action |
|---|---|
| `/` | Focus global search bar |
| `G` | Toggle grouping by source in the gallery |
| `F` | Toggle Favorites shelf |
| `D` | Open Downloads drawer |
| `Ctrl+,` | Open Settings |
| `?` | Show keyboard shortcuts |
| `←` `→`, `Space` | Previous / next page in the reader (respects RTL/LTR) |
| `+` `-` `0` | Zoom in, zoom out, reset to 100% |
| `Esc` | Close modal, exit reader, or return to the gallery |

## Command Line (for scripts and AI)

`folio --cli <command> [options]` runs headless without opening a window and emits structured JSON Lines on stdout.

| Command | What it does |
|---|---|
| `search <query> [--kind book\|manga\|paper] [--limit N]` | Federated lookup across all enabled open sources and custom OPDS feeds |
| `chapters <mangadex-id> [lang]` | Lists MangaDex chapters, volumes, scanlation groups, and page counts |
| `library` | Outputs all locally saved books, favorites, SHA-256 hashes, and reading progress |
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

**Browser preview mode** (runs the full Svelte 5 interface in your browser with a built-in dev proxy for live APIs and instant curated fallback):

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
| `crates/fl-core` | Shared domain models, deduplication/sorting, filename sanitization, reading-progress math |
| `crates/fl-sources` | Async providers for Gutendex, Open Library, Internet Archive, Standard Ebooks, arXiv, MangaDex, and generic OPDS 1.2 |
| `crates/fl-library` | Local JSON library store, streaming downloader with SHA-256 checksums, and `.cbz` chapter archiver |
| `src-tauri` | Cross-platform Tauri 2 desktop shell, IPC commands, and headless `--cli` JSON-Lines mode |
| `src` | Svelte 5 + TypeScript interface with Glass & Neumorphic themes, cover gallery, detail view, and reader |
| `tests` | Node test suite verifying WCAG AA contrast across all ten accent palettes |

## License

[MIT](LICENSE)
