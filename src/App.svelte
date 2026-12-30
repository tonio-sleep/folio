<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import TopBar from "./lib/TopBar.svelte";
  import Sidebar from "./lib/Sidebar.svelte";
  import Gallery from "./lib/Gallery.svelte";
  import DetailView from "./lib/DetailView.svelte";
  import ReaderView from "./lib/ReaderView.svelte";
  import CommandPalette from "./lib/CommandPalette.svelte";
  import SettingsSheet from "./lib/SettingsSheet.svelte";
  import DownloadsDrawer from "./lib/DownloadsDrawer.svelte";
  import ShortcutsModal from "./lib/ShortcutsModal.svelte";
  import {
    addItemBookmark,
    clearRecentSearches,
    downloadVolume,
    fetchChapterPages,
    fetchMangaVolumes,
    listLocalCbzPages,
    loadBookContent,
    loadLibrary,
    loadRecentSearches,
    loadSettings,
    openLocalFile,
    openPathInExplorer,
    persistSettings,
    pickDownloadFolder,
    removeItemBookmark,
    removeLibraryItem,
    saveReadingProgress,
    saveRecentSearch,
    searchCatalogStreaming,
    setItemCollections,
    setReadingStatus,
    subscribeDownloadProgress,
    toggleFavoriteEntry,
    triggerDownload,
  } from "./lib/backend";
  import { applyLook, DEFAULT_SETTINGS } from "./lib/prefs";
  import type {
    BookContent,
    BookFormat,
    Bookmark,
    CatalogItem,
    Chapter,
    ContentRating,
    DownloadTask,
    LibraryEntry,
    MediaKind,
    NavView,
    ReaderMode,
    ReadingStatus,
    Settings,
    SortOrder,
    SourceId,
    ViewLayout,
    VolumeGroup,
  } from "./lib/types";

  const CUSTOM_COLLECTIONS_KEY = "folio.collections.v3";

  let settings = $state<Settings>({ ...DEFAULT_SETTINGS });
  let sidebarCollapsed = $state(false);
  let activeView = $state<NavView>("discover");
  let activeCollection = $state<string | null>(null);
  let searchQuery = $state("");
  let recentSearches = $state<string[]>([]);
  let selectedKind = $state<MediaKind | null>(null);
  let selectedSources = $state<SourceId[]>([]);
  let sortOrder = $state<SortOrder>("relevance");
  let groupBySource = $state(false);
  let viewLayout = $state<ViewLayout>("grid");
  let cardScale = $state(2);

  let catalogItems = $state<CatalogItem[]>([]);
  let searchPage = $state(1);
  let hasMoreResults = $state(false);
  let loadingMore = $state(false);
  let libraryEntries = $state<LibraryEntry[]>([]);
  let customCollections = $state<string[]>(["Classics", "Manga Favorites", "Weekend Reads", "Research"]);
  let isSearching = $state(false);
  let searchProgressText = $state("");

  let selectedItem = $state<CatalogItem | null>(null);
  let volumes = $state<VolumeGroup[]>([]);
  let volumesLoading = $state(false);

  let readerItem = $state<CatalogItem | null>(null);
  let readerChapter = $state<Chapter | null>(null);
  let readerPages = $state<string[]>([]);
  let readerBookContent = $state<BookContent | null>(null);
  let readerInitialPage = $state<number | null>(null);
  let readerInitialBookChapter = $state<number | null>(null);
  let readerLoading = $state(false);

  let downloads = $state<DownloadTask[]>([]);
  let showCommandPalette = $state(false);
  let showSettings = $state(false);
  let showDownloads = $state(false);
  let showShortcuts = $state(false);
  let toastMessage = $state<string | null>(null);
  let searchInputEl = $state<HTMLInputElement | null>(null);

  let searchTimer: ReturnType<typeof setTimeout> | null = null;
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let activeSearchSeq = 0;
  let activeAbort: AbortController | null = null;
  let unlistenProgress: (() => void) | null = null;

  let libraryMap = $derived(new Map(libraryEntries.map((e) => [e.item.id, e])));
  let favoritesCount = $derived(libraryEntries.filter((e) => e.favorite).length);
  let activeDownloadsCount = $derived(downloads.filter((d) => d.status === "downloading").length);
  let flatMangaChapters = $derived(volumes.flatMap((v) => v.chapters));
  let isMatureOn = $derived(
    (settings.contentRatings ?? []).includes("erotica") ||
      (settings.contentRatings ?? []).includes("pornographic"),
  );

  let continueEntries = $derived.by(() =>
    [...libraryEntries]
      .filter((e) => e.progressPercent > 0 && e.progressPercent < 100 && e.status !== "completed")
      .sort((a, b) => (b.lastOpenedAt ?? b.addedAt).localeCompare(a.lastOpenedAt ?? a.addedAt)),
  );

  let collectionSummary = $derived.by(() => {
    const counts = new Map<string, number>();
    for (const name of customCollections) {
      counts.set(name, 0);
    }
    for (const entry of libraryEntries) {
      for (const c of entry.collections ?? []) {
        counts.set(c, (counts.get(c) ?? 0) + 1);
      }
    }
    return Array.from(counts.entries())
      .map(([name, count]) => ({ name, count }))
      .sort((a, b) => a.name.localeCompare(b.name));
  });

  let availableCollectionNames = $derived(collectionSummary.map((c) => c.name));

  let visibleItems = $derived.by(() => {
    if (activeView === "discover") return catalogItems;
    let base: CatalogItem[];
    if (activeView === "continue") {
      base = continueEntries.map((e) => e.item);
    } else if (activeView === "favorites") {
      base = libraryEntries.filter((e) => e.favorite).map((e) => e.item);
    } else if (activeView === "collection") {
      base = libraryEntries
        .filter((e) => (e.collections ?? []).includes(activeCollection ?? ""))
        .map((e) => e.item);
    } else {
      base = libraryEntries.map((e) => e.item);
    }

    const needle = searchQuery.trim().toLowerCase();
    return base.filter((item) => {
      if (selectedKind && item.kind !== selectedKind) return false;
      if (!needle) return true;
      return (
        item.title.toLowerCase().includes(needle) ||
        item.authors.some((a) => a.toLowerCase().includes(needle))
      );
    });
  });

  function showToast(msg: string) {
    toastMessage = msg;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toastMessage = null;
    }, 3400);
  }

  function persistCustomCollections(names: string[]) {
    customCollections = Array.from(new Set(names.map((n) => n.trim()).filter(Boolean)));
    try {
      localStorage.setItem(CUSTOM_COLLECTIONS_KEY, JSON.stringify(customCollections));
    } catch {
      // Ignore storage quota issues
    }
  }

  async function runSearch(page = 1, append = false) {
    activeAbort?.abort();
    const controller = new AbortController();
    activeAbort = controller;
    const seq = ++activeSearchSeq;
    const reqId = `req-${seq}`;

    if (append) {
      loadingMore = true;
    } else {
      searchPage = 1;
      isSearching = true;
      searchProgressText = searchQuery.trim() ? "Searching open catalogs…" : "";
      if (searchQuery.trim()) {
        catalogItems = [];
      }
    }

    if (searchQuery.trim().length >= 2 && page === 1) {
      recentSearches = saveRecentSearch(searchQuery);
    }

    const seen = new Set<string>(append ? catalogItems.map((i) => i.id) : []);
    const streamed: CatalogItem[] = append ? [...catalogItems] : [];

    try {
      const res = await searchCatalogStreaming(
        {
          q: searchQuery,
          kind: selectedKind,
          sources: selectedSources,
          sort: sortOrder,
          language: null,
          page,
          limit: 32,
          contentRatings: settings.contentRatings,
        },
        reqId,
        (batch) => {
          if (seq !== activeSearchSeq) return;
          for (const item of batch.items) {
            if (!seen.has(item.id)) {
              seen.add(item.id);
              streamed.push(item);
            }
          }
          if (streamed.length > 0) {
            catalogItems = [...streamed];
          }
          searchProgressText = `${batch.sourceName} ✓ (${batch.doneCount}/${batch.totalSources})`;
        },
        controller.signal,
      );

      if (seq === activeSearchSeq) {
        if (append) {
          const existingIds = new Set(catalogItems.map((i) => i.id));
          const fresh = res.items.filter((i) => !existingIds.has(i.id));
          catalogItems = [...catalogItems, ...fresh];
        } else {
          catalogItems = res.items;
        }
        searchPage = page;
        hasMoreResults = res.hasMore;
      }
    } catch (err) {
      if (seq === activeSearchSeq && !controller.signal.aborted) {
        showToast(`Search failed: ${String(err)}`);
      }
    } finally {
      if (seq === activeSearchSeq) {
        isSearching = false;
        loadingMore = false;
        searchProgressText = "";
      }
    }
  }

  function handleSearchInput(val: string) {
    searchQuery = val;
    if (activeView !== "discover") return;
    if (searchTimer) clearTimeout(searchTimer);
    searchTimer = setTimeout(() => runSearch(1, false), 220);
  }

  function triggerCatalogSearch(q: string) {
    activeView = "discover";
    selectedItem = null;
    searchQuery = q;
    runSearch(1, false);
  }

  async function openDetail(item: CatalogItem) {
    selectedItem = item;
    volumes = [];
    if (item.kind === "manga" && !item.id.startsWith("local:")) {
      volumesLoading = true;
      try {
        volumes = await fetchMangaVolumes(
          item,
          settings.mangaLang,
          settings.deduplicateChapters,
          settings.contentRatings,
        );
      } finally {
        volumesLoading = false;
      }
    }
  }

  async function reloadVolumes(
    lang = settings.mangaLang,
    dedup = settings.deduplicateChapters,
    ratings = settings.contentRatings,
  ) {
    if (!selectedItem || selectedItem.kind !== "manga" || selectedItem.id.startsWith("local:")) return;
    volumesLoading = true;
    try {
      volumes = await fetchMangaVolumes(selectedItem, lang, dedup, ratings);
    } finally {
      volumesLoading = false;
    }
  }

  async function openBookReader(item: CatalogItem, startChapter?: number | null) {
    readerItem = item;
    readerChapter = null;
    readerPages = [];
    readerBookContent = null;
    readerInitialPage = null;
    readerInitialBookChapter = startChapter ?? null;
    readerLoading = true;
    try {
      const localPath = libraryMap.get(item.id)?.localPath ?? null;
      readerBookContent = await loadBookContent(item, localPath);
      libraryEntries = await saveReadingProgress(
        item,
        Math.max(libraryMap.get(item.id)?.progressPercent ?? 0, 5),
        null,
        (startChapter ?? 0) + 1,
      );
    } finally {
      readerLoading = false;
    }
  }

  async function openLocalCbzReader(item: CatalogItem, cbzPath: string, startPage?: number | null) {
    readerItem = item;
    readerChapter = null;
    readerBookContent = null;
    readerInitialPage = startPage ?? 1;
    readerInitialBookChapter = null;
    readerLoading = true;
    try {
      readerPages = await listLocalCbzPages(cbzPath);
      libraryEntries = await saveReadingProgress(
        item,
        Math.max(libraryMap.get(item.id)?.progressPercent ?? 0, 10),
        null,
        startPage ?? 1,
      );
    } catch (err) {
      showToast(`Could not open CBZ archive: ${String(err)}`);
      readerItem = null;
    } finally {
      readerLoading = false;
    }
  }

  async function openMangaChapter(item: CatalogItem, ch: Chapter, startPage?: number | null) {
    readerItem = item;
    readerChapter = ch;
    readerBookContent = null;
    readerInitialPage = startPage ?? 1;
    readerInitialBookChapter = null;
    readerLoading = true;
    try {
      readerPages = await fetchChapterPages(item, ch, settings.dataSaver);
      libraryEntries = await saveReadingProgress(
        item,
        Math.max(libraryMap.get(item.id)?.progressPercent ?? 0, 10),
        ch.id,
        startPage ?? 1,
      );
    } finally {
      readerLoading = false;
    }
  }

  async function handleResumeEntry(entry: LibraryEntry) {
    if (entry.localPath?.toLowerCase().endsWith(".cbz")) {
      await openLocalCbzReader(entry.item, entry.localPath, entry.lastPage);
      return;
    }
    if (entry.item.kind === "manga") {
      await openDetail(entry.item);
      const targetCh =
        flatMangaChapters.find((c) => c.id === entry.lastChapterId) ?? flatMangaChapters[0];
      if (targetCh) {
        await openMangaChapter(entry.item, targetCh, entry.lastPage);
      }
    } else {
      const chIdx = entry.lastPage && entry.lastPage > 0 ? entry.lastPage - 1 : 0;
      await openBookReader(entry.item, chIdx);
    }
  }

  async function handleOpenBookmark(item: CatalogItem, bm: Bookmark) {
    if (item.kind === "manga") {
      const entry = libraryMap.get(item.id);
      if (entry?.localPath?.toLowerCase().endsWith(".cbz")) {
        await openLocalCbzReader(item, entry.localPath, bm.page);
        return;
      }
      const ch = flatMangaChapters.find((c) => c.id === bm.chapterId) ?? flatMangaChapters[0];
      if (ch) {
        await openMangaChapter(item, ch, bm.page);
      }
    } else {
      await openBookReader(item, bm.chapterIndex ?? (bm.page ? bm.page - 1 : 0));
    }
  }

  async function handleOpenLocalFile() {
    try {
      const entry = await openLocalFile();
      if (!entry) {
        showToast("Use the desktop Folio.exe app to open local EPUB, CBZ, PDF, or TXT files directly.");
        return;
      }
      libraryEntries = await loadLibrary();
      showToast(`Opened local file: ${entry.item.title}`);
      if (entry.format === "cbz" && entry.localPath) {
        await openLocalCbzReader(entry.item, entry.localPath, 1);
      } else {
        await openBookReader(entry.item, 0);
      }
    } catch (err) {
      showToast(`Could not open file: ${String(err)}`);
    }
  }

  async function handleQuickRead(item: CatalogItem, e: MouseEvent) {
    e.stopPropagation();
    const entry = libraryMap.get(item.id);
    if (entry?.localPath?.toLowerCase().endsWith(".cbz")) {
      await openLocalCbzReader(item, entry.localPath, entry.lastPage);
      return;
    }
    if (item.kind === "manga") {
      await openDetail(item);
      if (flatMangaChapters.length > 0) {
        await openMangaChapter(item, flatMangaChapters[0]);
      }
    } else {
      await openBookReader(item);
    }
  }

  async function handleDownloadFormat(
    item: CatalogItem,
    format: BookFormat,
    url: string,
    chapter?: Chapter,
  ) {
    const taskId = chapter ? `cbz:${chapter.id}` : `${item.id}:${format}`;
    const title = chapter ? `${item.title} — Ch. ${chapter.chapter ?? "?"}` : item.title;
    const task: DownloadTask = {
      id: taskId,
      itemId: item.id,
      title,
      detail: "Starting download…",
      format,
      percent: 12,
      bytesReceived: 0,
      status: "downloading",
    };
    downloads = [task, ...downloads.filter((d) => d.id !== taskId)];
    showToast(`Downloading ${title} (${format.toUpperCase()})…`);

    try {
      const outcome = await triggerDownload(
        item,
        format,
        url,
        chapter,
        settings.dataSaver,
        settings.downloadDir,
      );
      downloads = downloads.map((d) =>
        d.id === taskId
          ? {
              ...d,
              percent: 100,
              status: "completed",
              localPath: outcome.localPath,
              detail: `Saved to ${outcome.localPath}`,
            }
          : d,
      );
      libraryEntries = await loadLibrary();
      showToast(`Saved ${title}`);
    } catch (err) {
      downloads = downloads.map((d) =>
        d.id === taskId ? { ...d, status: "failed", error: String(err) } : d,
      );
      showToast(`Download error: ${String(err)}`);
    }
  }

  async function handleDownloadVolume(item: CatalogItem, vol: VolumeGroup) {
    const cleanVol = vol.label.replace(/[<>:"/\\|?*]+/g, "").trim();
    const taskId = `vol:${item.id}:${cleanVol}`;
    const title = `${item.title} — ${vol.label}`;
    const task: DownloadTask = {
      id: taskId,
      itemId: item.id,
      title,
      detail: `0 / ${vol.chapters.length} unique chapters…`,
      format: "cbz",
      percent: 8,
      bytesReceived: 0,
      status: "downloading",
    };
    downloads = [task, ...downloads.filter((d) => d.id !== taskId)];
    showToast(`Downloading ${vol.label} (${vol.chapters.length} unique chapters)…`);

    try {
      const out = await downloadVolume(
        item,
        vol,
        settings.dataSaver,
        settings.volumeDownloadMode,
        settings.downloadDir,
      );
      const summary = `${out.chaptersDownloaded} chapters saved${out.chaptersSkipped > 0 ? `, ${out.chaptersSkipped} already present` : ""}`;
      downloads = downloads.map((d) =>
        d.id === taskId
          ? {
              ...d,
              percent: 100,
              status: "completed",
              localPath: out.outputPath,
              detail: summary,
            }
          : d,
      );
      libraryEntries = await loadLibrary();
      showToast(`${vol.label} complete: ${summary}`);
    } catch (err) {
      downloads = downloads.map((d) =>
        d.id === taskId ? { ...d, status: "failed", error: String(err) } : d,
      );
      showToast(`Volume download failed: ${String(err)}`);
    }
  }

  async function handleDownloadAllVolumes(item: CatalogItem) {
    if (volumes.length === 0) return;
    showDownloads = true;
    for (const vol of volumes) {
      await handleDownloadVolume(item, vol);
    }
  }

  async function handleQuickDownload(item: CatalogItem, e: MouseEvent) {
    e.stopPropagation();
    if (item.kind === "manga") {
      await openDetail(item);
      return;
    }
    const preferred = item.formats.find((f) => f.format !== "web") ?? item.formats[0];
    if (preferred) {
      await handleDownloadFormat(item, preferred.format, preferred.url);
    }
  }

  async function handlePickFolder() {
    const chosen = await pickDownloadFolder(settings.downloadDir);
    if (chosen) {
      await updateSettings({ ...settings, downloadDir: chosen });
      showToast(`Download folder set to ${chosen}`);
    }
  }

  async function handleOpenFolder(path?: string | null) {
    try {
      await openPathInExplorer(path ?? settings.downloadDir);
    } catch (err) {
      showToast(`Could not open folder: ${String(err)}`);
    }
  }

  async function handleToggleFavorite(item: CatalogItem, e?: MouseEvent) {
    e?.stopPropagation();
    libraryEntries = await toggleFavoriteEntry(item);
    const nowFav = libraryEntries.find((en) => en.item.id === item.id)?.favorite;
    showToast(nowFav ? `Pinned “${item.title}” to Favorites` : `Removed “${item.title}” from Favorites`);
  }

  async function handleToggleMature() {
    const nextRatings: ContentRating[] = isMatureOn
      ? ["safe", "suggestive"]
      : ["safe", "suggestive", "erotica", "pornographic"];
    await updateSettings({ ...settings, contentRatings: nextRatings });
    showToast(
      isMatureOn
        ? "MangaDex filter set to Safe & Suggestive"
        : "MangaDex 18+ / Erotica titles enabled",
    );
  }

  async function updateSettings(next: Settings) {
    const prevRatings = (settings.contentRatings ?? []).join(",");
    const nextRatings = (next.contentRatings ?? []).join(",");
    settings = next;
    applyLook(next);
    await persistSettings(next);
    if (prevRatings !== nextRatings) {
      if (selectedItem && selectedItem.kind === "manga") {
        await reloadVolumes(next.mangaLang, next.deduplicateChapters, next.contentRatings);
      } else if (searchQuery.trim()) {
        await runSearch(1, false);
      }
    }
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement | null)?.tagName;
    const isTyping = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      showCommandPalette = !showCommandPalette;
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
      e.preventDefault();
      handleOpenLocalFile();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key === ",") {
      e.preventDefault();
      showSettings = !showSettings;
      return;
    }
    if (isTyping || readerItem) return;

    if (e.key === "/") {
      e.preventDefault();
      searchInputEl?.focus();
    } else if (e.key === "[") {
      sidebarCollapsed = !sidebarCollapsed;
    } else if (e.key === "v" || e.key === "V") {
      viewLayout = viewLayout === "grid" ? "list" : "grid";
    } else if (e.key === "?") {
      e.preventDefault();
      showShortcuts = !showShortcuts;
    } else if (e.key === "g" || e.key === "G") {
      groupBySource = !groupBySource;
    } else if (e.key === "f" || e.key === "F") {
      activeView = activeView === "favorites" ? "discover" : "favorites";
      selectedItem = null;
    } else if (e.key === "d" || e.key === "D") {
      showDownloads = !showDownloads;
    } else if (e.key === "Escape") {
      if (showCommandPalette) showCommandPalette = false;
      else if (showSettings) showSettings = false;
      else if (showDownloads) showDownloads = false;
      else if (showShortcuts) showShortcuts = false;
      else if (selectedItem) selectedItem = null;
    }
  }

  onMount(async () => {
    settings = await loadSettings();
    applyLook(settings);
    recentSearches = loadRecentSearches();
    try {
      const savedCols = localStorage.getItem(CUSTOM_COLLECTIONS_KEY);
      if (savedCols) {
        const parsed = JSON.parse(savedCols);
        if (Array.isArray(parsed)) customCollections = parsed;
      }
    } catch {
      // ignore
    }
    libraryEntries = await loadLibrary();
    unlistenProgress = await subscribeDownloadProgress((p) => {
      downloads = downloads.map((d) =>
        d.id === p.taskId
          ? {
              ...d,
              percent: p.percent,
              bytesReceived: p.bytesReceived,
              totalBytes: p.totalBytes,
              detail: p.detail ?? d.detail,
              status: p.status === "completed" ? "completed" : "downloading",
            }
          : d,
      );
    });
    await runSearch(1, false);
  });

  onDestroy(() => {
    unlistenProgress?.();
    activeAbort?.abort();
  });
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="app-shell">
  <TopBar
    bind:searchQuery
    bind:searchInputEl
    {isSearching}
    {recentSearches}
    {sidebarCollapsed}
    {activeDownloadsCount}
    theme={settings.theme}
    onSearchInput={handleSearchInput}
    onSearchSubmit={() => runSearch(1, false)}
    onSelectQuickQuery={triggerCatalogSearch}
    onClearRecentSearches={() => (recentSearches = clearRecentSearches())}
    onGoHome={() => {
      activeView = "discover";
      selectedKind = null;
      selectedItem = null;
      if (searchQuery) {
        searchQuery = "";
        runSearch(1, false);
      }
    }}
    onToggleSidebar={() => (sidebarCollapsed = !sidebarCollapsed)}
    onOpenCommandPalette={() => (showCommandPalette = true)}
    onToggleTheme={() =>
      updateSettings({ ...settings, theme: settings.theme === "light" ? "dark" : "light" })}
    onOpenDownloads={() => (showDownloads = true)}
    onOpenSettings={() => (showSettings = true)}
    onOpenShortcuts={() => (showShortcuts = true)}
  />

  <div class="app-body">
    <Sidebar
      collapsed={sidebarCollapsed}
      {activeView}
      {selectedKind}
      {activeCollection}
      continueCount={continueEntries.length}
      libraryCount={libraryEntries.length}
      {favoritesCount}
      collections={collectionSummary}
      downloadDir={settings.downloadDir}
      onNavigate={(view, kind = null, collection = null) => {
        activeView = view;
        activeCollection = collection;
        selectedItem = null;
        if (view === "discover") {
          selectedKind = kind;
          runSearch(1, false);
        } else {
          selectedKind = null;
        }
      }}
      onCreateCollection={(name) => {
        persistCustomCollections([...customCollections, name]);
        showToast(`Created shelf “${name}”`);
      }}
      onOpenLocalFile={handleOpenLocalFile}
      onPickFolder={handlePickFolder}
      onOpenFolder={() => handleOpenFolder(settings.downloadDir)}
    />

    {#if selectedItem}
      <DetailView
        item={selectedItem}
        libraryEntry={libraryMap.get(selectedItem.id)}
        availableCollections={availableCollectionNames}
        {volumes}
        {volumesLoading}
        mangaLang={settings.mangaLang}
        deduplicateChapters={settings.deduplicateChapters}
        volumeDownloadMode={settings.volumeDownloadMode}
        downloadDir={settings.downloadDir}
        {downloads}
        onBack={() => (selectedItem = null)}
        onToggleFavorite={() => selectedItem && handleToggleFavorite(selectedItem)}
        onChangeStatus={async (st: ReadingStatus) => {
          if (!selectedItem) return;
          libraryEntries = await setReadingStatus(selectedItem, st);
          showToast(`Marked “${selectedItem.title}” as ${st.replace("-", " ")}`);
        }}
        onUpdateCollections={async (cols: string[]) => {
          if (!selectedItem) return;
          persistCustomCollections([...customCollections, ...cols]);
          libraryEntries = await setItemCollections(selectedItem, cols);
        }}
        onOpenBookmark={(bm) => selectedItem && handleOpenBookmark(selectedItem, bm)}
        onRemoveBookmark={async (bmId) => {
          if (!selectedItem) return;
          libraryEntries = await removeItemBookmark(selectedItem.id, bmId);
          showToast("Removed bookmark");
        }}
        onDownloadFormat={(format, url) => selectedItem && handleDownloadFormat(selectedItem, format, url)}
        onReadBook={() => selectedItem && openBookReader(selectedItem)}
        onReadLocalCbz={(path) => selectedItem && openLocalCbzReader(selectedItem, path, 1)}
        onReadChapter={(ch) => selectedItem && openMangaChapter(selectedItem, ch)}
        onDownloadChapterCbz={(ch) =>
          selectedItem &&
          handleDownloadFormat(selectedItem, "cbz", selectedItem.sourceUrl ?? "", ch)}
        onDownloadVolume={(vol) => selectedItem && handleDownloadVolume(selectedItem, vol)}
        onDownloadAllVolumes={() => selectedItem && handleDownloadAllVolumes(selectedItem)}
        onChangeMangaLang={async (lang) => {
          await updateSettings({ ...settings, mangaLang: lang });
          await reloadVolumes(lang, settings.deduplicateChapters);
        }}
        onToggleDeduplicate={async () => {
          const next = !settings.deduplicateChapters;
          await updateSettings({ ...settings, deduplicateChapters: next });
          await reloadVolumes(settings.mangaLang, next);
        }}
        onPickFolder={handlePickFolder}
        onOpenFolder={handleOpenFolder}
        onRemoveFromLibrary={async () => {
          if (!selectedItem) return;
          libraryEntries = await removeLibraryItem(selectedItem.id, false);
          showToast(`Removed “${selectedItem.title}” from Library`);
        }}
      />
    {:else}
      <Gallery
        items={visibleItems}
        {continueEntries}
        {libraryMap}
        {activeView}
        {activeCollection}
        {selectedKind}
        {selectedSources}
        {sortOrder}
        {groupBySource}
        {viewLayout}
        {cardScale}
        {isSearching}
        {searchQuery}
        {searchProgressText}
        hasMore={hasMoreResults}
        {loadingMore}
        {isMatureOn}
        downloadDir={settings.downloadDir}
        onSelectKind={(k) => {
          selectedKind = k;
          if (activeView === "discover") runSearch(1, false);
        }}
        onToggleSource={(s) => {
          const has = selectedSources.includes(s);
          selectedSources = has ? selectedSources.filter((x) => x !== s) : [...selectedSources, s];
          if (activeView === "discover") runSearch(1, false);
        }}
        onClearSources={() => {
          selectedSources = [];
          if (activeView === "discover") runSearch(1, false);
        }}
        onSelectSort={(s) => {
          sortOrder = s;
          if (activeView === "discover") runSearch(1, false);
        }}
        onToggleGroup={() => (groupBySource = !groupBySource)}
        onChangeLayout={(l) => (viewLayout = l)}
        onScaleChange={(v) => (cardScale = v)}
        onToggleMature={handleToggleMature}
        onLoadMore={() => runSearch(searchPage + 1, true)}
        onOpenItem={openDetail}
        onResumeEntry={handleResumeEntry}
        onToggleFavorite={handleToggleFavorite}
        onQuickDownload={handleQuickDownload}
        onQuickRead={handleQuickRead}
        onToggleFavoritesView={() => {
          activeView = activeView === "favorites" ? "discover" : "favorites";
        }}
        onPickFolder={handlePickFolder}
      />
    {/if}
  </div>

  {#if readerItem}
    <ReaderView
      item={readerItem}
      chapter={readerChapter}
      chapters={flatMangaChapters}
      mangaPages={readerPages}
      bookContent={readerBookContent}
      bookmarks={libraryMap.get(readerItem.id)?.bookmarks ?? []}
      initialPage={readerInitialPage}
      initialBookChapter={readerInitialBookChapter}
      loading={readerLoading}
      readerMode={settings.readerMode}
      readerRtl={settings.readerRtl}
      invertReaderArrows={Boolean(settings.invertReaderArrows)}
      onClose={() => (readerItem = null)}
      onSelectChapter={(ch) => readerItem && openMangaChapter(readerItem, ch, 1)}
      onChangeMode={(mode: ReaderMode) => updateSettings({ ...settings, readerMode: mode })}
      onToggleRtl={() => {
        const nextRtl = !settings.readerRtl;
        updateSettings({ ...settings, readerRtl: nextRtl });
        showToast(
          nextRtl
            ? "Right ← Left mode (Spread 2 | 1, ← Next)"
            : "Left → Right mode (Spread 1 | 2, → Next)",
        );
      }}
      onToggleInvertArrows={() => {
        const nextInv = !settings.invertReaderArrows;
        updateSettings({ ...settings, invertReaderArrows: nextInv });
        showToast(nextInv ? "Left / Right arrow controls flipped" : "Left / Right arrow controls reset to normal");
      }}
      onAddBookmark={async (label, chId, chIdx, page) => {
        if (!readerItem) return;
        libraryEntries = await addItemBookmark(readerItem, label, chId, chIdx, page);
        showToast(`Bookmarked: ${label}`);
      }}
      onRemoveBookmark={async (bmId) => {
        if (!readerItem) return;
        libraryEntries = await removeItemBookmark(readerItem.id, bmId);
      }}
      onJumpBookmark={(bm) => readerItem && handleOpenBookmark(readerItem, bm)}
      onProgressChange={async (pct, page) => {
        if (!readerItem) return;
        libraryEntries = await saveReadingProgress(readerItem, pct, readerChapter?.id ?? null, page);
      }}
    />
  {/if}

  {#if showCommandPalette}
    <CommandPalette
      {libraryEntries}
      {recentSearches}
      isDark={settings.theme !== "light"}
      isGlass={settings.design === "glass"}
      {isMatureOn}
      onSearchCatalog={triggerCatalogSearch}
      onOpenItem={(item) => {
        openDetail(item);
      }}
      onOpenLocalFile={handleOpenLocalFile}
      onPickFolder={handlePickFolder}
      onOpenDownloads={() => (showDownloads = true)}
      onOpenSettings={() => (showSettings = true)}
      onToggleTheme={() =>
        updateSettings({ ...settings, theme: settings.theme === "light" ? "dark" : "light" })}
      onToggleDesign={() =>
        updateSettings({
          ...settings,
          design: settings.design === "glass" ? "neumorphic" : "glass",
        })}
      onToggleMature={handleToggleMature}
      onClose={() => (showCommandPalette = false)}
    />
  {/if}

  {#if showSettings}
    <SettingsSheet
      {settings}
      onUpdate={updateSettings}
      onPickFolder={handlePickFolder}
      onOpenFolder={() => handleOpenFolder(settings.downloadDir)}
      onClose={() => (showSettings = false)}
    />
  {/if}

  {#if showDownloads}
    <DownloadsDrawer
      tasks={downloads}
      downloadDir={settings.downloadDir}
      onPickFolder={handlePickFolder}
      onOpenFolder={handleOpenFolder}
      onClearCompleted={() => (downloads = downloads.filter((d) => d.status !== "completed"))}
      onClose={() => (showDownloads = false)}
    />
  {/if}

  {#if showShortcuts}
    <ShortcutsModal onClose={() => (showShortcuts = false)} />
  {/if}

  {#if toastMessage}
    <div class="toast glass-pop" role="status" aria-live="polite">
      {toastMessage}
    </div>
  {/if}
</div>

<style>
  .app-body {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }

  .toast {
    position: fixed;
    left: 50%;
    bottom: 52px;
    transform: translateX(-50%);
    z-index: 80;
    padding: 9px 16px;
    border-radius: 999px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
    animation: toastIn 180ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  @keyframes toastIn {
    from { opacity: 0; transform: translate(-50%, 8px); }
    to { opacity: 1; transform: translate(-50%, 0); }
  }
</style>
