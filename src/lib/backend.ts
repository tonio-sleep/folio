/**
 * Unified backend bridge for Folio v3.0.0.
 * - Tauri 2 desktop: native streaming search events, direct MangaDex URL/UUID lookup,
 *   smart relevance ranking, paginated zero-duplicate MangaDex volumes, 6-way concurrent
 *   CBZ & volume downloads, offline local CBZ/EPUB/HTML/TXT reader, collections & bookmarks.
 * - Browser preview: progressive live search with dev proxy, multi-page pagination,
 *   volume grouping & deduplication, and instant curated fallback.
 */
import type {
  BookContent,
  BookFormat,
  Bookmark,
  CatalogItem,
  Chapter,
  ChapterPages,
  DownloadProgressPayload,
  LibraryEntry,
  ReadingStatus,
  SearchBatchEvent,
  SearchQuery,
  SearchResult,
  Settings,
  SourceId,
  VolumeDownloadMode,
  VolumeDownloadOutcome,
  VolumeGroup,
} from "./types";
import { DEFAULT_SETTINGS, sourceLabel } from "./prefs";
import {
  CURATED_CATALOG,
  fallbackBookContent,
  fallbackChaptersFor,
  generateDemoMangaPages,
} from "./catalogFallback";

const STORAGE_LIBRARY_KEY = "folio.library.v3";
const STORAGE_SETTINGS_KEY = "folio.settings.v2";
const STORAGE_RECENT_SEARCHES_KEY = "folio.recentSearches.v3";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const mod = await import("@tauri-apps/api/core");
  return mod.invoke<T>(cmd, args);
}

export async function subscribeDownloadProgress(
  handler: (payload: DownloadProgressPayload) => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const mod = await import("@tauri-apps/api/event");
  return mod.listen<DownloadProgressPayload>("download-progress", (e) => handler(e.payload));
}

function readStorage<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

function writeStorage(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Ignore storage quota issues
  }
}

export function loadRecentSearches(): string[] {
  return readStorage<string[]>(STORAGE_RECENT_SEARCHES_KEY, []);
}

export function saveRecentSearch(query: string): string[] {
  const trimmed = query.trim();
  if (trimmed.length < 2) return loadRecentSearches();
  const prev = loadRecentSearches().filter((s) => s.toLowerCase() !== trimmed.toLowerCase());
  const next = [trimmed, ...prev].slice(0, 8);
  writeStorage(STORAGE_RECENT_SEARCHES_KEY, next);
  return next;
}

export function clearRecentSearches(): string[] {
  writeStorage(STORAGE_RECENT_SEARCHES_KEY, []);
  return [];
}

/**
 * Extracts a MangaDex UUID from a bare UUID or a pasted mangadex.org/title/<uuid> URL.
 */
export function extractMangaDexUuid(input: string): string | null {
  const m = input
    .trim()
    .match(/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/i);
  return m ? m[0].toLowerCase() : null;
}

/**
 * Client-side mirror of fl-core::relevance_score for smart cross-source ranking.
 */
export function relevanceScore(item: CatalogItem, rawQuery: string): number {
  const q = rawQuery.trim().toLowerCase();
  if (!q) return 0;
  const title = item.title.trim().toLowerCase();
  const authors = item.authors.join(" ").toLowerCase();
  let score = 0;

  if (title === q) score += 10_000;
  else if (title.startsWith(q)) score += 6_000;
  else if (title.includes(q)) score += 3_500;

  const tokens = q.split(/\s+/).filter((t) => t.length >= 2);
  if (tokens.length > 0) {
    let matched = 0;
    for (const tok of tokens) {
      if (title.includes(tok)) {
        matched += 1;
        score += 900;
      } else if (authors.includes(tok)) {
        matched += 1;
        score += 450;
      }
    }
    if (matched === tokens.length) score += 1_500;
  }

  if (item.coverUrl?.trim()) score += 400;
  if (item.formats.some((f) => f.format !== "web")) score += 250;
  score += Math.min(Math.floor((item.downloads ?? 0) / 500), 500);
  return score;
}

export async function loadSettings(): Promise<Settings> {
  if (isTauriRuntime()) {
    try {
      const loaded = await tauriInvoke<Partial<Settings>>("get_settings");
      return { ...DEFAULT_SETTINGS, ...loaded };
    } catch {
      return { ...DEFAULT_SETTINGS };
    }
  }
  return { ...DEFAULT_SETTINGS, ...readStorage<Partial<Settings>>(STORAGE_SETTINGS_KEY, {}) };
}

export async function persistSettings(settings: Settings): Promise<void> {
  if (isTauriRuntime()) {
    await tauriInvoke("save_settings", { settings });
    return;
  }
  writeStorage(STORAGE_SETTINGS_KEY, settings);
}

export async function pickDownloadFolder(currentDir: string): Promise<string | null> {
  if (isTauriRuntime()) {
    return tauriInvoke<string | null>("pick_download_folder");
  }
  const entered = window.prompt("Enter download folder path:", currentDir);
  if (!entered || !entered.trim()) return null;
  const current = await loadSettings();
  await persistSettings({ ...current, downloadDir: entered.trim() });
  return entered.trim();
}

export async function openPathInExplorer(path?: string | null): Promise<void> {
  if (isTauriRuntime()) {
    await tauriInvoke("open_path_in_explorer", { path: path ?? null });
  }
}

export async function openLocalFile(): Promise<LibraryEntry | null> {
  if (isTauriRuntime()) {
    return tauriInvoke<LibraryEntry | null>("open_local_file");
  }
  return null;
}

export async function listLocalCbzPages(cbzPath: string): Promise<string[]> {
  if (isTauriRuntime()) {
    return tauriInvoke<string[]>("list_cbz_pages", { cbzPath });
  }
  return generateDemoMangaPages(cbzPath.split(/[\\/]/).pop() || "Local CBZ", "1", 10);
}

export async function loadLibrary(): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    return tauriInvoke<LibraryEntry[]>("list_library");
  }
  const existing = readStorage<LibraryEntry[] | null>(STORAGE_LIBRARY_KEY, null);
  if (existing) return existing;

  const seeded: LibraryEntry[] = [
    {
      item: CURATED_CATALOG[0],
      localPath: "~/Downloads/Folio/Manga/Sousou no Frieren/Volume 1",
      format: "cbz",
      fileSize: 48_250_000,
      addedAt: new Date(Date.now() - 86400_000 * 1).toISOString(),
      lastOpenedAt: new Date(Date.now() - 3600_000 * 1).toISOString(),
      progressPercent: 68,
      lastChapterId: "demo-ch-frieren-1",
      lastPage: 12,
      favorite: true,
      status: "reading",
      collections: ["Manga Favorites", "Weekend Reads"],
      bookmarks: [
        {
          id: "bm-frieren-1",
          label: "Ch. 1 · Page 12 — Meteor shower farewell",
          chapterId: "demo-ch-frieren-1",
          page: 12,
          createdAt: new Date(Date.now() - 3600_000 * 2).toISOString(),
        },
      ],
    },
    {
      item: CURATED_CATALOG[1],
      localPath: "~/Downloads/Folio/Books/Frankenstein.epub",
      format: "epub",
      fileSize: 842_120,
      addedAt: new Date(Date.now() - 86400_000 * 3).toISOString(),
      lastOpenedAt: new Date(Date.now() - 3600_000 * 5).toISOString(),
      progressPercent: 34,
      lastPage: 2,
      favorite: true,
      status: "reading",
      collections: ["Classics"],
      bookmarks: [
        {
          id: "bm-frank-1",
          label: "Letter II — Arctic expedition",
          chapterIndex: 1,
          page: 2,
          createdAt: new Date(Date.now() - 3600_000 * 6).toISOString(),
        },
      ],
    },
    {
      item: CURATED_CATALOG[14],
      localPath: "~/Downloads/Folio/Papers/Attention Is All You Need.pdf",
      format: "pdf",
      fileSize: 2_215_400,
      addedAt: new Date(Date.now() - 86400_000 * 5).toISOString(),
      lastOpenedAt: new Date(Date.now() - 86400_000 * 1).toISOString(),
      progressPercent: 15,
      lastPage: 3,
      favorite: false,
      status: "plan-to-read",
      collections: ["Research"],
      bookmarks: [],
    },
  ];
  writeStorage(STORAGE_LIBRARY_KEY, seeded);
  return seeded;
}

export async function toggleFavoriteEntry(item: CatalogItem): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    await tauriInvoke("toggle_favorite", { item });
    return loadLibrary();
  }
  const entries = await loadLibrary();
  const idx = entries.findIndex((e) => e.item.id === item.id);
  if (idx >= 0) {
    entries[idx] = { ...entries[idx], favorite: !entries[idx].favorite };
  } else {
    entries.unshift({
      item,
      addedAt: new Date().toISOString(),
      progressPercent: 0,
      favorite: true,
      status: "unread",
      collections: [],
      bookmarks: [],
    });
  }
  writeStorage(STORAGE_LIBRARY_KEY, entries);
  return entries;
}

export async function setReadingStatus(
  item: CatalogItem,
  status: ReadingStatus,
): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    await tauriInvoke("set_reading_status", { item, status });
    return loadLibrary();
  }
  const entries = await loadLibrary();
  const idx = entries.findIndex((e) => e.item.id === item.id);
  if (idx >= 0) {
    entries[idx] = {
      ...entries[idx],
      status,
      progressPercent: status === "completed" ? 100 : entries[idx].progressPercent,
    };
  } else {
    entries.unshift({
      item,
      addedAt: new Date().toISOString(),
      progressPercent: status === "completed" ? 100 : 0,
      favorite: false,
      status,
      collections: [],
      bookmarks: [],
    });
  }
  writeStorage(STORAGE_LIBRARY_KEY, entries);
  return entries;
}

export async function setItemCollections(
  item: CatalogItem,
  collections: string[],
): Promise<LibraryEntry[]> {
  const cleaned = Array.from(new Set(collections.map((c) => c.trim()).filter(Boolean)));
  if (isTauriRuntime()) {
    await tauriInvoke("set_collections", { item, collections: cleaned });
    return loadLibrary();
  }
  const entries = await loadLibrary();
  const idx = entries.findIndex((e) => e.item.id === item.id);
  if (idx >= 0) {
    entries[idx] = { ...entries[idx], collections: cleaned };
  } else {
    entries.unshift({
      item,
      addedAt: new Date().toISOString(),
      progressPercent: 0,
      favorite: false,
      status: "unread",
      collections: cleaned,
      bookmarks: [],
    });
  }
  writeStorage(STORAGE_LIBRARY_KEY, entries);
  return entries;
}

export async function addItemBookmark(
  item: CatalogItem,
  label: string,
  chapterId?: string | null,
  chapterIndex?: number | null,
  page?: number | null,
): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    await tauriInvoke("add_bookmark", {
      item,
      label,
      chapterId: chapterId ?? null,
      chapterIndex: chapterIndex ?? null,
      page: page ?? null,
    });
    return loadLibrary();
  }
  const entries = await loadLibrary();
  const idx = entries.findIndex((e) => e.item.id === item.id);
  const bm: Bookmark = {
    id: `bm-${Date.now().toString(36)}`,
    label,
    chapterId: chapterId ?? null,
    chapterIndex: chapterIndex ?? null,
    page: page ?? null,
    createdAt: new Date().toISOString(),
  };
  if (idx >= 0) {
    const prev = entries[idx].bookmarks ?? [];
    entries[idx] = { ...entries[idx], bookmarks: [bm, ...prev] };
  } else {
    entries.unshift({
      item,
      addedAt: new Date().toISOString(),
      lastOpenedAt: new Date().toISOString(),
      progressPercent: 0,
      favorite: false,
      status: "reading",
      collections: [],
      bookmarks: [bm],
    });
  }
  writeStorage(STORAGE_LIBRARY_KEY, entries);
  return entries;
}

export async function removeItemBookmark(
  itemId: string,
  bookmarkId: string,
): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    await tauriInvoke("remove_bookmark", { itemId, bookmarkId });
    return loadLibrary();
  }
  const entries = await loadLibrary();
  const idx = entries.findIndex((e) => e.item.id === itemId);
  if (idx >= 0) {
    entries[idx] = {
      ...entries[idx],
      bookmarks: (entries[idx].bookmarks ?? []).filter((b) => b.id !== bookmarkId),
    };
    writeStorage(STORAGE_LIBRARY_KEY, entries);
  }
  return entries;
}

export async function saveReadingProgress(
  item: CatalogItem,
  progressPercent: number,
  lastChapterId?: string | null,
  lastPage?: number | null,
): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    await tauriInvoke("save_progress", {
      item,
      progressPercent,
      lastChapterId: lastChapterId ?? null,
      lastPage: lastPage ?? null,
    });
    return loadLibrary();
  }
  const entries = await loadLibrary();
  const idx = entries.findIndex((e) => e.item.id === item.id);
  const now = new Date().toISOString();
  const derivedStatus: ReadingStatus =
    progressPercent >= 98 ? "completed" : progressPercent > 0 ? "reading" : "unread";
  if (idx >= 0) {
    entries[idx] = {
      ...entries[idx],
      progressPercent,
      lastChapterId: lastChapterId ?? entries[idx].lastChapterId,
      lastPage: lastPage ?? entries[idx].lastPage,
      lastOpenedAt: now,
      status:
        progressPercent >= 98
          ? "completed"
          : entries[idx].status === "unread" || !entries[idx].status
            ? derivedStatus
            : entries[idx].status,
    };
  } else {
    entries.unshift({
      item,
      addedAt: now,
      lastOpenedAt: now,
      progressPercent,
      lastChapterId: lastChapterId ?? null,
      lastPage: lastPage ?? null,
      favorite: false,
      status: derivedStatus,
      collections: [],
      bookmarks: [],
    });
  }
  writeStorage(STORAGE_LIBRARY_KEY, entries);
  return entries;
}

export async function removeLibraryItem(itemId: string, deleteFile = false): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    await tauriInvoke("remove_library_item", { itemId, deleteFile });
    return loadLibrary();
  }
  const entries = (await loadLibrary()).filter((e) => e.item.id !== itemId);
  writeStorage(STORAGE_LIBRARY_KEY, entries);
  return entries;
}

function normalizeNumKey(raw?: string | null): string | null {
  const s = (raw ?? "").trim();
  if (!s) return null;
  const n = Number(s);
  if (Number.isFinite(n)) {
    return Math.abs(n - Math.round(n)) < 1e-6 ? String(Math.round(n)) : String(n);
  }
  return s.toLowerCase();
}

export function deduplicateChapters(chapters: Chapter[]): Chapter[] {
  const buckets = new Map<string, Chapter[]>();
  for (const raw of chapters) {
    const ch: Chapter = {
      ...raw,
      isExternal: Boolean(raw.externalUrl && raw.pages === 0),
    };
    const numKey = normalizeNumKey(ch.chapter);
    const key = numKey
      ? `${ch.language.toLowerCase()}:ch:${numKey}`
      : `${ch.language.toLowerCase()}:oneshot:${normalizeNumKey(ch.volume) ?? "none"}:${(ch.title || ch.id).toLowerCase()}`;
    const arr = buckets.get(key) ?? [];
    arr.push(ch);
    buckets.set(key, arr);
  }

  const score = (c: Chapter): number => {
    let s = 0;
    if (c.pages > 0 && !c.externalUrl) s += 1_000_000;
    s += Math.min(c.pages, 500) * 100;
    if (c.volume?.trim()) s += 50;
    if (c.scanlationGroup) s += 20;
    if (c.title?.trim()) s += 10;
    return s;
  };

  const out: Chapter[] = [];
  for (const group of buckets.values()) {
    const knownVol = group.find((c) => c.volume?.trim())?.volume ?? null;
    const knownTitle = group.find((c) => c.title?.trim())?.title ?? null;
    group.sort((a, b) => score(b) - score(a));
    const best = { ...group[0] };
    if (!best.volume?.trim() && knownVol) best.volume = knownVol;
    if (!best.title?.trim() && knownTitle) best.title = knownTitle;
    best.altCount = Math.max(0, group.length - 1);
    out.push(best);
  }

  out.sort((a, b) => (Number(a.chapter ?? 99999) || 0) - (Number(b.chapter ?? 99999) || 0));
  return out;
}

export function groupChaptersByVolume(chapters: Chapter[], deduplicate = true): VolumeGroup[] {
  const list = deduplicate ? deduplicateChapters(chapters) : [...chapters];
  const byVol = new Map<string, Chapter[]>();

  for (const ch of list) {
    const volKey = normalizeNumKey(ch.volume) ?? "Unassigned";
    const arr = byVol.get(volKey) ?? [];
    arr.push(ch);
    byVol.set(volKey, arr);
  }

  const groups: VolumeGroup[] = [];
  for (const [volKey, chs] of byVol.entries()) {
    chs.sort((a, b) => {
      const na = Number(a.chapter);
      const nb = Number(b.chapter);
      if (Number.isFinite(na) && Number.isFinite(nb)) return na - nb;
      return (a.chapter ?? "").localeCompare(b.chapter ?? "");
    });
    const first = chs[0]?.chapter ?? "Oneshot";
    const last = chs[chs.length - 1]?.chapter ?? first;
    groups.push({
      volume: volKey,
      label: volKey === "Unassigned" ? "Standalone & Latest" : `Volume ${volKey}`,
      chapters: chs,
      totalPages: chs.reduce((sum, c) => sum + (c.pages || 0), 0),
      chapterRange: first === last ? `Ch. ${first}` : `Ch. ${first} – ${last}`,
    });
  }

  groups.sort((a, b) => {
    if (a.volume === "Unassigned" && b.volume !== "Unassigned") return 1;
    if (b.volume === "Unassigned" && a.volume !== "Unassigned") return -1;
    const na = Number(a.volume);
    const nb = Number(b.volume);
    if (Number.isFinite(na) && Number.isFinite(nb)) return na - nb;
    return a.volume.localeCompare(b.volume);
  });

  return groups;
}

async function fetchJsonWithTimeout(url: string, timeoutMs = 6500, signal?: AbortSignal): Promise<any> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  const onAbort = () => controller.abort();
  signal?.addEventListener("abort", onAbort, { once: true });
  try {
    const res = await fetch(url, { signal: controller.signal });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return await res.json();
  } finally {
    clearTimeout(timer);
    signal?.removeEventListener("abort", onAbort);
  }
}

async function browserSearchGutenberg(
  q: string,
  limit: number,
  page = 1,
  signal?: AbortSignal,
): Promise<CatalogItem[]> {
  const url = `https://gutendex.com/books/?search=${encodeURIComponent(q)}&page=${page}`;
  const data = await fetchJsonWithTimeout(url, 6500, signal);
  return (data.results ?? []).slice(0, limit).map((b: any): CatalogItem => {
    const formats = [];
    const fmtMap = b.formats ?? {};
    if (fmtMap["application/epub+zip"]) {
      formats.push({ format: "epub" as const, label: "EPUB", url: fmtMap["application/epub+zip"] });
    }
    if (fmtMap["application/x-mobipocket-ebook"]) {
      formats.push({ format: "mobi" as const, label: "Kindle", url: fmtMap["application/x-mobipocket-ebook"] });
    }
    const htmlKey = Object.keys(fmtMap).find((k) => k.startsWith("text/html") && !fmtMap[k].endsWith(".zip"));
    if (htmlKey) formats.push({ format: "html" as const, label: "HTML", url: fmtMap[htmlKey] });
    const txtKey = Object.keys(fmtMap).find((k) => k.startsWith("text/plain") && !fmtMap[k].endsWith(".zip"));
    if (txtKey) formats.push({ format: "txt" as const, label: "Plain Text", url: fmtMap[txtKey] });

    return {
      id: `gutenberg:${b.id}`,
      source: "gutenberg",
      kind: "book",
      title: b.title,
      authors: (b.authors ?? []).map((a: any) =>
        a.name.includes(",") ? a.name.split(",").reverse().map((s: string) => s.trim()).join(" ") : a.name,
      ),
      year: b.authors?.[0]?.death_year ?? b.authors?.[0]?.birth_year ?? null,
      language: b.languages?.[0] ?? "en",
      description: b.summaries?.[0] ?? `Public-domain edition from Project Gutenberg.`,
      coverUrl: fmtMap["image/jpeg"] ?? `https://www.gutenberg.org/cache/epub/${b.id}/pg${b.id}.cover.medium.jpg`,
      sourceUrl: `https://www.gutenberg.org/ebooks/${b.id}`,
      tags: [...(b.bookshelves ?? []), ...(b.subjects ?? [])]
        .map((s: string) => s.replace(/^Browsing:\s*/i, ""))
        .slice(0, 5),
      downloads: b.download_count ?? 0,
      status: "Public Domain",
      formats,
    };
  });
}

async function browserSearchOpenLibrary(
  q: string,
  limit: number,
  page = 1,
  signal?: AbortSignal,
): Promise<CatalogItem[]> {
  const url = `https://openlibrary.org/search.json?q=${encodeURIComponent(q || "classic")}&limit=${limit}&page=${page}&fields=key,title,author_name,first_publish_year,cover_i,cover_edition_key,ia,public_scan_b,language,subject,isbn,ratings_average,edition_count`;
  const data = await fetchJsonWithTimeout(url, 6500, signal);
  return (data.docs ?? []).map((d: any): CatalogItem => {
    const workId = String(d.key ?? "").replace(/^\/works\//, "");
    const formats = [];
    if (d.public_scan_b && d.ia?.[0]) {
      const ia = d.ia[0];
      formats.push({ format: "epub" as const, label: "EPUB", url: `https://archive.org/download/${ia}/${ia}.epub` });
      formats.push({ format: "pdf" as const, label: "PDF", url: `https://archive.org/download/${ia}/${ia}.pdf` });
    }
    formats.push({ format: "web" as const, label: "Open Library", url: `https://openlibrary.org${d.key}` });
    const coverUrl = d.cover_i
      ? `https://covers.openlibrary.org/b/id/${d.cover_i}-L.jpg?default=false`
      : d.cover_edition_key
        ? `https://covers.openlibrary.org/b/olid/${d.cover_edition_key}-L.jpg?default=false`
        : d.isbn?.[0]
          ? `https://covers.openlibrary.org/b/isbn/${d.isbn[0]}-L.jpg?default=false`
          : d.ia?.[0]
            ? `https://archive.org/services/img/${d.ia[0]}`
            : null;
    return {
      id: `openlibrary:${workId}`,
      source: "open-library",
      kind: "book",
      title: d.title,
      authors: d.author_name ?? [],
      year: d.first_publish_year ?? null,
      language: d.language?.[0] ?? "en",
      coverUrl,
      sourceUrl: `https://openlibrary.org${d.key}`,
      tags: (d.subject ?? []).slice(0, 5),
      rating: d.ratings_average ? Math.round(d.ratings_average * 10) / 10 : null,
      downloads: d.edition_count ?? null,
      status: d.public_scan_b ? "Open Access" : "Catalog Record",
      isbn: d.isbn?.[0] ?? null,
      formats,
    };
  });
}

function buildRatingParams(ratings?: string[]): string {
  const list = ratings && ratings.length > 0 ? ratings : ["safe", "suggestive"];
  return list.map((r) => `contentRating[]=${encodeURIComponent(r)}`).join("&");
}

function mapMangaDexEntry(m: any): CatalogItem {
  const attr = m.attributes ?? {};
  const title = attr.title?.en ?? attr.title?.["ja-ro"] ?? Object.values(attr.title ?? {})[0] ?? "Untitled Manga";
  const desc = attr.description?.en ?? Object.values(attr.description ?? {})[0] ?? null;
  const authors = (m.relationships ?? [])
    .filter((r: any) => r.type === "author" && r.attributes?.name)
    .map((r: any) => r.attributes.name);
  const coverRel = (m.relationships ?? []).find((r: any) => r.type === "cover_art");
  const coverFile = coverRel?.attributes?.fileName;
  const coverUrl = coverFile
    ? `https://uploads.mangadex.org/covers/${m.id}/${coverFile}.512.jpg`
    : null;
  const tags = (attr.tags ?? [])
    .map((t: any) => t.attributes?.name?.en)
    .filter(Boolean)
    .slice(0, 5);
  const sourceUrl = `https://mangadex.org/title/${m.id}`;
  return {
    id: `mangadex:${m.id}`,
    source: "manga-dex",
    kind: "manga",
    title,
    authors,
    year: attr.year ?? null,
    language: attr.originalLanguage ?? "ja",
    description: desc,
    coverUrl,
    sourceUrl,
    tags,
    status: attr.status ? attr.status.charAt(0).toUpperCase() + attr.status.slice(1) : "Ongoing",
    formats: [
      { format: "cbz", label: "Save Chapter CBZ", url: sourceUrl },
      { format: "web", label: "MangaDex", url: sourceUrl },
    ],
  };
}

async function browserSearchMangaDex(
  q: string,
  limit: number,
  page = 1,
  ratings?: string[],
  signal?: AbortSignal,
): Promise<CatalogItem[]> {
  const directUuid = extractMangaDexUuid(q);
  if (directUuid && page === 1) {
    const target = `https://api.mangadex.org/manga/${directUuid}?includes[]=cover_art&includes[]=author`;
    const data = await fetchJsonWithTimeout(`/api/proxy?url=${encodeURIComponent(target)}`, 6500, signal);
    return data.data ? [mapMangaDexEntry(data.data)] : [];
  }

  const ratingParams = buildRatingParams(ratings);
  const orderParam = q.trim() ? "order[relevance]=desc" : "order[followedCount]=desc";
  const offset = Math.max(0, page - 1) * limit;
  const target = `https://api.mangadex.org/manga?limit=${limit}&offset=${offset}&includes[]=cover_art&includes[]=author&${ratingParams}&${orderParam}${q ? `&title=${encodeURIComponent(q)}` : ""}`;
  const data = await fetchJsonWithTimeout(`/api/proxy?url=${encodeURIComponent(target)}`, 6500, signal);
  return (data.data ?? []).map(mapMangaDexEntry);
}

function filterCurated(query: SearchQuery): CatalogItem[] {
  const needle = query.q.trim().toLowerCase();
  let items = CURATED_CATALOG.filter((item) => {
    if (query.kind && item.kind !== query.kind) return false;
    if (query.sources.length > 0 && !query.sources.includes(item.source)) return false;
    if (!needle) return true;
    return (
      item.title.toLowerCase().includes(needle) ||
      (item.subtitle ?? "").toLowerCase().includes(needle) ||
      item.authors.some((a) => a.toLowerCase().includes(needle)) ||
      item.tags.some((t) => t.toLowerCase().includes(needle)) ||
      (item.isbn ?? "").toLowerCase().includes(needle)
    );
  });

  if (query.sort === "popular") {
    items = [...items].sort((a, b) => (b.downloads ?? 0) - (a.downloads ?? 0));
  } else if (query.sort === "title-asc") {
    items = [...items].sort((a, b) => a.title.localeCompare(b.title));
  } else if (query.sort === "year-desc" || query.sort === "recent") {
    items = [...items].sort((a, b) => (b.year ?? -9999) - (a.year ?? -9999));
  } else if (needle) {
    items = [...items].sort((a, b) => relevanceScore(b, needle) - relevanceScore(a, needle));
  }
  return items;
}

/**
 * Progressive streaming search: fires `onBatch` immediately as each individual provider
 * completes so results appear in <400ms instead of blocking on the slowest archive.
 */
export async function searchCatalogStreaming(
  query: SearchQuery,
  requestId: string,
  onBatch: (batch: SearchBatchEvent) => void,
  signal?: AbortSignal,
): Promise<SearchResult> {
  if (isTauriRuntime()) {
    const mod = await import("@tauri-apps/api/event");
    const unlisten = await mod.listen<SearchBatchEvent>("search-batch", (ev) => {
      if (ev.payload.requestId === requestId) {
        onBatch(ev.payload);
      }
    });
    try {
      return await tauriInvoke<SearchResult>("search_catalog", { query, requestId });
    } finally {
      unlisten();
    }
  }

  // Instant landing showcase when query is empty
  if (!query.q.trim()) {
    const items = filterCurated(query);
    return { items, total: items.length, page: query.page, hasMore: false, warnings: [] };
  }

  const page = Math.max(1, query.page || 1);
  const directUuid = extractMangaDexUuid(query.q);
  const jobs: { source: SourceId; run: () => Promise<CatalogItem[]> }[] = [];
  const wantSource = (s: SourceId) => query.sources.length === 0 || query.sources.includes(s);

  if (directUuid) {
    jobs.push({
      source: "manga-dex",
      run: () => browserSearchMangaDex(query.q, 1, 1, query.contentRatings, signal),
    });
  } else {
    if ((!query.kind || query.kind === "book") && wantSource("gutenberg")) {
      jobs.push({ source: "gutenberg", run: () => browserSearchGutenberg(query.q, 12, page, signal) });
    }
    if ((!query.kind || query.kind === "manga") && wantSource("manga-dex")) {
      jobs.push({
        source: "manga-dex",
        run: () => browserSearchMangaDex(query.q, 12, page, query.contentRatings, signal),
      });
    }
    if ((!query.kind || query.kind === "book") && wantSource("open-library")) {
      jobs.push({ source: "open-library", run: () => browserSearchOpenLibrary(query.q, 12, page, signal) });
    }
  }

  const totalSources = jobs.length;
  let doneCount = 0;
  const collected: CatalogItem[] = [];
  const warnings: string[] = [];

  await Promise.all(
    jobs.map(async (job) => {
      try {
        const items = await job.run();
        if (signal?.aborted) return;
        doneCount += 1;
        collected.push(...items);
        onBatch({
          requestId,
          source: job.source,
          sourceName: sourceLabel(job.source),
          items,
          doneCount,
          totalSources,
          warning: null,
        });
      } catch (err) {
        if (signal?.aborted) return;
        doneCount += 1;
        const msg = `${sourceLabel(job.source)}: ${String(err)}`;
        warnings.push(msg);
        onBatch({
          requestId,
          source: job.source,
          sourceName: sourceLabel(job.source),
          items: [],
          doneCount,
          totalSources,
          warning: msg,
        });
      }
    }),
  );

  const fallbackMatches = page === 1 ? filterCurated(query) : [];
  const seen = new Set<string>();
  const merged = [...collected, ...fallbackMatches].filter((item) => {
    if (seen.has(item.id)) return false;
    seen.add(item.id);
    return true;
  });

  if (query.sort === "popular") {
    merged.sort((a, b) => (b.downloads ?? 0) - (a.downloads ?? 0));
  } else if (query.sort === "title-asc") {
    merged.sort((a, b) => a.title.localeCompare(b.title));
  } else if (query.sort === "year-desc" || query.sort === "recent") {
    merged.sort((a, b) => (b.year ?? -9999) - (a.year ?? -9999));
  } else if (query.q.trim()) {
    merged.sort((a, b) => relevanceScore(b, query.q) - relevanceScore(a, query.q));
  }

  return {
    items: merged,
    total: merged.length,
    page,
    hasMore: !directUuid && page < 5 && collected.length >= 8,
    warnings: collected.length > 0 ? [] : warnings,
  };
}

export async function fetchMangaVolumes(
  item: CatalogItem,
  language = "en",
  deduplicate = true,
  contentRatings?: string[],
): Promise<VolumeGroup[]> {
  if (isTauriRuntime()) {
    return tauriInvoke<VolumeGroup[]>("get_manga_volumes", {
      mangaId: item.id,
      language,
      deduplicate,
    });
  }

  try {
    const rawId = item.id.replace(/^mangadex:/, "");
    const langParam =
      language && language !== "all" ? `&translatedLanguage[]=${encodeURIComponent(language)}` : "";
    const ratingParams = buildRatingParams(contentRatings);
    const makeUrl = (offset: number) =>
      `/api/proxy?url=${encodeURIComponent(
        `https://api.mangadex.org/manga/${rawId}/feed?limit=100&offset=${offset}&includes[]=scanlation_group&order[volume]=asc&order[chapter]=asc&${ratingParams}${langParam}`,
      )}`;

    const first = await fetchJsonWithTimeout(makeUrl(0), 6500);
    const total = Math.min(Number(first.total ?? 0), 300);
    let rawData: any[] = [...(first.data ?? [])];

    if (total > 100) {
      const offsets: number[] = [];
      for (let off = 100; off < total; off += 100) offsets.push(off);
      const extra = await Promise.allSettled(
        offsets.map((off) => fetchJsonWithTimeout(makeUrl(off), 6500)),
      );
      for (const r of extra) {
        if (r.status === "fulfilled" && Array.isArray(r.value?.data)) {
          rawData = rawData.concat(r.value.data);
        }
      }
    }

    const chapters: Chapter[] = rawData.map((ch: any) => {
      const group =
        (ch.relationships ?? []).find((r: any) => r.type === "scanlation_group")?.attributes?.name ??
        null;
      const pages = ch.attributes?.pages ?? 0;
      const externalUrl = ch.attributes?.externalUrl ?? null;
      return {
        id: ch.id,
        mangaId: item.id,
        source: "manga-dex",
        volume: ch.attributes?.volume || null,
        chapter: ch.attributes?.chapter || null,
        title: ch.attributes?.title || null,
        language: ch.attributes?.translatedLanguage ?? "en",
        scanlationGroup: group,
        pages,
        publishedAt: ch.attributes?.publishAt ?? null,
        externalUrl,
        altCount: 0,
        isExternal: Boolean(externalUrl && pages === 0),
      };
    });

    if (chapters.length > 0) {
      return groupChaptersByVolume(chapters, deduplicate);
    }
  } catch {
    // Graceful fallback when offline
  }

  return groupChaptersByVolume(fallbackChaptersFor(item), deduplicate);
}

export async function fetchChapterPages(
  item: CatalogItem,
  chapter: Chapter,
  dataSaver = false,
): Promise<string[]> {
  if (chapter.id.startsWith("demo-ch-")) {
    return generateDemoMangaPages(item.title, chapter.chapter ?? "1", Math.max(chapter.pages, 6));
  }

  if (isTauriRuntime()) {
    const res = await tauriInvoke<ChapterPages>("get_chapter_pages", { chapterId: chapter.id });
    const list = dataSaver && res.dataSaverPages.length > 0 ? res.dataSaverPages : res.pages;
    if (list.length > 0) return list;
    return generateDemoMangaPages(item.title, chapter.chapter ?? "1");
  }

  try {
    const target = `https://api.mangadex.org/at-home/server/${chapter.id}`;
    const data = await fetchJsonWithTimeout(`/api/proxy?url=${encodeURIComponent(target)}`, 6500);
    const hash = data.chapter?.hash;
    const base = data.baseUrl;
    const files: string[] = dataSaver ? data.chapter?.dataSaver ?? [] : data.chapter?.data ?? [];
    const mode = dataSaver ? "data-saver" : "data";
    if (base && hash && files.length > 0) {
      return files.map(
        (file) => `/api/proxy?url=${encodeURIComponent(`${base}/${mode}/${hash}/${file}`)}`,
      );
    }
  } catch {
    // Fallback to clean preview plates
  }

  return generateDemoMangaPages(item.title, chapter.chapter ?? "1");
}

export async function loadBookContent(
  item: CatalogItem,
  localPath?: string | null,
): Promise<BookContent> {
  if (isTauriRuntime()) {
    try {
      return await tauriInvoke<BookContent>("load_book_content", {
        item,
        localPath: localPath ?? null,
      });
    } catch {
      return fallbackBookContent(item);
    }
  }

  const pdf = item.formats.find((f) => f.format === "pdf");
  const txt = item.formats.find((f) => f.format === "txt");
  if (pdf && item.kind === "paper") {
    return {
      title: item.title,
      authors: item.authors,
      format: "pdf",
      pdfUrl: pdf.url,
      sourceNote: "Direct Open-Access PDF",
      chapters: [
        {
          title: "Abstract",
          paragraphs: [item.description || "Open PDF view or download locally."],
        },
      ],
    };
  }

  if (txt) {
    try {
      const res = await fetch(`/api/proxy?url=${encodeURIComponent(txt.url)}`);
      if (res.ok) {
        const raw = (await res.text()).replace(/\r\n/g, "\n").slice(0, 85_000);
        const blocks = raw
          .split(/\n{2,}/)
          .map((p) => p.replace(/\s+/g, " ").trim())
          .filter(Boolean);
        if (blocks.length > 3) {
          const chapters = [];
          let curTitle = "Beginning";
          let curParas: string[] = [];
          for (const b of blocks) {
            if (b.length <= 68 && /^(CHAPTER|BOOK|PART|LETTER)\s+/i.test(b) && curParas.length) {
              chapters.push({ title: curTitle, paragraphs: curParas });
              curTitle = b;
              curParas = [];
            } else {
              curParas.push(b);
            }
          }
          if (curParas.length) chapters.push({ title: curTitle, paragraphs: curParas });
          return {
            title: item.title,
            authors: item.authors,
            format: "txt",
            pdfUrl: null,
            sourceNote: "Live Streamed Edition",
            chapters: chapters.slice(0, 60),
          };
        }
      }
    } catch {
      // Fallback below
    }
  }

  return fallbackBookContent(item);
}

export async function triggerDownload(
  item: CatalogItem,
  format: BookFormat,
  url: string,
  chapter?: Chapter,
  dataSaver = false,
  customDir?: string | null,
): Promise<{ localPath: string; fileSize: number }> {
  if (isTauriRuntime()) {
    if (format === "cbz" && chapter) {
      return tauriInvoke<{ localPath: string; fileSize: number }>("download_chapter_cbz", {
        item,
        chapter,
        dataSaver,
        customDir: customDir ?? null,
      });
    }
    return tauriInvoke<{ localPath: string; fileSize: number }>("download_item", {
      item,
      format,
      url,
      customDir: customDir ?? null,
    });
  }

  const safeName = `${item.title.replace(/[<>:"/\\|?*]+/g, "").trim() || "folio-book"}.${format}`;
  const dir = customDir || (await loadSettings()).downloadDir || "~/Downloads/Folio";
  const entries = await loadLibrary();
  const existing = entries.find((e) => e.item.id === item.id);
  const entry: LibraryEntry = {
    item,
    localPath: `${dir}/${safeName}`,
    format,
    fileSize: existing?.fileSize ?? 1_240_000,
    addedAt: existing?.addedAt ?? new Date().toISOString(),
    lastOpenedAt: existing?.lastOpenedAt ?? null,
    progressPercent: existing?.progressPercent ?? 0,
    lastChapterId: chapter?.id ?? existing?.lastChapterId ?? null,
    lastPage: existing?.lastPage ?? null,
    favorite: existing?.favorite ?? false,
    status: existing?.status ?? "unread",
    collections: existing?.collections ?? [],
    bookmarks: existing?.bookmarks ?? [],
  };
  const updated = [entry, ...entries.filter((e) => e.item.id !== item.id)];
  writeStorage(STORAGE_LIBRARY_KEY, updated);

  if (format !== "cbz" && url.startsWith("http")) {
    const a = document.createElement("a");
    a.href = `/api/proxy?url=${encodeURIComponent(url)}&download=${encodeURIComponent(safeName)}`;
    a.download = safeName;
    a.target = "_blank";
    a.rel = "noopener noreferrer";
    a.click();
  }

  return { localPath: entry.localPath ?? safeName, fileSize: entry.fileSize ?? 0 };
}

export async function downloadVolume(
  item: CatalogItem,
  volume: VolumeGroup,
  dataSaver = false,
  mode: VolumeDownloadMode = "folder",
  customDir?: string | null,
): Promise<VolumeDownloadOutcome> {
  const uniqueChapters = deduplicateChapters(volume.chapters).filter((c) => !c.isExternal);
  if (isTauriRuntime()) {
    return tauriInvoke<VolumeDownloadOutcome>("download_volume", {
      item,
      volumeLabel: volume.label,
      chapters: uniqueChapters,
      dataSaver,
      mode,
      customDir: customDir ?? null,
    });
  }

  const dir = customDir || (await loadSettings()).downloadDir || "~/Downloads/Folio";
  const safeSeries = item.title.replace(/[<>:"/\\|?*]+/g, "").trim();
  const outputPath =
    mode === "single-cbz"
      ? `${dir}/Manga/${safeSeries}/${safeSeries} - ${volume.label}.cbz`
      : `${dir}/Manga/${safeSeries}/${volume.label}`;

  const entries = await loadLibrary();
  const existing = entries.find((e) => e.item.id === item.id);
  const entry: LibraryEntry = {
    item,
    localPath: outputPath,
    format: "cbz",
    fileSize: uniqueChapters.length * 4_500_000,
    addedAt: existing?.addedAt ?? new Date().toISOString(),
    lastOpenedAt: existing?.lastOpenedAt ?? null,
    progressPercent: existing?.progressPercent ?? 0,
    lastChapterId: uniqueChapters[0]?.id ?? null,
    lastPage: 1,
    favorite: existing?.favorite ?? false,
    status: existing?.status ?? "unread",
    collections: existing?.collections ?? [],
    bookmarks: existing?.bookmarks ?? [],
  };
  writeStorage(STORAGE_LIBRARY_KEY, [entry, ...entries.filter((e) => e.item.id !== item.id)]);

  return {
    outputPath,
    chaptersDownloaded: uniqueChapters.length,
    chaptersSkipped: 0,
    totalBytes: entry.fileSize ?? 0,
  };
}
