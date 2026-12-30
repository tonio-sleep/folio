<script lang="ts">
  import { onMount } from "svelte";
  import TopBar from "./lib/TopBar.svelte";
  import Gallery from "./lib/Gallery.svelte";
  import DetailView from "./lib/DetailView.svelte";
  import ReaderView from "./lib/ReaderView.svelte";
  import SettingsSheet from "./lib/SettingsSheet.svelte";
  import DownloadsDrawer from "./lib/DownloadsDrawer.svelte";
  import ShortcutsModal from "./lib/ShortcutsModal.svelte";
  import {
    fetchBookText,
    fetchChapterPages,
    fetchMangaChapters,
    loadLibrary,
    loadSettings,
    persistSettings,
    removeLibraryItem,
    saveReadingProgress,
    searchCatalog,
    toggleFavoriteEntry,
    triggerDownload,
  } from "./lib/backend";
  import { applyLook, DEFAULT_SETTINGS } from "./lib/prefs";
  import type {
    BookFormat,
    CatalogItem,
    Chapter,
    DownloadTask,
    LibraryEntry,
    MediaKind,
    ReaderMode,
    Settings,
    SortOrder,
    SourceId,
  } from "./lib/types";

  let settings = $state<Settings>({ ...DEFAULT_SETTINGS });
  let activeView = $state<"discover" | "library" | "favorites">("discover");
  let searchQuery = $state("");
  let selectedKind = $state<MediaKind | null>(null);
  let selectedSource = $state<SourceId | null>(null);
  let sortOrder = $state<SortOrder>("relevance");
  let groupBySource = $state(false);
  let cardScale = $state(2);

  let catalogItems = $state<CatalogItem[]>([]);
  let libraryEntries = $state<LibraryEntry[]>([]);
  let isSearching = $state(false);

  let selectedItem = $state<CatalogItem | null>(null);
  let chapters = $state<Chapter[]>([]);
  let chaptersLoading = $state(false);

  let readerItem = $state<CatalogItem | null>(null);
  let readerChapter = $state<Chapter | null>(null);
  let readerPages = $state<string[]>([]);
  let readerBookText = $state("");
  let readerLoading = $state(false);

  let downloads = $state<DownloadTask[]>([]);
  let showSettings = $state(false);
  let showDownloads = $state(false);
  let showShortcuts = $state(false);
  let toastMessage = $state<string | null>(null);
  let searchInputEl = $state<HTMLInputElement | null>(null);

  let searchTimer: ReturnType<typeof setTimeout> | null = null;
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  let libraryMap = $derived(new Map(libraryEntries.map((e) => [e.item.id, e])));
  let favoritesCount = $derived(libraryEntries.filter((e) => e.favorite).length);
  let activeDownloadsCount = $derived(downloads.filter((d) => d.status === "downloading").length);

  let visibleItems = $derived.by(() => {
    if (activeView === "discover") return catalogItems;
    const base =
      activeView === "favorites"
        ? libraryEntries.filter((e) => e.favorite).map((e) => e.item)
        : libraryEntries.map((e) => e.item);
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
    }, 3200);
  }

  async function runSearch() {
    isSearching = true;
    try {
      const res = await searchCatalog({
        q: searchQuery,
        kind: selectedKind,
        sources: selectedSource ? [selectedSource] : [],
        sort: sortOrder,
        language: null,
        page: 1,
        limit: 28,
      });
      catalogItems = res.items;
    } catch (err) {
      showToast(`Search failed: ${String(err)}`);
    } finally {
      isSearching = false;
    }
  }

  function handleSearchInput(val: string) {
    searchQuery = val;
    if (activeView !== "discover") return;
    if (searchTimer) clearTimeout(searchTimer);
    searchTimer = setTimeout(runSearch, 260);
  }

  async function openDetail(item: CatalogItem) {
    selectedItem = item;
    chapters = [];
    if (item.kind === "manga") {
      chaptersLoading = true;
      try {
        chapters = await fetchMangaChapters(item, settings.mangaLang);
      } finally {
        chaptersLoading = false;
      }
    }
  }

  async function reloadChaptersForLang(lang: string) {
    await updateSettings({ ...settings, mangaLang: lang });
    if (selectedItem && selectedItem.kind === "manga") {
      chaptersLoading = true;
      try {
        chapters = await fetchMangaChapters(selectedItem, lang);
      } finally {
        chaptersLoading = false;
      }
    }
  }

  async function openBookReader(item: CatalogItem) {
    readerItem = item;
    readerChapter = null;
    readerPages = [];
    readerLoading = true;
    try {
      readerBookText = await fetchBookText(item);
      libraryEntries = await saveReadingProgress(item, Math.max(libraryMap.get(item.id)?.progressPercent ?? 0, 5), null, 1);
    } finally {
      readerLoading = false;
    }
  }

  async function openMangaChapter(item: CatalogItem, ch: Chapter) {
    readerItem = item;
    readerChapter = ch;
    readerBookText = "";
    readerLoading = true;
    try {
      readerPages = await fetchChapterPages(item, ch, settings.dataSaver);
      libraryEntries = await saveReadingProgress(item, Math.max(libraryMap.get(item.id)?.progressPercent ?? 0, 10), ch.id, 1);
    } finally {
      readerLoading = false;
    }
  }

  async function handleQuickRead(item: CatalogItem, e: MouseEvent) {
    e.stopPropagation();
    if (item.kind === "manga") {
      await openDetail(item);
      if (chapters.length > 0) {
        await openMangaChapter(item, chapters[chapters.length - 1]);
      }
    } else {
      await openBookReader(item);
    }
  }

  async function handleDownloadFormat(item: CatalogItem, format: BookFormat, url: string, chapter?: Chapter) {
    const taskId = `${item.id}:${format}:${chapter?.id ?? Date.now()}`;
    const title = chapter ? `${item.title} — Ch. ${chapter.chapter ?? "?"}` : item.title;
    const task: DownloadTask = {
      id: taskId,
      itemId: item.id,
      title,
      format,
      percent: 25,
      bytesReceived: 0,
      status: "downloading",
    };
    downloads = [task, ...downloads];
    showToast(`Downloading ${title} (${format.toUpperCase()})…`);

    try {
      const outcome = await triggerDownload(item, format, url, chapter, settings.dataSaver);
      downloads = downloads.map((d) =>
        d.id === taskId
          ? { ...d, percent: 100, status: "completed", localPath: outcome.localPath }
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

  async function handleToggleFavorite(item: CatalogItem, e?: MouseEvent) {
    e?.stopPropagation();
    libraryEntries = await toggleFavoriteEntry(item);
    const nowFav = libraryEntries.find((en) => en.item.id === item.id)?.favorite;
    showToast(nowFav ? `Pinned “${item.title}” to Favorites` : `Removed “${item.title}” from Favorites`);
  }

  async function updateSettings(next: Settings) {
    settings = next;
    applyLook(next);
    await persistSettings(next);
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement | null)?.tagName;
    const isTyping = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";

    if ((e.ctrlKey || e.metaKey) && e.key === ",") {
      e.preventDefault();
      showSettings = !showSettings;
      return;
    }
    if (isTyping) return;

    if (e.key === "/") {
      e.preventDefault();
      searchInputEl?.focus();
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
      if (showSettings) showSettings = false;
      else if (showDownloads) showDownloads = false;
      else if (showShortcuts) showShortcuts = false;
      else if (readerItem) readerItem = null;
      else if (selectedItem) selectedItem = null;
    }
  }

  onMount(async () => {
    settings = await loadSettings();
    applyLook(settings);
    libraryEntries = await loadLibrary();
    await runSearch();
  });
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="app-shell">
  <TopBar
    bind:searchQuery
    bind:searchInputEl
    {isSearching}
    {activeView}
    libraryCount={libraryEntries.length}
    {favoritesCount}
    {activeDownloadsCount}
    theme={settings.theme}
    onSearchInput={handleSearchInput}
    onSearchSubmit={runSearch}
    onViewChange={(view) => {
      activeView = view;
      selectedItem = null;
    }}
    onToggleTheme={() =>
      updateSettings({ ...settings, theme: settings.theme === "light" ? "dark" : "light" })}
    onOpenDownloads={() => (showDownloads = true)}
    onOpenSettings={() => (showSettings = true)}
    onOpenShortcuts={() => (showShortcuts = true)}
  />

  {#if selectedItem}
    <DetailView
      item={selectedItem}
      libraryEntry={libraryMap.get(selectedItem.id)}
      {chapters}
      {chaptersLoading}
      mangaLang={settings.mangaLang}
      onBack={() => (selectedItem = null)}
      onToggleFavorite={() => selectedItem && handleToggleFavorite(selectedItem)}
      onDownloadFormat={(format, url) => selectedItem && handleDownloadFormat(selectedItem, format, url)}
      onReadBook={() => selectedItem && openBookReader(selectedItem)}
      onReadChapter={(ch) => selectedItem && openMangaChapter(selectedItem, ch)}
      onDownloadChapterCbz={(ch) =>
        selectedItem &&
        handleDownloadFormat(selectedItem, "cbz", selectedItem.sourceUrl ?? "", ch)}
      onChangeMangaLang={reloadChaptersForLang}
      onRemoveFromLibrary={async () => {
        if (!selectedItem) return;
        libraryEntries = await removeLibraryItem(selectedItem.id, false);
        showToast(`Removed “${selectedItem.title}” from Library`);
      }}
    />
  {:else}
    <Gallery
      items={visibleItems}
      {libraryMap}
      {activeView}
      {selectedKind}
      {selectedSource}
      {sortOrder}
      {groupBySource}
      {cardScale}
      {isSearching}
      {searchQuery}
      onSelectKind={(k) => {
        selectedKind = k;
        if (activeView === "discover") runSearch();
      }}
      onSelectSource={(s) => {
        selectedSource = s;
        if (activeView === "discover") runSearch();
      }}
      onSelectSort={(s) => {
        sortOrder = s;
        if (activeView === "discover") runSearch();
      }}
      onToggleGroup={() => (groupBySource = !groupBySource)}
      onScaleChange={(v) => (cardScale = v)}
      onOpenItem={openDetail}
      onToggleFavorite={handleToggleFavorite}
      onQuickDownload={handleQuickDownload}
      onQuickRead={handleQuickRead}
      onToggleFavoritesView={() => {
        activeView = activeView === "favorites" ? "discover" : "favorites";
      }}
    />
  {/if}

  {#if readerItem}
    <ReaderView
      item={readerItem}
      chapter={readerChapter}
      {chapters}
      mangaPages={readerPages}
      bookText={readerBookText}
      loading={readerLoading}
      readerMode={settings.readerMode}
      readerRtl={settings.readerRtl}
      onClose={() => (readerItem = null)}
      onSelectChapter={(ch) => readerItem && openMangaChapter(readerItem, ch)}
      onChangeMode={(mode: ReaderMode) => updateSettings({ ...settings, readerMode: mode })}
      onToggleRtl={() => updateSettings({ ...settings, readerRtl: !settings.readerRtl })}
      onProgressChange={async (pct, page) => {
        if (!readerItem) return;
        libraryEntries = await saveReadingProgress(readerItem, pct, readerChapter?.id ?? null, page);
      }}
    />
  {/if}

  {#if showSettings}
    <SettingsSheet
      {settings}
      onUpdate={updateSettings}
      onClose={() => (showSettings = false)}
    />
  {/if}

  {#if showDownloads}
    <DownloadsDrawer
      tasks={downloads}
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
