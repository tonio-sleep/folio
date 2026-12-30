<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import TopBar from "./lib/TopBar.svelte";
  import Gallery from "./lib/Gallery.svelte";
  import DetailView from "./lib/DetailView.svelte";
  import ReaderView from "./lib/ReaderView.svelte";
  import SettingsSheet from "./lib/SettingsSheet.svelte";
  import DownloadsDrawer from "./lib/DownloadsDrawer.svelte";
  import ShortcutsModal from "./lib/ShortcutsModal.svelte";
  import {
    downloadVolume,
    fetchChapterPages,
    fetchMangaVolumes,
    loadBookContent,
    loadLibrary,
    loadSettings,
    openPathInExplorer,
    persistSettings,
    pickDownloadFolder,
    removeLibraryItem,
    saveReadingProgress,
    searchCatalogStreaming,
    subscribeDownloadProgress,
    toggleFavoriteEntry,
    triggerDownload,
  } from "./lib/backend";
  import { applyLook, DEFAULT_SETTINGS } from "./lib/prefs";
  import type {
    BookContent,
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
    VolumeGroup,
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
  let searchProgressText = $state("");

  let selectedItem = $state<CatalogItem | null>(null);
  let volumes = $state<VolumeGroup[]>([]);
  let volumesLoading = $state(false);

  let readerItem = $state<CatalogItem | null>(null);
  let readerChapter = $state<Chapter | null>(null);
  let readerPages = $state<string[]>([]);
  let readerBookContent = $state<BookContent | null>(null);
  let readerLoading = $state(false);

  let downloads = $state<DownloadTask[]>([]);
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
    }, 3400);
  }

  async function runSearch() {
    activeAbort?.abort();
    const controller = new AbortController();
    activeAbort = controller;
    const seq = ++activeSearchSeq;
    const reqId = `req-${seq}`;

    isSearching = true;
    searchProgressText = searchQuery.trim() ? "Searching open catalogs…" : "";
    if (searchQuery.trim()) {
      catalogItems = [];
    }

    const seen = new Set<string>();
    const streamed: CatalogItem[] = [];

    try {
      const res = await searchCatalogStreaming(
        {
          q: searchQuery,
          kind: selectedKind,
          sources: selectedSource ? [selectedSource] : [],
          sort: sortOrder,
          language: null,
          page: 1,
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
        catalogItems = res.items;
      }
    } catch (err) {
      if (seq === activeSearchSeq && !controller.signal.aborted) {
        showToast(`Search failed: ${String(err)}`);
      }
    } finally {
      if (seq === activeSearchSeq) {
        isSearching = false;
        searchProgressText = "";
      }
    }
  }

  function handleSearchInput(val: string) {
    searchQuery = val;
    if (activeView !== "discover") return;
    if (searchTimer) clearTimeout(searchTimer);
    searchTimer = setTimeout(runSearch, 220);
  }

  async function openDetail(item: CatalogItem) {
    selectedItem = item;
    volumes = [];
    if (item.kind === "manga") {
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
    if (!selectedItem || selectedItem.kind !== "manga") return;
    volumesLoading = true;
    try {
      volumes = await fetchMangaVolumes(selectedItem, lang, dedup, ratings);
    } finally {
      volumesLoading = false;
    }
  }

  async function openBookReader(item: CatalogItem) {
    readerItem = item;
    readerChapter = null;
    readerPages = [];
    readerBookContent = null;
    readerLoading = true;
    try {
      const localPath = libraryMap.get(item.id)?.localPath ?? null;
      readerBookContent = await loadBookContent(item, localPath);
      libraryEntries = await saveReadingProgress(
        item,
        Math.max(libraryMap.get(item.id)?.progressPercent ?? 0, 5),
        null,
        1,
      );
    } finally {
      readerLoading = false;
    }
  }

  async function openMangaChapter(item: CatalogItem, ch: Chapter) {
    readerItem = item;
    readerChapter = ch;
    readerBookContent = null;
    readerLoading = true;
    try {
      readerPages = await fetchChapterPages(item, ch, settings.dataSaver);
      libraryEntries = await saveReadingProgress(
        item,
        Math.max(libraryMap.get(item.id)?.progressPercent ?? 0, 10),
        ch.id,
        1,
      );
    } finally {
      readerLoading = false;
    }
  }

  async function handleQuickRead(item: CatalogItem, e: MouseEvent) {
    e.stopPropagation();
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
        await runSearch();
      }
    }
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
    await runSearch();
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
      {volumes}
      {volumesLoading}
      mangaLang={settings.mangaLang}
      deduplicateChapters={settings.deduplicateChapters}
      volumeDownloadMode={settings.volumeDownloadMode}
      downloadDir={settings.downloadDir}
      {downloads}
      onBack={() => (selectedItem = null)}
      onToggleFavorite={() => selectedItem && handleToggleFavorite(selectedItem)}
      onDownloadFormat={(format, url) => selectedItem && handleDownloadFormat(selectedItem, format, url)}
      onReadBook={() => selectedItem && openBookReader(selectedItem)}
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
      {libraryMap}
      {activeView}
      {selectedKind}
      {selectedSource}
      {sortOrder}
      {groupBySource}
      {cardScale}
      {isSearching}
      {searchQuery}
      {searchProgressText}
      downloadDir={settings.downloadDir}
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
      onPickFolder={handlePickFolder}
    />
  {/if}

  {#if readerItem}
    <ReaderView
      item={readerItem}
      chapter={readerChapter}
      chapters={flatMangaChapters}
      mangaPages={readerPages}
      bookContent={readerBookContent}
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
