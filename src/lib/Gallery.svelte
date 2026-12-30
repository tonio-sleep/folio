<script lang="ts">
  import Icon from "./Icon.svelte";
  import { generateCoverDataUri } from "./coverArt";
  import { formatNumber, sourceLabel } from "./prefs";
  import {
    SOURCES_META,
    type CatalogItem,
    type LibraryEntry,
    type MediaKind,
    type SortOrder,
    type SourceId,
  } from "./types";

  interface Props {
    items: CatalogItem[];
    libraryMap: Map<string, LibraryEntry>;
    activeView: "discover" | "library" | "favorites";
    selectedKind: MediaKind | null;
    selectedSource: SourceId | null;
    sortOrder: SortOrder;
    groupBySource: boolean;
    cardScale: number;
    isSearching: boolean;
    searchQuery: string;
    onSelectKind: (kind: MediaKind | null) => void;
    onSelectSource: (source: SourceId | null) => void;
    onSelectSort: (sort: SortOrder) => void;
    onToggleGroup: () => void;
    onScaleChange: (scale: number) => void;
    onOpenItem: (item: CatalogItem) => void;
    onToggleFavorite: (item: CatalogItem, e: MouseEvent) => void;
    onQuickDownload: (item: CatalogItem, e: MouseEvent) => void;
    onQuickRead: (item: CatalogItem, e: MouseEvent) => void;
    onToggleFavoritesView: () => void;
  }

  let {
    items,
    libraryMap,
    activeView,
    selectedKind,
    selectedSource,
    sortOrder,
    groupBySource,
    cardScale,
    isSearching,
    searchQuery,
    onSelectKind,
    onSelectSource,
    onSelectSort,
    onToggleGroup,
    onScaleChange,
    onOpenItem,
    onToggleFavorite,
    onQuickDownload,
    onQuickRead,
    onToggleFavoritesView,
  }: Props = $props();

  let brokenCovers = $state<Record<string, boolean>>({});

  function coverFor(item: CatalogItem): string {
    if (item.coverUrl && !brokenCovers[item.id]) return item.coverUrl;
    return generateCoverDataUri(item);
  }

  function primaryBadge(item: CatalogItem): string {
    if (item.kind === "manga") return "MANGA";
    const pref = item.formats.find((f) => f.format !== "web");
    if (pref) return pref.format.toUpperCase();
    return item.kind.toUpperCase();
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
</script>

<section class="gallery-wrap">
  <div class="filter-rail">
    <div class="filter-left">
      <div class="seg-group" role="tablist" aria-label="Media type">
        <button
          id="filter-kind-all"
          class="seg-btn"
          class:active={selectedKind === null}
          onclick={() => onSelectKind(null)}
        >
          All
        </button>
        <button
          id="filter-kind-book"
          class="seg-btn"
          class:active={selectedKind === "book"}
          onclick={() => onSelectKind("book")}
        >
          Books
        </button>
        <button
          id="filter-kind-manga"
          class="seg-btn"
          class:active={selectedKind === "manga"}
          onclick={() => onSelectKind("manga")}
        >
          Manga
        </button>
        <button
          id="filter-kind-paper"
          class="seg-btn"
          class:active={selectedKind === "paper"}
          onclick={() => onSelectKind("paper")}
        >
          Papers
        </button>
      </div>

      {#if activeView === "discover"}
        <div class="source-chips" role="group" aria-label="Catalog sources">
          <button
            class="chip"
            class:active={selectedSource === null}
            onclick={() => onSelectSource(null)}
          >
            All Sources
          </button>
          {#each SOURCES_META as src}
            <button
              class="chip"
              class:active={selectedSource === src.id}
              onclick={() => onSelectSource(selectedSource === src.id ? null : src.id)}
              title={src.description}
            >
              {src.shortName}
            </button>
          {/each}
        </div>
      {/if}
    </div>

    <div class="filter-right">
      <label class="sort-wrap">
        <span class="sr-only">Sort order</span>
        <select
          id="sort-select"
          class="sort-select pill-btn"
          value={sortOrder}
          onchange={(e) => onSelectSort((e.currentTarget as HTMLSelectElement).value as SortOrder)}
        >
          <option value="relevance">Relevance</option>
          <option value="popular">Most Popular</option>
          <option value="recent">Recently Updated</option>
          <option value="year-desc">Newest Year</option>
          <option value="title-asc">Title A–Z</option>
        </select>
      </label>
    </div>
  </div>

  <div class="gallery-scroll">
    {#if isSearching && items.length === 0}
      <div class="empty-state">
        <div class="spinner"></div>
        <p>Searching open catalogs…</p>
      </div>
    {:else if items.length === 0}
      <div class="empty-state">
        <Icon name="book" size={32} />
        <h2>No titles match right now</h2>
        <p>
          {#if activeView === "favorites"}
            Star any book or manga to pin it to your Favorites shelf.
          {:else if activeView === "library"}
            Download a book or open a manga chapter to build your local library.
          {:else}
            Try another title, author, or switch source filters above.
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

        <div class="cover-grid" style="--card-min: {minCardWidth}px;">
          {#each group.items as item (item.id)}
            {@const entry = libraryMap.get(item.id)}
            {@const isFav = Boolean(entry?.favorite)}
            <article class="book-card">
              <div
                class="cover-frame"
                role="button"
                tabindex="0"
                onclick={() => onOpenItem(item)}
                onkeydown={(e) => e.key === "Enter" && onOpenItem(item)}
              >
                <img
                  src={coverFor(item)}
                  alt={item.title}
                  loading="lazy"
                  onerror={() => {
                    brokenCovers = { ...brokenCovers, [item.id]: true };
                  }}
                />

                <span class="format-tag badge badge-dark">{primaryBadge(item)}</span>

                <button
                  class="star-btn"
                  class:starred={isFav}
                  onclick={(e) => onToggleFavorite(item, e)}
                  title={isFav ? "Remove from Favorites" : "Add to Favorites"}
                  aria-label={isFav ? "Remove from Favorites" : "Add to Favorites"}
                >
                  <Icon name="star" size={13} filled={isFav} />
                </button>

                {#if entry && entry.progressPercent > 0}
                  <div class="progress-track" title={`${Math.round(entry.progressPercent)}% read`}>
                    <div class="progress-fill" style="width: {entry.progressPercent}%"></div>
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
                    title={item.kind === "manga" ? "Browse & save CBZ" : "Download"}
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
        </div>
      {/each}
    {/if}
  </div>

  <!-- Lumina-style clean bottom status & gallery control bar -->
  <footer class="status-bar glass-bar">
    <div class="status-left">
      <span class="status-count">
        {items.length} {items.length === 1 ? "title" : "titles"}
      </span>
      <span class="status-sep">·</span>
      <span class="status-hint">
        {#if searchQuery.trim()}
          Results for “{searchQuery.trim()}”
        {:else if activeView === "library"}
          Local Library &amp; Reading History
        {:else if activeView === "favorites"}
          Starred Favorites
        {:else}
          Open Books, Papers &amp; MangaDex
        {/if}
      </span>
    </div>

    <div class="status-right">
      <button
        class="status-icon-btn"
        class:active={activeView === "favorites"}
        onclick={onToggleFavoritesView}
        title="Filter Favorites (F)"
        aria-label="Filter Favorites"
      >
        <Icon name="star" size={14} filled={activeView === "favorites"} />
      </button>

      <button
        class="status-icon-btn"
        class:active={groupBySource}
        onclick={onToggleGroup}
        title="Group by source (G)"
        aria-label="Group by source"
      >
        <Icon name="layers" size={14} />
      </button>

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
    </div>
  </footer>
</section>

<style>
  .gallery-wrap {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }

  .filter-rail {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 4px 18px 10px;
    flex-shrink: 0;
    flex-wrap: wrap;
  }

  .filter-left {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    min-width: 0;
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

  .sort-select {
    height: 30px;
    padding: 0 26px 0 11px;
    font-size: 12px;
    appearance: none;
    background-image: linear-gradient(45deg, transparent 50%, var(--muted) 50%),
      linear-gradient(135deg, var(--muted) 50%, transparent 50%);
    background-position: calc(100% - 13px) 13px, calc(100% - 8px) 13px;
    background-size: 5px 5px, 5px 5px;
    background-repeat: no-repeat;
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
    padding: 4px 18px 20px;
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

  .cover-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--card-min, 178px), 1fr));
    gap: 16px 14px;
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

  .cover-frame:hover {
    transform: translateY(-3px);
    box-shadow:
      0 14px 28px -10px rgba(0, 0, 0, 0.42),
      0 0 0 1.5px color-mix(in srgb, var(--accent) 65%, transparent);
  }

  .cover-frame img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform 320ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .cover-frame:hover img {
    transform: scale(1.03);
  }

  .format-tag {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 2;
    transition: opacity var(--transition-fast);
  }

  .cover-frame:hover .format-tag {
    opacity: 0;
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
    color: rgba(255, 255, 255, 0.85);
    background: rgba(14, 16, 20, 0.56);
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
    background: rgba(14, 16, 20, 0.74);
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
    z-index: 4;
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
    z-index: 3;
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
    background: rgba(18, 20, 25, 0.78);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(255, 255, 255, 0.16);
    transition: transform var(--transition-fast), background var(--transition-fast);
  }

  .hover-action:hover {
    background: rgba(28, 32, 40, 0.92);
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
  }

  .status-hint {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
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

  .spinner {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: 2.5px solid color-mix(in srgb, var(--accent) 25%, transparent);
    border-top-color: var(--accent);
    animation: spin 750ms linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }
</style>
