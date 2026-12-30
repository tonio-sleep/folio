<script lang="ts">
  import Icon from "./Icon.svelte";
  import { generateCoverDataUri } from "./coverArt";
  import { formatNumber, resolveCoverUrl, sourceLabel } from "./prefs";
  import {
    READING_STATUS_LABELS,
    type BookFormat,
    type Bookmark,
    type CatalogItem,
    type Chapter,
    type DownloadTask,
    type LibraryEntry,
    type ReadingStatus,
    type VolumeDownloadMode,
    type VolumeGroup,
  } from "./types";

  const STATUS_OPTIONS: ReadingStatus[] = [
    "unread",
    "reading",
    "plan-to-read",
    "on-hold",
    "completed",
  ];

  interface Props {
    item: CatalogItem;
    libraryEntry?: LibraryEntry;
    availableCollections: string[];
    volumes: VolumeGroup[];
    volumesLoading: boolean;
    mangaLang: string;
    deduplicateChapters: boolean;
    volumeDownloadMode: VolumeDownloadMode;
    downloadDir: string;
    downloads: DownloadTask[];
    onBack: () => void;
    onToggleFavorite: () => void;
    onChangeStatus: (status: ReadingStatus) => void;
    onUpdateCollections: (collections: string[]) => void;
    onOpenBookmark: (bm: Bookmark) => void;
    onRemoveBookmark: (bookmarkId: string) => void;
    onDownloadFormat: (format: BookFormat, url: string) => void;
    onReadBook: () => void;
    onReadLocalCbz: (cbzPath: string) => void;
    onReadChapter: (chapter: Chapter) => void;
    onDownloadChapterCbz: (chapter: Chapter) => void;
    onDownloadVolume: (volume: VolumeGroup) => void;
    onDownloadAllVolumes: () => void;
    onChangeMangaLang: (lang: string) => void;
    onToggleDeduplicate: () => void;
    onPickFolder: () => void;
    onOpenFolder: (path?: string | null) => void;
    onRemoveFromLibrary?: () => void;
  }

  let {
    item,
    libraryEntry,
    availableCollections,
    volumes,
    volumesLoading,
    mangaLang,
    deduplicateChapters,
    volumeDownloadMode,
    downloadDir,
    downloads,
    onBack,
    onToggleFavorite,
    onChangeStatus,
    onUpdateCollections,
    onOpenBookmark,
    onRemoveBookmark,
    onDownloadFormat,
    onReadBook,
    onReadLocalCbz,
    onReadChapter,
    onDownloadChapterCbz,
    onDownloadVolume,
    onDownloadAllVolumes,
    onChangeMangaLang,
    onToggleDeduplicate,
    onPickFolder,
    onOpenFolder,
    onRemoveFromLibrary,
  }: Props = $props();

  let imgFailed = $state(false);
  let chapterFilter = $state("");
  let collapsedVols = $state<Record<string, boolean>>({});
  let addingCollection = $state(false);
  let newColInput = $state("");

  let coverSrc = $derived.by(() => {
    if (item.coverUrl && !imgFailed) {
      const proxied = resolveCoverUrl(item.coverUrl);
      if (proxied) return proxied;
    }
    return generateCoverDataUri(item);
  });

  let isFav = $derived(Boolean(libraryEntry?.favorite));
  let currentStatus = $derived<ReadingStatus>(libraryEntry?.status ?? "unread");
  let itemCollections = $derived<string[]>(libraryEntry?.collections ?? []);
  let bookmarks = $derived<Bookmark[]>(libraryEntry?.bookmarks ?? []);
  let hasLocalCbz = $derived(Boolean(libraryEntry?.localPath?.toLowerCase().endsWith(".cbz")));
  let downloadableFormats = $derived(item.formats.filter((f) => f.format !== "web"));

  let allChapters = $derived(volumes.flatMap((v) => v.chapters));
  let totalUniqueCount = $derived(allChapters.length);
  let totalAltsMerged = $derived(
    allChapters.reduce((sum, ch) => sum + (ch.altCount ?? 0), 0),
  );

  let mergedCollectionChoices = $derived(
    Array.from(new Set([...availableCollections, ...itemCollections])).sort((a, b) =>
      a.localeCompare(b),
    ),
  );

  let filteredVolumes = $derived.by(() => {
    const q = chapterFilter.trim().toLowerCase();
    if (!q) return volumes;
    return volumes
      .map((vol) => ({
        ...vol,
        chapters: vol.chapters.filter(
          (ch) =>
            (ch.chapter ?? "").toLowerCase().includes(q) ||
            (ch.title ?? "").toLowerCase().includes(q) ||
            (ch.scanlationGroup ?? "").toLowerCase().includes(q) ||
            vol.label.toLowerCase().includes(q),
        ),
      }))
      .filter((vol) => vol.chapters.length > 0);
  });

  function activeTaskForVolume(volLabel: string): DownloadTask | undefined {
    const needle = `${item.title} — ${volLabel}`;
    return downloads.find((d) => d.title === needle && d.status === "downloading");
  }

  function formatDate(iso?: string | null): string {
    if (!iso) return "";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "";
    return d.toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" });
  }

  function toggleVol(volKey: string) {
    collapsedVols = { ...collapsedVols, [volKey]: !collapsedVols[volKey] };
  }

  function toggleCollection(colName: string) {
    const has = itemCollections.includes(colName);
    const next = has
      ? itemCollections.filter((c) => c !== colName)
      : [...itemCollections, colName];
    onUpdateCollections(next);
  }

  function addNewCollection() {
    const trimmed = newColInput.trim();
    if (trimmed) {
      onUpdateCollections([...itemCollections, trimmed]);
      newColInput = "";
    }
    addingCollection = false;
  }
</script>

<section class="detail-stage">
  <div class="ambient-bg" style="background-image: url('{coverSrc}');"></div>

  <div class="detail-scroll">
    <div class="detail-nav">
      <button id="detail-back-btn" class="pill-btn" onclick={onBack}>
        <Icon name="back" size={14} />
        <span>Back</span>
      </button>

      <div class="detail-nav-right">
        <label class="status-select-wrap">
          <span class="sr-only">Reading Status</span>
          <select
            id="detail-status-select"
            class="pill-btn status-select"
            value={currentStatus}
            onchange={(e) =>
              onChangeStatus((e.currentTarget as HTMLSelectElement).value as ReadingStatus)}
          >
            {#each STATUS_OPTIONS as st (st)}
              <option value={st}>{READING_STATUS_LABELS[st]}</option>
            {/each}
          </select>
        </label>

        <button
          id="detail-fav-btn"
          class={["pill-btn", isFav && "fav-active"]}
          onclick={onToggleFavorite}
        >
          <Icon name="star" size={14} filled={isFav} />
          <span>{isFav ? "Favorited" : "Favorite"}</span>
        </button>

        {#if item.sourceUrl}
          <a
            class="pill-btn ext-link"
            href={item.sourceUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            <Icon name="external" size={14} />
            <span>{sourceLabel(item.source)}</span>
          </a>
        {/if}

        {#if libraryEntry && onRemoveFromLibrary}
          <button
            class="pill-btn icon-only"
            onclick={onRemoveFromLibrary}
            title="Remove from Library"
            aria-label="Remove from Library"
          >
            <Icon name="trash" size={14} />
          </button>
        {/if}
      </div>
    </div>

    <div class="hero-card glass-card">
      <div class="hero-cover">
        <img
          src={coverSrc}
          alt={item.title}
          referrerpolicy="no-referrer"
          onerror={() => {
            imgFailed = true;
          }}
        />
      </div>

      <div class="hero-body">
        <div class="meta-pills">
          <span class="badge badge-accent">{sourceLabel(item.source)}</span>
          <span class="badge badge-muted">{item.kind}</span>
          {#if item.status}
            <span class="badge badge-muted">{item.status}</span>
          {/if}
          {#if item.language}
            <span class="badge badge-muted">{item.language.toUpperCase()}</span>
          {/if}
          {#if currentStatus !== "unread"}
            <span class="badge status-badge">{READING_STATUS_LABELS[currentStatus]}</span>
          {/if}
        </div>

        <h1 class="detail-title">{item.title}</h1>
        {#if item.subtitle}
          <p class="detail-subtitle">{item.subtitle}</p>
        {/if}

        <div class="author-row">
          {#if item.authors.length > 0}
            <span>{item.authors.join(", ")}</span>
          {/if}
          {#if item.year}
            <span class="sep">·</span>
            <span>{item.year > 0 ? item.year : `${Math.abs(item.year)} BCE`}</span>
          {/if}
          {#if item.rating}
            <span class="sep">·</span>
            <span class="rating">★ {item.rating.toFixed(1)}</span>
          {/if}
          {#if item.downloads}
            <span class="sep">·</span>
            <span>{formatNumber(item.downloads)} reads</span>
          {/if}
          {#if item.isbn}
            <span class="sep">·</span>
            <span class="isbn">ISBN {item.isbn}</span>
          {/if}
        </div>

        {#if item.description}
          <p class="description">{item.description}</p>
        {/if}

        {#if item.tags.length > 0}
          <div class="tags-row">
            {#each item.tags as tag}
              <span class="tag-pill">{tag}</span>
            {/each}
          </div>
        {/if}

        <div class="actions-row">
          {#if hasLocalCbz && libraryEntry?.localPath}
            <button
              id="detail-read-local-cbz-btn"
              class="pill-btn primary"
              onclick={() => libraryEntry?.localPath && onReadLocalCbz(libraryEntry.localPath)}
            >
              <Icon name="eye" size={15} />
              <span>Read Local CBZ</span>
            </button>
          {/if}

          {#if item.kind === "manga"}
            {#if !hasLocalCbz}
              <button
                id="detail-read-first-btn"
                class="pill-btn primary"
                onclick={() => allChapters.length > 0 && onReadChapter(allChapters[0])}
                disabled={allChapters.length === 0}
              >
                <Icon name="eye" size={15} />
                <span>Start Reading</span>
              </button>
            {/if}
            {#if allChapters.length > 0}
              <button
                class="pill-btn"
                onclick={() => onReadChapter(allChapters[allChapters.length - 1])}
              >
                <span>Latest: Ch. {allChapters[allChapters.length - 1].chapter ?? "?"}</span>
              </button>
            {/if}
            {#if volumes.length > 0}
              <button
                id="detail-download-all-vols-btn"
                class="pill-btn"
                onclick={onDownloadAllVolumes}
              >
                <Icon name="download" size={14} />
                <span>Download All ({volumes.length} {volumes.length === 1 ? "Vol" : "Vols"})</span>
              </button>
            {/if}
          {:else}
            <button id="detail-read-btn" class="pill-btn primary" onclick={onReadBook}>
              <Icon name="book" size={15} />
              <span>Read Now</span>
            </button>
            {#each downloadableFormats as link}
              <button
                class="pill-btn"
                onclick={() => onDownloadFormat(link.format, link.url)}
                title={`Download ${link.label}`}
              >
                <Icon name="download" size={14} />
                <span>{link.label}</span>
              </button>
            {/each}
          {/if}
        </div>

        <!-- Collections / Shelves row -->
        <div class="collections-strip">
          <span class="strip-label">
            <Icon name="tag" size={13} />
            <span>Shelves:</span>
          </span>
          <div class="collection-chips">
            {#each mergedCollectionChoices as col (col)}
              <button
                class={["col-chip", itemCollections.includes(col) && "assigned"]}
                onclick={() => toggleCollection(col)}
              >
                {#if itemCollections.includes(col)}
                  <Icon name="check" size={11} />
                {/if}
                <span>{col}</span>
              </button>
            {/each}

            {#if addingCollection}
              <form
                class="col-add-form"
                onsubmit={(e) => {
                  e.preventDefault();
                  addNewCollection();
                }}
              >
                <input
                  type="text"
                  class="inset-field"
                  placeholder="New shelf…"
                  bind:value={newColInput}
                  onkeydown={(e) => e.key === "Escape" && (addingCollection = false)}
                />
              </form>
            {:else}
              <button class="col-chip add-col-btn" onclick={() => (addingCollection = true)}>
                <Icon name="plus" size={11} />
                <span>Add Shelf</span>
              </button>
            {/if}
          </div>
        </div>

        <!-- Direct download folder selector & Explorer shortcut -->
        <div class="folder-strip">
          <div class="folder-info">
            <Icon name="folder" size={14} />
            <span class="folder-label">Download folder:</span>
            <code class="folder-path" title={downloadDir}>{downloadDir}</code>
          </div>
          <div class="folder-actions">
            <button id="detail-change-folder-btn" class="mini-pill" onclick={onPickFolder}>
              Change Folder…
            </button>
            <button
              class="mini-pill"
              onclick={() => onOpenFolder(libraryEntry?.localPath ?? downloadDir)}
            >
              <Icon name="folder-open" size={12} />
              <span>Open</span>
            </button>
          </div>
        </div>

        {#if libraryEntry?.localPath}
          <div class="saved-banner">
            <Icon name="check" size={14} />
            <span>Saved locally: <code>{libraryEntry.localPath}</code></span>
          </div>
        {/if}
      </div>
    </div>

    {#if bookmarks.length > 0}
      <section class="bookmarks-card glass-card">
        <div class="bm-head">
          <h2>
            <Icon name="bookmark" size={15} filled />
            <span>Saved Bookmarks</span>
          </h2>
          <span class="chapters-count">{bookmarks.length} pinned</span>
        </div>

        <div class="bm-list">
          {#each bookmarks as bm (bm.id)}
            <div class="bm-row">
              <button class="bm-jump" onclick={() => onOpenBookmark(bm)}>
                <Icon name="bookmark" size={13} filled />
                <span class="bm-label">{bm.label}</span>
                <span class="bm-date">{formatDate(bm.createdAt)}</span>
              </button>
              <button
                class="pill-btn icon-only small-icon"
                onclick={() => onRemoveBookmark(bm.id)}
                title="Remove bookmark"
                aria-label="Remove bookmark"
              >
                <Icon name="trash" size={12} />
              </button>
            </div>
          {/each}
        </div>
      </section>
    {/if}

    {#if item.kind === "manga" && !item.id.startsWith("local:")}
      <section class="chapters-card glass-card">
        <div class="chapters-head">
          <div class="chapters-title-wrap">
            <h2>Volumes &amp; Chapters</h2>
            <span class="chapters-count">
              {volumes.length} {volumes.length === 1 ? "volume" : "volumes"} · {totalUniqueCount} chapters
              {#if deduplicateChapters && totalAltsMerged > 0}
                · <strong class="dedup-note">{totalAltsMerged} duplicates removed</strong>
              {/if}
            </span>
          </div>

          <div class="chapters-controls">
            <div class="ch-search inset-field">
              <Icon name="search" size={12} />
              <input
                type="text"
                placeholder="Filter chapters…"
                bind:value={chapterFilter}
                aria-label="Filter chapters"
              />
            </div>

            <button
              id="dedup-toggle-btn"
              class={["pill-btn", "small-btn", deduplicateChapters && "active"]}
              onclick={onToggleDeduplicate}
              title="Automatically pick the single best upload per chapter so volumes download with zero duplicates"
            >
              <Icon name="check" size={12} />
              <span>{deduplicateChapters ? "No Duplicates" : "All Uploads"}</span>
            </button>

            <div class="lang-filter seg-group" aria-label="Chapter language">
              {#each [["en", "EN"], ["ja", "JA"], ["es", "ES"], ["fr", "FR"], ["all", "ALL"]] as [code, label]}
                <button
                  class={["seg-btn", mangaLang === code && "active"]}
                  onclick={() => onChangeMangaLang(code)}
                >
                  {label}
                </button>
              {/each}
            </div>
          </div>
        </div>

        {#if volumesLoading}
          <div class="vol-skeletons">
            {#each [1, 2, 3] as s (s)}
              <div class="vol-skel shimmer"></div>
            {/each}
          </div>
        {:else if filteredVolumes.length === 0}
          <div class="chapters-empty">
            No chapters found for language <strong>{mangaLang.toUpperCase()}</strong>. Try switching to ALL above.
          </div>
        {:else}
          <div class="volume-list">
            {#each filteredVolumes as vol (vol.volume)}
              <div class="volume-box">
                <div class="volume-header">
                  <button
                    class="volume-toggle"
                    onclick={() => toggleVol(vol.volume)}
                    aria-expanded={!collapsedVols[vol.volume]}
                  >
                    <Icon name={collapsedVols[vol.volume] ? "chevron-right" : "chevron-down"} size={15} />
                    <span class="vol-name">{vol.label}</span>
                    <span class="badge badge-muted">{vol.chapterRange}</span>
                    <span class="vol-meta">
                      {vol.chapters.length} {vol.chapters.length === 1 ? "chapter" : "chapters"}
                      {#if vol.totalPages > 0}
                        · {vol.totalPages} pages
                      {/if}
                    </span>
                  </button>

                  <div class="vol-actions">
                    <button
                      class="pill-btn primary small-btn"
                      onclick={() => onDownloadVolume(vol)}
                      disabled={Boolean(activeTaskForVolume(vol.label))}
                      title={volumeDownloadMode === "single-cbz"
                        ? `Download all ${vol.chapters.length} unique chapters merged into one CBZ`
                        : `Download all ${vol.chapters.length} unique chapters cleanly into ${vol.label} folder`}
                    >
                      <Icon name="download" size={13} />
                      <span>
                        {#if activeTaskForVolume(vol.label)}
                          {Math.round(activeTaskForVolume(vol.label)?.percent ?? 0)}%
                        {:else}
                          Download {vol.volume === "Unassigned" ? "All" : `Vol. ${vol.volume}`}
                        {/if}
                      </span>
                    </button>
                  </div>
                </div>

                {#if activeTaskForVolume(vol.label)}
                  <div class="vol-progress">
                    <div class="vol-progress-track">
                      <div
                        class="vol-progress-fill"
                        style="width: {Math.max(activeTaskForVolume(vol.label)?.percent ?? 8, 8)}%"
                      ></div>
                    </div>
                    <span>{activeTaskForVolume(vol.label)?.detail ?? "Downloading unique chapters…"}</span>
                  </div>
                {/if}

                {#if !collapsedVols[vol.volume]}
                  <div class="chapter-list">
                    {#each vol.chapters as ch (ch.id)}
                      <div class="chapter-row">
                        <button class="chapter-main" onclick={() => onReadChapter(ch)}>
                          <span class="ch-num">Ch. {ch.chapter ?? "Oneshot"}</span>
                          <span class="ch-title">{ch.title || "Untitled chapter"}</span>
                          <span class="ch-meta">
                            <span class="badge badge-muted">{ch.language.toUpperCase()}</span>
                            {#if ch.scanlationGroup}
                              <span>{ch.scanlationGroup}</span>
                            {/if}
                            {#if ch.pages > 0}
                              <span>· {ch.pages}p</span>
                            {/if}
                            {#if (ch.altCount ?? 0) > 0}
                              <span class="alt-pill">+{ch.altCount} dup merged</span>
                            {/if}
                            {#if ch.publishedAt}
                              <span>· {formatDate(ch.publishedAt)}</span>
                            {/if}
                          </span>
                        </button>

                        <div class="chapter-actions">
                          <button
                            class="pill-btn primary small-btn"
                            onclick={() => onReadChapter(ch)}
                          >
                            <Icon name="eye" size={13} />
                            <span>Read</span>
                          </button>
                          <button
                            class="pill-btn small-btn"
                            onclick={() => onDownloadChapterCbz(ch)}
                            title="Save chapter as CBZ archive"
                          >
                            <Icon name="download" size={13} />
                            <span>CBZ</span>
                          </button>
                        </div>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </section>
    {/if}
  </div>
</section>

<style>
  .detail-stage {
    position: relative;
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  .ambient-bg {
    position: absolute;
    inset: -40px;
    background-size: cover;
    background-position: center;
    filter: blur(56px) saturate(1.4);
    opacity: 0.17;
    pointer-events: none;
    transform: scale(1.1);
  }

  .detail-scroll {
    position: relative;
    z-index: 2;
    height: 100%;
    overflow-y: auto;
    padding: 12px 24px 36px;
    max-width: 1120px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .detail-nav {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .detail-nav-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .status-select {
    height: 32px;
    padding: 0 26px 0 12px;
    font-size: 12px;
    font-weight: 600;
    appearance: none;
    background-image: linear-gradient(45deg, transparent 50%, var(--muted) 50%),
      linear-gradient(135deg, var(--muted) 50%, transparent 50%) !important;
    background-position: calc(100% - 13px) 14px, calc(100% - 8px) 14px !important;
    background-size: 5px 5px, 5px 5px !important;
    background-repeat: no-repeat !important;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }

  .ext-link {
    text-decoration: none;
  }

  .fav-active {
    color: var(--star);
  }

  .hero-card {
    display: grid;
    grid-template-columns: 214px 1fr;
    gap: 24px;
    padding: 22px;
  }

  .hero-cover {
    aspect-ratio: 2 / 3;
    border-radius: 12px;
    overflow: hidden;
    box-shadow: 0 18px 34px -12px rgba(0, 0, 0, 0.55);
  }

  .hero-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .hero-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }

  .meta-pills {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .status-badge {
    background: color-mix(in srgb, var(--ok) 18%, transparent);
    color: var(--ok-text);
  }

  .detail-title {
    font-size: 24px;
    font-weight: 750;
    letter-spacing: -0.025em;
    line-height: 1.2;
  }

  .detail-subtitle {
    font-size: 14px;
    color: var(--muted);
    margin-top: -4px;
  }

  .author-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 7px;
    font-size: 13px;
    color: var(--muted);
    font-weight: 500;
  }

  .sep {
    opacity: 0.45;
  }

  .rating {
    color: var(--star);
    font-weight: 600;
  }

  .isbn {
    font-family: ui-monospace, monospace;
    font-size: 12px;
  }

  .description {
    font-size: 13.5px;
    line-height: 1.62;
    color: color-mix(in srgb, var(--text) 88%, var(--muted));
    max-width: 72ch;
  }

  .tags-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .tag-pill {
    font-size: 11.5px;
    padding: 3px 10px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 7%, transparent);
    color: var(--muted);
  }

  .actions-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
  }

  /* Collections row */
  .collections-strip {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    padding-top: 4px;
  }

  .strip-label {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: var(--muted);
    font-weight: 500;
  }

  .collection-chips {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .col-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 9px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--muted);
    background: color-mix(in srgb, var(--text) 6%, transparent);
    border: 1px solid var(--border);
    transition: all var(--transition-fast);
  }

  .col-chip:hover {
    color: var(--text);
    background: color-mix(in srgb, var(--text) 11%, transparent);
  }

  .col-chip.assigned {
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    border-color: color-mix(in srgb, var(--accent) 36%, transparent);
    font-weight: 600;
  }

  .add-col-btn {
    border-style: dashed;
  }

  .col-add-form input {
    height: 24px;
    width: 124px;
    padding: 0 9px;
    font-size: 11.5px;
    outline: none;
  }

  .folder-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 8px 12px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--text) 5%, transparent);
    border: 1px solid var(--border);
    margin-top: 2px;
  }

  .folder-info {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    color: var(--muted);
    font-size: 12px;
  }

  .folder-label {
    white-space: nowrap;
  }

  .folder-path {
    font-family: ui-monospace, monospace;
    font-size: 11.5px;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 340px;
  }

  .folder-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .mini-pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 25px;
    padding: 0 10px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
    transition: background var(--transition-fast);
  }

  .mini-pill:hover {
    background: color-mix(in srgb, var(--accent) 24%, transparent);
  }

  .saved-banner {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 7px 12px;
    border-radius: 10px;
    font-size: 12px;
    color: var(--ok-text);
    background: color-mix(in srgb, var(--ok) 14%, transparent);
    width: fit-content;
  }

  .saved-banner code {
    font-family: ui-monospace, monospace;
    font-size: 11.5px;
  }

  /* Bookmarks card */
  .bookmarks-card {
    padding: 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .bm-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .bm-head h2 {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 15px;
    font-weight: 700;
    color: var(--accent-text);
  }

  .bm-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .bm-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 10px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
  }

  .bm-jump {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
    color: var(--text);
    font-size: 12.5px;
    min-width: 0;
  }

  .bm-jump:hover .bm-label {
    color: var(--accent-text);
  }

  .bm-label {
    flex: 1;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .bm-date {
    font-size: 11px;
    color: var(--muted);
    flex-shrink: 0;
  }

  .small-icon {
    width: 26px;
    height: 26px;
  }

  .chapters-card {
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .chapters-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .chapters-title-wrap {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .chapters-title-wrap h2 {
    font-size: 16px;
    font-weight: 700;
  }

  .chapters-count {
    font-size: 12px;
    color: var(--muted);
  }

  .dedup-note {
    color: var(--ok-text);
    font-weight: 600;
  }

  .chapters-controls {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .ch-search {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 10px;
    color: var(--muted);
    width: 168px;
  }

  .ch-search input {
    width: 100%;
    border: 0;
    background: transparent;
    outline: none;
    font-size: 12px;
    color: var(--text);
  }

  .volume-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .volume-box {
    border-radius: 14px;
    border: 1px solid var(--border);
    background: color-mix(in srgb, var(--text) 3.5%, transparent);
    overflow: hidden;
  }

  .volume-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
    flex-wrap: wrap;
  }

  .volume-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 220px;
    text-align: left;
    color: var(--text);
  }

  .vol-name {
    font-size: 14px;
    font-weight: 700;
  }

  .vol-meta {
    font-size: 12px;
    color: var(--muted);
  }

  .vol-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .vol-progress {
    padding: 8px 14px;
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 11.5px;
    color: var(--accent-text);
    border-top: 1px solid var(--border);
  }

  .vol-progress-track {
    height: 4px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 12%, transparent);
    overflow: hidden;
  }

  .vol-progress-fill {
    height: 100%;
    background: var(--accent-fill);
    transition: width 200ms ease;
  }

  .chapter-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 10px 12px 12px;
  }

  .chapter-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 9px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--text) 3.5%, transparent);
    border: 1px solid transparent;
    transition: background var(--transition-fast), border-color var(--transition-fast);
  }

  .chapter-row:hover {
    background: color-mix(in srgb, var(--accent) 9%, transparent);
    border-color: color-mix(in srgb, var(--accent) 32%, transparent);
  }

  .chapter-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    text-align: left;
    gap: 2px;
  }

  .ch-num {
    font-size: 12.5px;
    font-weight: 700;
    color: var(--accent-text);
  }

  .ch-title {
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }

  .ch-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    font-size: 11.5px;
    color: var(--muted);
  }

  .alt-pill {
    font-size: 10.5px;
    padding: 1px 6px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--ok) 14%, transparent);
    color: var(--ok-text);
    font-weight: 600;
  }

  .chapter-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .small-btn {
    height: 28px;
    padding: 0 11px;
    font-size: 12px;
  }

  .vol-skeletons {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .vol-skel {
    height: 62px;
    border-radius: 12px;
    background: linear-gradient(
      110deg,
      color-mix(in srgb, var(--text) 7%, transparent) 20%,
      color-mix(in srgb, var(--text) 14%, transparent) 45%,
      color-mix(in srgb, var(--text) 7%, transparent) 70%
    );
    background-size: 220% 100%;
    animation: shimmerMove 1.2s ease-in-out infinite;
  }

  @keyframes shimmerMove {
    0% { background-position: 100% 0; }
    100% { background-position: -100% 0; }
  }

  .chapters-empty {
    padding: 24px 12px;
    text-align: center;
    color: var(--muted);
    font-size: 13px;
  }

  @media (max-width: 720px) {
    .hero-card {
      grid-template-columns: 1fr;
    }
    .hero-cover {
      max-width: 180px;
    }
  }
</style>
