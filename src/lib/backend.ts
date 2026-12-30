/**
 * Unified backend bridge for Folio.
 * - Inside Tauri 2 desktop: delegates directly to Rust commands (`fl-sources` & `fl-library`).
 * - Inside browser preview (`npm run dev`): queries public APIs (via Vite dev proxy when needed),
 *   falls back cleanly to `CURATED_CATALOG` if offline, and persists library state in localStorage.
 */
import type {
  BookFormat,
  CatalogItem,
  Chapter,
  ChapterPages,
  LibraryEntry,
  SearchQuery,
  SearchResult,
  Settings,
} from "./types";
import { DEFAULT_SETTINGS } from "./prefs";
import {
  CURATED_CATALOG,
  fallbackBookText,
  fallbackChaptersFor,
  generateDemoMangaPages,
} from "./catalogFallback";

const STORAGE_LIBRARY_KEY = "folio.library.v1";
const STORAGE_SETTINGS_KEY = "folio.settings.v1";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const mod = await import("@tauri-apps/api/core");
  return mod.invoke<T>(cmd, args);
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
    // Ignore storage quota issues in private browsing
  }
}

export async function loadSettings(): Promise<Settings> {
  if (isTauriRuntime()) {
    try {
      return await tauriInvoke<Settings>("get_settings");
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

export async function loadLibrary(): Promise<LibraryEntry[]> {
  if (isTauriRuntime()) {
    return tauriInvoke<LibraryEntry[]>("list_library");
  }
  const existing = readStorage<LibraryEntry[] | null>(STORAGE_LIBRARY_KEY, null);
  if (existing) return existing;

  // Seed 3 starter entries in browser preview so Library & Favorites look alive immediately
  const seeded: LibraryEntry[] = [
    {
      item: CURATED_CATALOG[0],
      localPath: "~/Downloads/Folio/Frankenstein.epub",
      format: "epub",
      fileSize: 842_120,
      addedAt: new Date(Date.now() - 86400_000 * 3).toISOString(),
      lastOpenedAt: new Date(Date.now() - 3600_000 * 5).toISOString(),
      progressPercent: 34,
      lastPage: 42,
      favorite: true,
    },
    {
      item: CURATED_CATALOG[1],
      localPath: "~/Downloads/Folio/Sousou no Frieren - Ch. 1.cbz",
      format: "cbz",
      fileSize: 14_250_000,
      addedAt: new Date(Date.now() - 86400_000 * 1).toISOString(),
      lastOpenedAt: new Date(Date.now() - 3600_000 * 2).toISOString(),
      progressPercent: 68,
      lastChapterId: "demo-ch-frieren-1",
      lastPage: 12,
      favorite: true,
    },
    {
      item: CURATED_CATALOG[7],
      localPath: "~/Downloads/Folio/Attention Is All You Need.pdf",
      format: "pdf",
      fileSize: 2_215_400,
      addedAt: new Date(Date.now() - 86400_000 * 5).toISOString(),
      lastOpenedAt: null,
      progressPercent: 15,
      lastPage: 3,
      favorite: false,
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
    });
  }
  writeStorage(STORAGE_LIBRARY_KEY, entries);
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
  if (idx >= 0) {
    entries[idx] = {
      ...entries[idx],
      progressPercent,
      lastChapterId: lastChapterId ?? entries[idx].lastChapterId,
      lastPage: lastPage ?? entries[idx].lastPage,
      lastOpenedAt: now,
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

async function fetchJsonWithTimeout(url: string, timeoutMs = 6000): Promise<any> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const res = await fetch(url, { signal: controller.signal });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return await res.json();
  } finally {
    clearTimeout(timer);
  }
}

async function browserSearchGutenberg(q: string, limit: number): Promise<CatalogItem[]> {
  const url = `https://gutendex.com/books/?search=${encodeURIComponent(q)}`;
  const data = await fetchJsonWithTimeout(url, 6500);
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

async function browserSearchOpenLibrary(q: string, limit: number): Promise<CatalogItem[]> {
  const url = `https://openlibrary.org/search.json?q=${encodeURIComponent(q || "classic")}&limit=${limit}&fields=key,title,author_name,first_publish_year,cover_i,ia,public_scan_b,language,subject,isbn,ratings_average,edition_count`;
  const data = await fetchJsonWithTimeout(url, 6500);
  return (data.docs ?? []).map((d: any): CatalogItem => {
    const workId = String(d.key ?? "").replace(/^\/works\//, "");
    const formats = [];
    if (d.public_scan_b && d.ia?.[0]) {
      const ia = d.ia[0];
      formats.push({ format: "epub" as const, label: "EPUB", url: `https://archive.org/download/${ia}/${ia}.epub` });
      formats.push({ format: "pdf" as const, label: "PDF", url: `https://archive.org/download/${ia}/${ia}.pdf` });
    }
    formats.push({ format: "web" as const, label: "Open Library", url: `https://openlibrary.org${d.key}` });
    return {
      id: `openlibrary:${workId}`,
      source: "open-library",
      kind: "book",
      title: d.title,
      authors: d.author_name ?? [],
      year: d.first_publish_year ?? null,
      language: d.language?.[0] ?? "en",
      coverUrl: d.cover_i ? `https://covers.openlibrary.org/b/id/${d.cover_i}-L.jpg` : null,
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

async function browserSearchMangaDex(q: string, limit: number): Promise<CatalogItem[]> {
  const target = `https://api.mangadex.org/manga?limit=${limit}&includes[]=cover_art&includes[]=author&contentRating[]=safe&contentRating[]=suggestive&order[followedCount]=desc${q ? `&title=${encodeURIComponent(q)}` : ""}`;
  const data = await fetchJsonWithTimeout(`/api/proxy?url=${encodeURIComponent(target)}`, 6500);
  return (data.data ?? []).map((m: any): CatalogItem => {
    const attr = m.attributes ?? {};
    const title = attr.title?.en ?? attr.title?.["ja-ro"] ?? Object.values(attr.title ?? {})[0] ?? "Untitled Manga";
    const desc = attr.description?.en ?? Object.values(attr.description ?? {})[0] ?? null;
    const authors = (m.relationships ?? [])
      .filter((r: any) => r.type === "author" && r.attributes?.name)
      .map((r: any) => r.attributes.name);
    const coverRel = (m.relationships ?? []).find((r: any) => r.type === "cover_art");
    const coverFile = coverRel?.attributes?.fileName;
    const coverUrl = coverFile
      ? `/api/proxy?url=${encodeURIComponent(`https://uploads.mangadex.org/covers/${m.id}/${coverFile}.512.jpg`)}`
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
  });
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
  }
  return items;
}

export async function searchCatalog(query: SearchQuery): Promise<SearchResult> {
  if (isTauriRuntime()) {
    return tauriInvoke<SearchResult>("search_catalog", { query });
  }

  // Instant curated showcase when landing with empty query (fast & crisp like Lumina!)
  if (!query.q.trim()) {
    const items = filterCurated(query);
    return { items, total: items.length, page: query.page, hasMore: false, warnings: [] };
  }

  // Live federated search in browser mode with curated fallback
  const tasks: Promise<CatalogItem[]>[] = [];
  const wantSource = (s: SearchQuery["sources"][number]) =>
    query.sources.length === 0 || query.sources.includes(s);

  if ((!query.kind || query.kind === "book") && wantSource("gutenberg")) {
    tasks.push(browserSearchGutenberg(query.q, 10));
  }
  if ((!query.kind || query.kind === "book") && wantSource("open-library")) {
    tasks.push(browserSearchOpenLibrary(query.q, 10));
  }
  if ((!query.kind || query.kind === "manga") && wantSource("manga-dex")) {
    tasks.push(browserSearchMangaDex(query.q, 10));
  }

  const settled = await Promise.allSettled(tasks);
  const liveItems: CatalogItem[] = [];
  const warnings: string[] = [];

  for (const res of settled) {
    if (res.status === "fulfilled") {
      liveItems.push(...res.value);
    } else {
      warnings.push(String(res.reason));
    }
  }

  const fallbackMatches = filterCurated(query);
  const seen = new Set<string>();
  const merged = [...liveItems, ...fallbackMatches].filter((item) => {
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
  }

  return {
    items: merged,
    total: merged.length,
    page: query.page,
    hasMore: false,
    warnings: liveItems.length > 0 ? [] : warnings,
  };
}

export async function fetchMangaChapters(
  item: CatalogItem,
  language = "en",
): Promise<Chapter[]> {
  if (isTauriRuntime()) {
    return tauriInvoke<Chapter[]>("get_manga_chapters", {
      mangaId: item.id,
      language,
      limit: 60,
    });
  }

  try {
    const rawId = item.id.replace(/^mangadex:/, "");
    const langParam = language && language !== "all" ? `&translatedLanguage[]=${encodeURIComponent(language)}` : "";
    const target = `https://api.mangadex.org/manga/${rawId}/feed?limit=40&includes[]=scanlation_group&order[volume]=desc&order[chapter]=desc&contentRating[]=safe&contentRating[]=suggestive${langParam}`;
    const data = await fetchJsonWithTimeout(`/api/proxy?url=${encodeURIComponent(target)}`, 6000);
    const chapters: Chapter[] = (data.data ?? []).map((ch: any) => {
      const group = (ch.relationships ?? []).find((r: any) => r.type === "scanlation_group")?.attributes?.name ?? null;
      return {
        id: ch.id,
        mangaId: item.id,
        source: "manga-dex",
        volume: ch.attributes?.volume ?? null,
        chapter: ch.attributes?.chapter ?? null,
        title: ch.attributes?.title || null,
        language: ch.attributes?.translatedLanguage ?? "en",
        scanlationGroup: group,
        pages: ch.attributes?.pages ?? 0,
        publishedAt: ch.attributes?.publishAt ?? null,
        externalUrl: ch.attributes?.externalUrl ?? null,
      };
    });
    if (chapters.length > 0) return chapters;
  } catch {
    // Graceful fallback when offline
  }

  return fallbackChaptersFor(item);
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
    return list.length > 0 ? list : generateDemoMangaPages(item.title, chapter.chapter ?? "1");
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

export async function fetchBookText(item: CatalogItem): Promise<string> {
  const txtLink = item.formats.find((f) => f.format === "txt");
  if (txtLink && isTauriRuntime()) {
    try {
      return await tauriInvoke<string>("fetch_text_preview", { url: txtLink.url });
    } catch {
      return fallbackBookText(item);
    }
  }
  if (txtLink) {
    try {
      const res = await fetch(`/api/proxy?url=${encodeURIComponent(txtLink.url)}`);
      if (res.ok) {
        const text = await res.text();
        if (text.length > 200) return text.slice(0, 60_000);
      }
    } catch {
      // Fall through to clean preview
    }
  }
  return fallbackBookText(item);
}

export async function triggerDownload(
  item: CatalogItem,
  format: BookFormat,
  url: string,
  chapter?: Chapter,
  dataSaver = false,
): Promise<{ localPath: string; fileSize: number }> {
  if (isTauriRuntime()) {
    if (format === "cbz" && chapter) {
      const out = await tauriInvoke<{ localPath: string; fileSize: number }>(
        "download_chapter_cbz",
        { item, chapter, dataSaver },
      );
      return out;
    }
    return tauriInvoke<{ localPath: string; fileSize: number }>("download_item", {
      item,
      format,
      url,
    });
  }

  // In browser mode, save to local library index and initiate browser file download
  const safeName = `${item.title.replace(/[<>:"/\\|?*]+/g, "").trim() || "folio-book"}.${format}`;
  const entries = await loadLibrary();
  const existing = entries.find((e) => e.item.id === item.id);
  const entry: LibraryEntry = {
    item,
    localPath: `~/Downloads/Folio/${safeName}`,
    format,
    fileSize: existing?.fileSize ?? 1_240_000,
    addedAt: existing?.addedAt ?? new Date().toISOString(),
    lastOpenedAt: existing?.lastOpenedAt ?? null,
    progressPercent: existing?.progressPercent ?? 0,
    lastChapterId: chapter?.id ?? existing?.lastChapterId ?? null,
    lastPage: existing?.lastPage ?? null,
    favorite: existing?.favorite ?? false,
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
