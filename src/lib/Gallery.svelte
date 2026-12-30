<script lang="ts">
  import Icon from "./Icon.svelte";
  import { generateCoverDataUri } from "./coverArt";
  import { formatNumber, resolveCoverUrl, sourceLabel } from "./prefs";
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
    searchProgressText: string;
    downloadDir: string;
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
    onPickFolder: () => void;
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
    searchProgressText,
    downloadDir,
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
    activeView === "discover" && !searchQuery.trim() && !selectedSource && items.length > 0,
  );
  let spotlightItem = $derived(showSpotlight ? items[0] : null);
  let spotlightCover = $derived(spotlightItem ? coverFor(spotlightItem) : "");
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
            class={["chip", selectedSource === null && "active"]}
            onclick={() => onSelectSource(null)}
          >
            All Sources
          </button>
          {#each SOURCES_META as src}
            <button
              class={["chip", selectedSource === src.id && "active"]}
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
      {#if isSearching && searchProgressText}
        <span class="live-pill">
          <span class="live-dot"></span>
          {searchProgressText}
        </span>
      {/if}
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
            <p class="spot-desc">{spotlightItem.description || "Open-access edition ready to read or download."}</p>
            <div class="spot-actions">
              <button
                class="pill-btn primary"
                onclick={(e) => onQuickRead(spotlightItem, e)}
              >
                <Icon name="eye" size={14} />
                <span>{spotlightItem.kind === "manga" ? "Read Now" : "Open Reader"}</span>
              </button>
              <button
                class="pill-btn"
                onclick={() => onOpenItem(spotlightItem)}
              >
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
          {:else if activeView === "library"}
            Download a book, chapter, or full volume to build your local library.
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
                  <div class="progress-track" title={`${Math.round(libraryMap.get(item.id)?.progressPercent ?? 0)}% read`}>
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
      {/each}
    {/if}
  </div>

  <!-- Lumina-style clean bottom status bar with direct download folder chooser -->
  <footer class="status-bar glass-bar">
    <div class="status-left">
      <span class="status-count">
        {items.length} {items.length === 1 ? "title" : "titles"}
      </span>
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

  .filter-left,
  .filter-right {
    display: flex;
    align-items: center;
    gap: 10px;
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
    grid-template-columns: 108px 1fr;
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
    font-size: 20px;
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

  .cover-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--card-min, 178px), 1fr));
    gap: 16px 14px;
  }

  /* Shimmer skeletons */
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

  .folder-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 340px;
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
