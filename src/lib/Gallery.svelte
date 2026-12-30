<script lang="ts">
  import Icon from "./Icon.svelte";
  import { generateCoverDataUri } from "./coverArt";
  import { formatNumber, resolveCoverUrl, sourceLabel } from "./prefs";
  import {
    READING_STATUS_LABELS,
    SOURCES_META,
    type CatalogItem,
    type LibraryEntry,
    type MediaKind,
    type NavView,
    type SortOrder,
    type SourceId,
    type ViewLayout,
  } from "./types";

  interface Props {
    items: CatalogItem[];
    continueEntries: LibraryEntry[];
    libraryMap: Map<string, LibraryEntry>;
    activeView: NavView;
    activeCollection: string | null;
    selectedKind: MediaKind | null;
    selectedSources: SourceId[];
    sortOrder: SortOrder;
    groupBySource: boolean;
    viewLayout: ViewLayout;
    cardScale: number;
    isSearching: boolean;
    searchQuery: string;
    searchProgressText: string;
    hasMore: boolean;
    loadingMore: boolean;
    isMatureOn: boolean;
    downloadDir: string;
    onSelectKind: (kind: MediaKind | null) => void;
    onToggleSource: (source: SourceId) => void;
    onClearSources: () => void;
    onSelectSort: (sort: SortOrder) => void;
    onToggleGroup: () => void;
    onChangeLayout: (layout: ViewLayout) => void;
    onScaleChange: (scale: number) => void;
    onToggleMature: () => void;
    onLoadMore: () => void;
    onOpenItem: (item: CatalogItem) => void;
    onResumeEntry: (entry: LibraryEntry) => void;
    onToggleFavorite: (item: CatalogItem, e: MouseEvent) => void;
    onQuickDownload: (item: CatalogItem, e: MouseEvent) => void;
    onQuickRead: (item: CatalogItem, e: MouseEvent) => void;
    onToggleFavoritesView: () => void;
    onPickFolder: () => void;
  }

  let {
    items,
    continueEntries,
    libraryMap,
    activeView,
    activeCollection,
    selectedKind,
    selectedSources,
    sortOrder,
    groupBySource,
    viewLayout,
    cardScale,
    isSearching,
    searchQuery,
    searchProgressText,
    hasMore,
    loadingMore,
    isMatureOn,
    downloadDir,
    onSelectKind,
    onToggleSource,
    onClearSources,
    onSelectSort,
    onToggleGroup,
    onChangeLayout,
    onScaleChange,
    onToggleMature,
    onLoadMore,
    onOpenItem,
    onResumeEntry,
    onToggleFavorite,
    onQuickDownload,
    onQuickRead,
    onToggleFavoritesView,
    onPickFolder,
  }: Props = $props();

  let brokenCovers = $state<Record<string, boolean>>({});
  let loadedCovers = $state<Record<string, boolean>>({});

  function coverFor(item: CatalogItem): string {
    if (item.coverUrl && !brokenCovers[item.id]) {
      const proxied = resolveCoverUrl(item.coverUrl);
      if (proxied) return proxied;
    }
    return generateCoverDataUri(item);
  }

  function primaryBadge(item: CatalogItem): string {
    if (item.kind === "manga") return "MANGA";
    const pref = item.formats.find((f) => f.format !== "web");
    if (pref) return pref.format.toUpperCase();
    return item.kind.toUpperCase();
  }

  function statusLabelFor(itemId: string): string | null {
    const st = libraryMap.get(itemId)?.status;
    if (!st || st === "unread") return null;
    return READING_STATUS_LABELS[st];
  }

  let grouped = $derived.by(() => {
    if (!groupBySource) return [{ label: "", items }];
    const map = new Map<string, CatalogItem[]>();
    for (const item of items) {
      const label = sourceLabel(item.source);
      const list = map.get(label) ?? [];
      list.push(item);
      map.set(label, list);
    }
    return Array.from(map.entries()).map(([label, list]) => ({ label, items: list }));
  });

  let minCardWidth = $derived(Math.round(136 + cardScale * 22));
  let showSpotlight = $derived(
    activeView === "discover" &&
      !searchQuery.trim() &&
      selectedSources.length === 0 &&
      items.length > 0,
  );
  let showContinueStrip = $derived(
    activeView === "discover" &&
      !searchQuery.trim() &&
      selectedSources.length === 0 &&
      selectedKind === null &&
      continueEntries.length > 0,
  );
  let spotlightItem = $derived(showSpotlight ? items[0] : null);
  let spotlightCover = $derived(spotlightItem ? coverFor(spotlightItem) : "");
  let viewHeading = $derived.by(() => {
    if (activeView === "continue") return "Continue Reading";
    if (activeView === "library") return "Your Library";
    if (activeView === "favorites") return "Favorites";
    if (activeView === "collection") return activeCollection || "Collection";
    return null;
  });
  let skeletonSlots = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
</script>

<section class="gallery-wrap">
  <div class="filter-rail">
    <div class="filter-left">
      <div class="seg-group" role="tablist" aria-label="Media type">
        <button
          id="filter-kind-all"
          class={["seg-btn", selectedKind === null && "active"]}
          onclick={() => onSelectKind(null)}
        >
          All
        </button>
        <button
          id="filter-kind-book"
          class={["seg-btn", selectedKind === "book" && "active"]}
          onclick={() => onSelectKind("book")}
        >
          Books
        </button>
        <button
          id="filter-kind-manga"
          class={["seg-btn", selectedKind === "manga" && "active"]}
          onclick={() => onSelectKind("manga")}
        >
          Manga
        </button>
        <button
          id="filter-kind-paper"
          class={["seg-btn", selectedKind === "paper" && "active"]}
          onclick={() => onSelectKind("paper")}
        >
          Papers
        </button>
      </div>

      {#if activeView === "discover"}
        <div class="source-chips" role="group" aria-label="Catalog sources">
          <button
            class={["chip", selectedSources.length === 0 && "active"]}
            onclick={onClearSources}
          >
            All Sources
          </button>
          {#each SOURCES_META as src (src.id)}
            <button
              class={["chip", selectedSources.includes(src.id) && "active"]}
              onclick={() => onToggleSource(src.id)}
              title={`${src.description} (Click to toggle multi-source filter)`}
            >
              {src.shortName}
            </button>
          {/each}

          <button
            id="quick-mature-chip"
            class={["chip", "mature-chip", isMatureOn && "active"]}
            onclick={onToggleMature}
            title={isMatureOn
              ? "18+ / Erotica MangaDex content is included — click to restrict to Safe & Suggestive"
              : "Include Erotica & 18+ titles in MangaDex results"}
          >
            18+ {isMatureOn ? "On" : "Off"}
          </button>
        </div>
      {/if}
    </div>

    <div class="filter-right">
      {#if isSearching && searchProgressText}
        <span class="live-pill">
          <span class="live-dot"></span>
          {searchProgressText}
        </span>
      {/if}

      <div class="seg-group layout-seg" role="group" aria-label="View layout">
        <button
          id="layout-grid-btn"
          class={["seg-btn", "icon-seg", viewLayout === "grid" && "active"]}
          onclick={() => onChangeLayout("grid")}
          title="Grid view (V)"
          aria-label="Grid view"
        >
          <Icon name="grid" size={13} />
        </button>
        <button
          id="layout-list-btn"
          class={["seg-btn", "icon-seg", viewLayout === "list" && "active"]}
          onclick={() => onChangeLayout("list")}
          title="Compact list view (V)"
          aria-label="List view"
        >
          <Icon name="rows" size={13} />
        </button>
      </div>

      <label class="sort-wrap">
        <span class="sr-only">Sort order</span>
        <select
          id="sort-select"
          class="sort-select pill-btn"
          value={sortOrder}
          onchange={(e) => onSelectSort((e.currentTarget as HTMLSelectElement).value as SortOrder)}
        >
          <option value="relevance">Smart Relevance</option>
          <option value="popular">Most Popular</option>
          <option value="recent">Recently Updated</option>
          <option value="year-desc">Newest Year</option>
          <option value="title-asc">Title A–Z</option>
        </select>
      </label>
    </div>
  </div>

  <div class="gallery-scroll">
    {#if viewHeading}
      <div class="view-banner">
        <div>
          <h1>{viewHeading}</h1>
          <p>{items.length} {items.length === 1 ? "title" : "titles"} in this shelf</p>
        </div>
      </div>
    {/if}

    {#if showContinueStrip}
      <section class="continue-section" aria-label="Continue Reading">
        <div class="section-row-head">
          <h2>
            <Icon name="clock" size={14} />
            <span>Continue Reading</span>
          </h2>
          <span class="section-sub">{continueEntries.length} in progress</span>
        </div>

        <div class="continue-strip">
          {#each continueEntries.slice(0, 6) as entry (entry.item.id)}
            <div class="continue-card glass-card">
              <button class="continue-cover" onclick={() => onOpenItem(entry.item)}>
                <img
                  src={coverFor(entry.item)}
                  alt={entry.item.title}
                  referrerpolicy="no-referrer"
                  onerror={() => {
                    brokenCovers = { ...brokenCovers, [entry.item.id]: true };
                  }}
                />
              </button>
              <div class="continue-body">
                <div class="continue-top">
                  <span class="badge badge-accent">{sourceLabel(entry.item.source)}</span>
                  <span class="continue-pct">{Math.round(entry.progressPercent)}%</span>
                </div>
                <button class="continue-title" onclick={() => onOpenItem(entry.item)}>
                  {entry.item.title}
                </button>
                <span class="continue-meta">
                  {entry.item.authors[0] ?? entry.item.kind}
                  {#if entry.lastPage}
                    · Page {entry.lastPage}
                  {/if}
                </span>
                <div class="continue-bar">
                  <div class="continue-fill" style="width: {Math.max(entry.progressPercent, 4)}%"></div>
                </div>
                <div class="continue-actions">
                  <button
                    class="pill-btn primary mini-resume"
                    onclick={() => onResumeEntry(entry)}
                  >
                    <Icon name="eye" size={12} />
                    <span>Resume</span>
                  </button>
                  <button
                    class="pill-btn mini-details"
                    onclick={() => onOpenItem(entry.item)}
                  >
                    Details
                  </button>
                </div>
              </div>
            </div>
          {/each}
        </div>
      </section>
    {/if}

    {#if spotlightItem}
      <section class="spotlight glass-card" aria-label="Featured spotlight">
        <div class="spotlight-bg" style="background-image: url('{spotlightCover}');"></div>
        <div class="spotlight-inner">
          <div
            class="spotlight-cover"
            role="button"
            tabindex="0"
            onclick={() => onOpenItem(spotlightItem)}
            onkeydown={(e) => e.key === "Enter" && onOpenItem(spotlightItem)}
          >
            <img
              src={spotlightCover}
              alt={spotlightItem.title}
              referrerpolicy="no-referrer"
              onerror={() => {
                brokenCovers = { ...brokenCovers, [spotlightItem.id]: true };
              }}
            />
          </div>
          <div class="spotlight-body">
            <div class="spot-tags">
              <span class="badge badge-accent">{sourceLabel(spotlightItem.source)}</span>
              <span class="badge badge-muted">Featured {spotlightItem.kind}</span>
              {#if spotlightItem.status}
                <span class="badge badge-muted">{spotlightItem.status}</span>
              {/if}
              {#if spotlightItem.rating}
                <span class="spot-rating">★ {spotlightItem.rating.toFixed(1)}</span>
              {/if}
            </div>
            <h1 class="spot-title">{spotlightItem.title}</h1>
            <p class="spot-desc">
              {spotlightItem.description || "Open-access edition ready to read or download."}
            </p>
            <div class="spot-actions">
              <button
                class="pill-btn primary"
                onclick={(e) => onQuickRead(spotlightItem, e)}
              >
                <Icon name="eye" size={14} />
                <span>{spotlightItem.kind === "manga" ? "Read Now" : "Open Reader"}</span>
              </button>
              <button class="pill-btn" onclick={() => onOpenItem(spotlightItem)}>
                <Icon name="download" size={14} />
                <span>{spotlightItem.kind === "manga" ? "Browse Volumes & CBZ" : "Formats & Details"}</span>
              </button>
            </div>
          </div>
        </div>
      </section>
    {/if}

    {#if isSearching && items.length === 0}
      <div class="cover-grid" style="--card-min: {minCardWidth}px;" aria-label="Loading search results">
        {#each skeletonSlots as slot (slot)}
          <div class="skeleton-card">
            <div class="skeleton-cover shimmer"></div>
            <div class="skeleton-line wide shimmer"></div>
            <div class="skeleton-line short shimmer"></div>
          </div>
        {/each}
      </div>
    {:else if items.length === 0}
      <div class="empty-state">
        <Icon name="book" size={32} />
        <h2>No titles match right now</h2>
        <p>
          {#if activeView === "favorites"}
            Star any book or manga to pin it to your Favorites shelf.
          {:else if activeView === "continue"}
            Start reading any book or manga chapter and it will appear here for instant resume.
          {:else if activeView === "collection"}
            Open any book or manga detail page and assign it to “{activeCollection}”.
          {:else if activeView === "library"}
            Download a book, chapter, or full volume — or press Ctrl+O to open a local EPUB/CBZ.
          {:else}
            Try another title, author, paste a MangaDex URL, or switch source filters above.
          {/if}
        </p>
      </div>
    {:else}
      {#each grouped as group}
        {#if group.label}
          <div class="group-header">
            <h2>{group.label}</h2>
            <span class="group-count">{group.items.length} {group.items.length === 1 ? "title" : "titles"}</span>
          </div>
        {/if}

        {#if viewLayout === "list"}
          <div class="list-table">
            {#each group.items as item (item.id)}
              <article class="list-row glass-card">
                <button class="list-thumb" onclick={() => onOpenItem(item)}>
                  <img
                    src={coverFor(item)}
                    alt={item.title}
                    loading="lazy"
                    referrerpolicy="no-referrer"
                    onerror={() => {
                      brokenCovers = { ...brokenCovers, [item.id]: true };
                    }}
                  />
                </button>

                <button class="list-info" onclick={() => onOpenItem(item)}>
                  <div class="list-title-row">
                    <span class="list-title">{item.title}</span>
                    <span class="badge badge-accent">{sourceLabel(item.source)}</span>
                    <span class="badge badge-muted">{primaryBadge(item)}</span>
                    {#if statusLabelFor(item.id)}
                      <span class="badge status-pill">{statusLabelFor(item.id)}</span>
                    {/if}
                  </div>
                  <div class="list-sub">
                    <span>{item.authors.join(", ") || sourceLabel(item.source)}</span>
                    {#if item.year}
                      <span>· {item.year > 0 ? item.year : `${Math.abs(item.year)} BCE`}</span>
                    {/if}
                    {#if item.downloads}
                      <span>· {formatNumber(item.downloads)} reads</span>
                    {/if}
                    {#if (libraryMap.get(item.id)?.progressPercent ?? 0) > 0}
                      <span class="list-prog">· {Math.round(libraryMap.get(item.id)?.progressPercent ?? 0)}% read</span>
                    {/if}
                  </div>
                  {#if item.tags.length > 0}
                    <div class="list-tags">
                      {#each item.tags.slice(0, 4) as t}
                        <span>{t}</span>
                      {/each}
                    </div>
                  {/if}
                </button>

                <div class="list-actions">
                  <button
                    class="pill-btn primary list-btn"
                    onclick={(e) => onQuickRead(item, e)}
                  >
                    <Icon name="eye" size={13} />
                    <span>Read</span>
                  </button>
                  <button
                    class="pill-btn icon-only"
                    onclick={(e) => onQuickDownload(item, e)}
                    title="Download"
                    aria-label="Download"
                  >
                    <Icon name="download" size={14} />
                  </button>
                  <button
                    class={["pill-btn", "icon-only", libraryMap.get(item.id)?.favorite && "starred-list"]}
                    onclick={(e) => onToggleFavorite(item, e)}
                    title="Toggle Favorite"
                    aria-label="Toggle Favorite"
                  >
                    <Icon name="star" size={14} filled={Boolean(libraryMap.get(item.id)?.favorite)} />
                  </button>
                </div>
              </article>
            {/each}
          </div>
        {:else}
          <div class="cover-grid" style="--card-min: {minCardWidth}px;">
            {#each group.items as item (item.id)}
              <article class="book-card">
                <div
                  class="cover-frame"
                  role="button"
                  tabindex="0"
                  onclick={() => onOpenItem(item)}
                  onkeydown={(e) => e.key === "Enter" && onOpenItem(item)}
                >
                  {#if !loadedCovers[item.id]}
                    <div class="cover-shimmer shimmer"></div>
                  {/if}
                  <img
                    src={coverFor(item)}
                    alt={item.title}
                    loading="lazy"
                    referrerpolicy="no-referrer"
                    class={[loadedCovers[item.id] && "decoded"]}
                    onload={() => {
                      loadedCovers = { ...loadedCovers, [item.id]: true };
                    }}
                    onerror={() => {
                      brokenCovers = { ...brokenCovers, [item.id]: true };
                      loadedCovers = { ...loadedCovers, [item.id]: true };
                    }}
                  />

                  <span class="format-tag badge badge-dark">{primaryBadge(item)}</span>

                  {#if libraryMap.get(item.id)?.localPath}
                    <span class="saved-dot" title="Saved locally">
                      <Icon name="check" size={11} />
                    </span>
                  {:else if statusLabelFor(item.id)}
                    <span class="status-corner badge badge-dark">{statusLabelFor(item.id)}</span>
                  {/if}

                  <button
                    class={["star-btn", libraryMap.get(item.id)?.favorite && "starred"]}
                    onclick={(e) => onToggleFavorite(item, e)}
                    title={libraryMap.get(item.id)?.favorite ? "Remove from Favorites" : "Add to Favorites"}
                    aria-label={libraryMap.get(item.id)?.favorite ? "Remove from Favorites" : "Add to Favorites"}
                  >
                    <Icon name="star" size={13} filled={Boolean(libraryMap.get(item.id)?.favorite)} />
                  </button>

                  {#if (libraryMap.get(item.id)?.progressPercent ?? 0) > 0}
                    <div
                      class="progress-track"
                      title={`${Math.round(libraryMap.get(item.id)?.progressPercent ?? 0)}% read`}
                    >
                      <div
                        class="progress-fill"
                        style="width: {libraryMap.get(item.id)?.progressPercent ?? 0}%"
                      ></div>
                    </div>
                  {/if}

                  <div class="cover-hover-bar">
                    <button
                      class="hover-action primary-action"
                      onclick={(e) => onQuickRead(item, e)}
                      title={item.kind === "manga" ? "Read chapters" : "Read now"}
                    >
                      <Icon name="eye" size={13} />
                      <span>Read</span>
                    </button>
                    <button
                      class="hover-action"
                      onclick={(e) => onQuickDownload(item, e)}
                      title={item.kind === "manga" ? "Browse volumes & save CBZ" : "Download"}
                    >
                      <Icon name="download" size={13} />
                    </button>
                  </div>
                </div>

                <button class="card-meta" onclick={() => onOpenItem(item)}>
                  <span class="card-title" title={item.title}>{item.title}</span>
                  <span class="card-sub">
                    <span class="card-author">{item.authors[0] || sourceLabel(item.source)}</span>
                    {#if item.year}
                      <span class="dot">·</span>
                      <span>{item.year > 0 ? item.year : `${Math.abs(item.year)} BCE`}</span>
                    {/if}
                  </span>
                  <span class="card-foot">
                    <span class="source-mini">{sourceLabel(item.source)}</span>
                    {#if item.downloads}
                      <span class="dl-mini">{formatNumber(item.downloads)}</span>
                    {:else if item.chapterCount}
                      <span class="dl-mini">{item.chapterCount} ch</span>
                    {/if}
                  </span>
                </button>
              </article>
            {/each}

            {#if isSearching}
              {#each [1, 2, 3, 4] as s (s)}
                <div class="skeleton-card">
                  <div class="skeleton-cover shimmer"></div>
                  <div class="skeleton-line wide shimmer"></div>
                  <div class="skeleton-line short shimmer"></div>
                </div>
              {/each}
            {/if}
          </div>
        {/if}
      {/each}

      {#if activeView === "discover" && hasMore && !isSearching}
        <div class="load-more-wrap">
          <button
            id="load-more-btn"
            class="pill-btn"
            onclick={onLoadMore}
            disabled={loadingMore}
          >
            <Icon name="plus" size={14} />
            <span>{loadingMore ? "Loading more titles…" : "Load More Results"}</span>
          </button>
        </div>
      {/if}
    {/if}
  </div>

  <!-- Clean bottom status bar -->
  <footer class="status-bar glass-bar">
    <div class="status-left">
      <span class="status-count">
        {items.length} {items.length === 1 ? "title" : "titles"}
      </span>
      {#if selectedSources.length > 0}
        <span class="status-sep">·</span>
        <span class="status-filter-note">{selectedSources.map(sourceLabel).join(", ")}</span>
      {/if}
      <span class="status-sep">·</span>
      <button
        id="status-folder-btn"
        class="folder-chip"
        onclick={onPickFolder}
        title="Click to change download folder"
      >
        <Icon name="folder" size={12} />
        <span>{downloadDir}</span>
      </button>
    </div>

    <div class="status-right">
      <button
        class={["status-icon-btn", activeView === "favorites" && "active"]}
        onclick={onToggleFavoritesView}
        title="Filter Favorites (F)"
        aria-label="Filter Favorites"
      >
        <Icon name="star" size={14} filled={activeView === "favorites"} />
      </button>

      <button
        class={["status-icon-btn", groupBySource && "active"]}
        onclick={onToggleGroup}
        title="Group by source (G)"
        aria-label="Group by source"
      >
        <Icon name="layers" size={14} />
      </button>

      {#if viewLayout === "grid"}
        <div class="zoom-control" title="Cover size">
          <Icon name="grid" size={13} />
          <input
            id="gallery-zoom-slider"
            type="range"
            class="folio-slider"
            min="1"
            max="5"
            step="1"
            value={cardScale}
            oninput={(e) => onScaleChange(Number((e.currentTarget as HTMLInputElement).value))}
            aria-label="Cover grid size"
          />
        </div>
      {/if}
    </div>
  </footer>
</section>

<style>
  .gallery-wrap {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  .filter-rail {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 18px 10px;
    flex-shrink: 0;
    flex-wrap: wrap;
  }

  .filter-left,
  .filter-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    min-width: 0;
  }

  .live-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
    border: 1px solid color-mix(in srgb, var(--accent) 28%, transparent);
  }

  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    animation: pulse 900ms ease-in-out infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; transform: scale(1); }
    50% { opacity: 0.4; transform: scale(0.8); }
  }

  .source-chips {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
  }

  .chip {
    height: 26px;
    padding: 0 10px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--muted);
    background: color-mix(in srgb, var(--text) 6%, transparent);
    border: 1px solid transparent;
    transition: all var(--transition-fast);
  }

  .chip:hover {
    color: var(--text);
    background: color-mix(in srgb, var(--text) 10%, transparent);
  }

  .chip.active {
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    border-color: color-mix(in srgb, var(--accent) 34%, transparent);
    font-weight: 600;
  }

  .mature-chip {
    font-weight: 600;
  }

  .mature-chip.active {
    color: var(--warn-text, #f59e0b);
    background: color-mix(in srgb, #f59e0b 16%, transparent);
    border-color: color-mix(in srgb, #f59e0b 38%, transparent);
  }

  .icon-seg {
    padding: 0 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .sort-select {
    height: 30px;
    padding: 0 26px 0 11px;
    font-size: 12px;
    appearance: none;
    background-image: linear-gradient(45deg, transparent 50%, var(--muted) 50%),
      linear-gradient(135deg, var(--muted) 50%, transparent 50%) !important;
    background-position: calc(100% - 13px) 13px, calc(100% - 8px) 13px !important;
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

  .gallery-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 4px 18px 24px;
  }

  .view-banner {
    margin-bottom: 14px;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
  }

  .view-banner h1 {
    font-size: 20px;
    font-weight: 750;
    letter-spacing: -0.02em;
  }

  .view-banner p {
    font-size: 12.5px;
    color: var(--muted);
  }

  /* Continue Reading shelf */
  .continue-section {
    margin-bottom: 18px;
  }

  .section-row-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 9px;
  }

  .section-row-head h2 {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    font-weight: 700;
    color: var(--text);
  }

  .section-sub {
    font-size: 11.5px;
    color: var(--muted);
  }

  .continue-strip {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(268px, 1fr));
    gap: 12px;
  }

  .continue-card {
    display: grid;
    grid-template-columns: 64px 1fr;
    gap: 12px;
    padding: 10px;
    align-items: center;
  }

  .continue-cover {
    aspect-ratio: 2 / 3;
    border-radius: 8px;
    overflow: hidden;
    box-shadow: 0 6px 14px rgba(0, 0, 0, 0.32);
  }

  .continue-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .continue-body {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .continue-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .continue-pct {
    font-size: 11px;
    font-weight: 700;
    color: var(--accent-text);
  }

  .continue-title {
    font-size: 13px;
    font-weight: 650;
    color: var(--text);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .continue-meta {
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .continue-bar {
    height: 4px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 12%, transparent);
    overflow: hidden;
    margin: 2px 0 4px;
  }

  .continue-fill {
    height: 100%;
    background: var(--accent-fill);
    border-radius: 999px;
  }

  .continue-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .mini-resume,
  .mini-details {
    height: 25px;
    padding: 0 10px;
    font-size: 11.5px;
  }

  /* Featured compact glass spotlight */
  .spotlight {
    position: relative;
    overflow: hidden;
    margin-bottom: 18px;
    padding: 16px 20px;
  }

  .spotlight-bg {
    position: absolute;
    inset: -30px;
    background-size: cover;
    background-position: center;
    filter: blur(42px) saturate(1.4);
    opacity: 0.22;
    pointer-events: none;
  }

  .spotlight-inner {
    position: relative;
    z-index: 2;
    display: grid;
    grid-template-columns: 104px 1fr;
    gap: 18px;
    align-items: center;
  }

  .spotlight-cover {
    aspect-ratio: 2 / 3;
    border-radius: 10px;
    overflow: hidden;
    box-shadow: 0 14px 28px -8px rgba(0, 0, 0, 0.55);
    cursor: pointer;
    transition: transform var(--transition-fast);
  }

  .spotlight-cover:hover {
    transform: translateY(-2px);
  }

  .spotlight-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .spotlight-body {
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
  }

  .spot-tags {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .spot-rating {
    font-size: 12px;
    font-weight: 700;
    color: var(--star);
  }

  .spot-title {
    font-size: 19px;
    font-weight: 750;
    letter-spacing: -0.025em;
    line-height: 1.2;
  }

  .spot-desc {
    font-size: 13px;
    color: color-mix(in srgb, var(--text) 82%, var(--muted));
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    max-width: 72ch;
  }

  .spot-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 2px;
    flex-wrap: wrap;
  }

  .group-header {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin: 14px 0 10px;
  }

  .group-header:first-child {
    margin-top: 2px;
  }

  .group-header h2 {
    font-size: 13.5px;
    font-weight: 700;
    letter-spacing: -0.01em;
    color: var(--text);
  }

  .group-count {
    font-size: 12px;
    color: var(--muted);
  }

  /* Dense list view */
  .list-table {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .list-row {
    display: grid;
    grid-template-columns: 46px 1fr auto;
    align-items: center;
    gap: 14px;
    padding: 8px 12px;
    transition: border-color var(--transition-fast), transform var(--transition-fast);
  }

  .list-row:hover {
    border-color: color-mix(in srgb, var(--accent) 44%, transparent);
  }

  .list-thumb {
    width: 46px;
    aspect-ratio: 2 / 3;
    border-radius: 7px;
    overflow: hidden;
    box-shadow: 0 4px 10px rgba(0, 0, 0, 0.3);
  }

  .list-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .list-info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    text-align: left;
    gap: 3px;
    min-width: 0;
  }

  .list-title-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    max-width: 100%;
  }

  .list-title {
    font-size: 13.5px;
    font-weight: 650;
    color: var(--text);
  }

  .list-sub {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
    font-size: 12px;
    color: var(--muted);
  }

  .list-prog {
    color: var(--accent-text);
    font-weight: 600;
  }

  .list-tags {
    display: flex;
    gap: 5px;
    flex-wrap: wrap;
    margin-top: 2px;
  }

  .list-tags span {
    font-size: 10.5px;
    padding: 1px 7px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 6%, transparent);
    color: var(--muted);
  }

  .status-pill {
    background: color-mix(in srgb, var(--ok) 18%, transparent);
    color: var(--ok-text);
  }

  .list-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .list-btn {
    height: 28px;
    padding: 0 12px;
    font-size: 12px;
  }

  .starred-list {
    color: var(--star);
  }

  /* Cover grid */
  .cover-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--card-min, 178px), 1fr));
    gap: 16px 14px;
  }

  .skeleton-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .skeleton-cover {
    aspect-ratio: 2 / 3;
    border-radius: 12px;
  }

  .skeleton-line {
    height: 11px;
    border-radius: 6px;
  }

  .skeleton-line.wide {
    width: 82%;
  }

  .skeleton-line.short {
    width: 54%;
    height: 9px;
  }

  .shimmer {
    background: linear-gradient(
      110deg,
      color-mix(in srgb, var(--text) 7%, transparent) 20%,
      color-mix(in srgb, var(--text) 15%, transparent) 45%,
      color-mix(in srgb, var(--text) 7%, transparent) 70%
    );
    background-size: 220% 100%;
    animation: shimmerMove 1.25s ease-in-out infinite;
  }

  @keyframes shimmerMove {
    0% { background-position: 100% 0; }
    100% { background-position: -100% 0; }
  }

  .book-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  .cover-frame {
    position: relative;
    aspect-ratio: 2 / 3;
    border-radius: 12px;
    overflow: hidden;
    background: var(--surface);
    box-shadow: var(--raised-sm);
    cursor: pointer;
    transition: transform var(--transition-med), box-shadow var(--transition-med);
  }

  .cover-frame::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22);
    pointer-events: none;
    z-index: 4;
  }

  .cover-frame:hover {
    transform: translateY(-3px);
    box-shadow:
      0 14px 28px -10px rgba(0, 0, 0, 0.44),
      0 0 0 1.5px color-mix(in srgb, var(--accent) 68%, transparent);
  }

  .cover-shimmer {
    position: absolute;
    inset: 0;
    z-index: 1;
  }

  .cover-frame img {
    position: relative;
    z-index: 2;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    opacity: 0;
    transition: opacity 220ms ease, transform 320ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .cover-frame img.decoded {
    opacity: 1;
  }

  .cover-frame:hover img {
    transform: scale(1.03);
  }

  .format-tag {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 3;
    transition: opacity var(--transition-fast);
  }

  .cover-frame:hover .format-tag {
    opacity: 0;
  }

  .saved-dot {
    position: absolute;
    top: 8px;
    left: 8px;
    z-index: 3;
    width: 22px;
    height: 22px;
    border-radius: 999px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: color-mix(in srgb, var(--ok) 88%, #000);
    color: #0e1612;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.35);
  }

  .status-corner {
    position: absolute;
    top: 8px;
    left: 8px;
    z-index: 3;
  }

  .star-btn {
    position: absolute;
    top: 8px;
    right: 8px;
    z-index: 3;
    width: 26px;
    height: 26px;
    border-radius: 999px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: rgba(255, 255, 255, 0.88);
    background: rgba(14, 16, 20, 0.58);
    backdrop-filter: blur(8px);
    border: 1px solid rgba(255, 255, 255, 0.14);
    opacity: 0;
    transition: opacity var(--transition-fast), transform var(--transition-fast), color var(--transition-fast);
  }

  .cover-frame:hover .star-btn,
  .star-btn.starred {
    opacity: 1;
  }

  .star-btn.starred {
    color: var(--star);
    background: rgba(14, 16, 20, 0.76);
  }

  .star-btn:hover {
    transform: scale(1.08);
  }

  .progress-track {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 3px;
    background: rgba(0, 0, 0, 0.45);
    z-index: 5;
  }

  .progress-fill {
    height: 100%;
    background: var(--accent-fill);
  }

  .cover-hover-bar {
    position: absolute;
    left: 8px;
    right: 8px;
    bottom: 8px;
    z-index: 5;
    display: flex;
    align-items: center;
    gap: 6px;
    opacity: 0;
    transform: translateY(4px);
    transition: opacity var(--transition-fast), transform var(--transition-fast);
  }

  .cover-frame:hover .cover-hover-bar {
    opacity: 1;
    transform: translateY(0);
  }

  .hover-action {
    height: 28px;
    padding: 0 10px;
    border-radius: 999px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    font-size: 11.5px;
    font-weight: 600;
    color: #f4f6fa;
    background: rgba(18, 20, 25, 0.8);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(255, 255, 255, 0.16);
    transition: transform var(--transition-fast), background var(--transition-fast);
  }

  .hover-action:hover {
    background: rgba(28, 32, 40, 0.94);
  }

  .hover-action.primary-action {
    flex: 1;
    background: var(--accent-fill);
    color: var(--on-accent);
    border-color: transparent;
  }

  .card-meta {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    text-align: left;
    gap: 2px;
    padding: 0 2px;
    min-width: 0;
  }

  .card-title {
    width: 100%;
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .card-sub {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    font-size: 11.5px;
    color: var(--muted);
  }

  .card-author {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .dot {
    opacity: 0.6;
  }

  .card-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    margin-top: 2px;
    font-size: 11px;
    color: var(--muted);
  }

  .source-mini {
    color: var(--accent-text);
    font-weight: 500;
  }

  .load-more-wrap {
    display: flex;
    justify-content: center;
    padding: 20px 0 8px;
  }

  .status-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: 38px;
    padding: 0 18px;
    flex-shrink: 0;
    border-top: 1px solid var(--border);
  }

  .status-left {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
    min-width: 0;
  }

  .status-count {
    color: var(--text);
    font-weight: 600;
    white-space: nowrap;
  }

  .status-filter-note {
    font-size: 11.5px;
    color: var(--accent-text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 180px;
  }

  .folder-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 300px;
    height: 24px;
    padding: 0 9px;
    border-radius: 999px;
    font-size: 11.5px;
    color: var(--muted);
    background: color-mix(in srgb, var(--text) 6%, transparent);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .folder-chip:hover {
    color: var(--text);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }

  .folder-chip span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-family: ui-monospace, monospace;
    font-size: 11px;
  }

  .status-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .status-icon-btn {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    transition: all var(--transition-fast);
  }

  .status-icon-btn:hover {
    color: var(--text);
    background: color-mix(in srgb, var(--text) 8%, transparent);
  }

  .status-icon-btn.active {
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  .zoom-control {
    display: flex;
    align-items: center;
    gap: 7px;
    color: var(--muted);
    padding-left: 6px;
    border-left: 1px solid var(--border);
  }

  .zoom-control input {
    width: 84px;
  }

  .empty-state {
    height: 100%;
    min-height: 320px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    color: var(--muted);
    text-align: center;
    padding: 32px;
  }

  .empty-state h2 {
    font-size: 16px;
    color: var(--text);
    font-weight: 600;
  }
</style>
