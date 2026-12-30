<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { ThemeMode } from "./types";

  const QUICK_GENRES = [
    "Fantasy",
    "Sci-Fi",
    "Seinen",
    "Philosophy",
    "Classic",
    "Horror",
    "AI / ML",
    "Romance",
  ];

  interface Props {
    searchQuery: string;
    isSearching: boolean;
    recentSearches: string[];
    sidebarCollapsed: boolean;
    activeDownloadsCount: number;
    theme: ThemeMode;
    onSearchInput: (value: string) => void;
    onSearchSubmit: () => void;
    onSelectQuickQuery: (q: string) => void;
    onClearRecentSearches: () => void;
    onGoHome: () => void;
    onToggleSidebar: () => void;
    onOpenCommandPalette: () => void;
    onToggleTheme: () => void;
    onOpenDownloads: () => void;
    onOpenSettings: () => void;
    onOpenShortcuts: () => void;
    searchInputEl?: HTMLInputElement | null;
  }

  let {
    searchQuery = $bindable(),
    isSearching,
    recentSearches,
    sidebarCollapsed,
    activeDownloadsCount,
    theme,
    onSearchInput,
    onSearchSubmit,
    onSelectQuickQuery,
    onClearRecentSearches,
    onGoHome,
    onToggleSidebar,
    onOpenCommandPalette,
    onToggleTheme,
    onOpenDownloads,
    onOpenSettings,
    onOpenShortcuts,
    searchInputEl = $bindable(null),
  }: Props = $props();

  let searchFocused = $state(false);
  let blurTimer: ReturnType<typeof setTimeout> | null = null;

  function handleFocus() {
    if (blurTimer) clearTimeout(blurTimer);
    searchFocused = true;
  }

  function handleBlur() {
    blurTimer = setTimeout(() => {
      searchFocused = false;
    }, 160);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      searchFocused = false;
      onSearchSubmit();
    } else if (e.key === "Escape") {
      if (searchQuery) {
        searchQuery = "";
        onSearchInput("");
      }
      searchFocused = false;
      searchInputEl?.blur();
    }
  }

  function pickSuggestion(term: string) {
    searchFocused = false;
    onSelectQuickQuery(term);
  }
</script>

<header class="topbar">
  <div class="topbar-left">
    <button
      id="sidebar-toggle-btn"
      class={["pill-btn", "icon-only", !sidebarCollapsed && "active"]}
      onclick={onToggleSidebar}
      title="Toggle sidebar ([)"
      aria-label="Toggle sidebar"
    >
      <Icon name="sidebar" size={15} />
    </button>

    <button
      id="brand-home-btn"
      class="brand-pill pill-btn"
      onclick={onGoHome}
      title="Folio — Discover"
    >
      <span class="brand-mark">
        <Icon name="book" size={15} />
      </span>
      <span class="brand-name">Folio</span>
      <span class="brand-ver">3.0</span>
    </button>
  </div>

  <div class="topbar-center">
    <div class="search-anchor">
      <div class={["search-pill", "inset-field", isSearching && "searching", searchFocused && "focused"]}>
        <span class={["search-icon", isSearching && "spinning"]}>
          <Icon name="search" size={14} />
        </span>
        <input
          id="global-search-input"
          bind:this={searchInputEl}
          type="text"
          value={searchQuery}
          placeholder="Search titles, authors, ISBN, arXiv, or paste a MangaDex URL…"
          onfocus={handleFocus}
          onblur={handleBlur}
          oninput={(e) => onSearchInput((e.currentTarget as HTMLInputElement).value)}
          onkeydown={handleKeydown}
          aria-label="Search books, manga, authors, papers, or MangaDex URLs"
        />
        {#if isSearching}
          <span class="search-spinner" aria-label="Searching"></span>
        {/if}
        {#if searchQuery}
          <button
            class="clear-btn"
            onclick={() => {
              searchQuery = "";
              onSearchInput("");
            }}
            title="Clear search"
            aria-label="Clear search"
          >
            <Icon name="close" size={13} />
          </button>
        {:else}
          <span class="kbd">/</span>
        {/if}
      </div>

      {#if searchFocused}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <div
          class="search-popover glass-pop"
          role="region"
          aria-label="Search suggestions"
          onmousedown={(e) => e.preventDefault()}
        >
          {#if recentSearches.length > 0}
            <div class="pop-section">
              <div class="pop-head">
                <span>Recent Searches</span>
                <button class="pop-clear" onclick={onClearRecentSearches}>Clear</button>
              </div>
              <div class="pop-chips">
                {#each recentSearches as term (term)}
                  <button class="pop-chip" onclick={() => pickSuggestion(term)}>
                    <Icon name="clock" size={11} />
                    <span>{term}</span>
                  </button>
                {/each}
              </div>
            </div>
          {/if}

          <div class="pop-section">
            <div class="pop-head">
              <span>Quick Topics &amp; Genres</span>
            </div>
            <div class="pop-chips">
              {#each QUICK_GENRES as genre (genre)}
                <button class="pop-chip accent-hover" onclick={() => pickSuggestion(genre)}>
                  {genre}
                </button>
              {/each}
            </div>
          </div>

          <div class="pop-tip">
            <Icon name="manga" size={12} />
            <span>Tip: Paste any <code>mangadex.org/title/…</code> link or ISBN to jump straight to that title.</span>
          </div>
        </div>
      {/if}
    </div>
  </div>

  <div class="topbar-right">
    <button
      id="command-palette-btn"
      class="pill-btn cmd-pill"
      onclick={onOpenCommandPalette}
      title="Command Palette (Ctrl+K)"
    >
      <Icon name="command" size={14} />
      <span class="cmd-label">Commands</span>
      <span class="kbd">Ctrl+K</span>
    </button>

    <button
      id="downloads-btn"
      class="pill-btn icon-only rel-btn"
      onclick={onOpenDownloads}
      title="Downloads (D)"
      aria-label="Downloads"
    >
      <Icon name="download" size={15} />
      {#if activeDownloadsCount > 0}
        <span class="dl-dot">{activeDownloadsCount}</span>
      {/if}
    </button>

    <button
      id="theme-toggle-btn"
      class="pill-btn icon-only"
      onclick={onToggleTheme}
      title="Switch theme"
      aria-label="Switch theme"
    >
      <Icon name={theme === "light" ? "moon" : "sun"} size={15} />
    </button>

    <button
      id="shortcuts-btn"
      class="pill-btn icon-only"
      onclick={onOpenShortcuts}
      title="Keyboard shortcuts (?)"
      aria-label="Keyboard shortcuts"
    >
      <Icon name="keyboard" size={15} />
    </button>

    <button
      id="settings-btn"
      class="pill-btn icon-only"
      onclick={onOpenSettings}
      title="Settings (Ctrl+,)"
      aria-label="Settings"
    >
      <Icon name="settings" size={15} />
    </button>
  </div>
</header>

<style>
  .topbar {
    display: grid;
    grid-template-columns: auto minmax(260px, 560px) auto;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 10px 16px 8px;
    flex-shrink: 0;
    z-index: 30;
    border-bottom: 1px solid var(--border);
  }

  .topbar-left,
  .topbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .brand-pill {
    padding: 0 11px 0 8px;
    gap: 7px;
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--accent-text);
  }

  .brand-name {
    font-weight: 750;
    letter-spacing: -0.02em;
    font-size: 13.5px;
  }

  .brand-ver {
    font-size: 10px;
    font-weight: 700;
    padding: 1px 6px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent-text);
  }

  .topbar-center {
    width: 100%;
    display: flex;
    justify-content: center;
  }

  .search-anchor {
    position: relative;
    width: 100%;
  }

  .search-pill {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 35px;
    padding: 0 10px 0 12px;
    transition: box-shadow 180ms ease;
  }

  .search-pill.searching,
  .search-pill.focused {
    box-shadow:
      var(--inset-sm),
      0 0 0 1.5px color-mix(in srgb, var(--accent) 52%, transparent);
  }

  .search-icon {
    display: inline-flex;
    color: var(--muted);
    flex-shrink: 0;
  }

  .search-icon.spinning {
    color: var(--accent-text);
  }

  .search-spinner {
    width: 13px;
    height: 13px;
    border-radius: 50%;
    border: 2px solid color-mix(in srgb, var(--accent) 28%, transparent);
    border-top-color: var(--accent);
    animation: spin 650ms linear infinite;
    flex-shrink: 0;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .search-pill input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    outline: none;
    font-size: 13px;
    color: var(--text);
  }

  .search-pill input::placeholder {
    color: var(--muted);
  }

  .clear-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border-radius: 999px;
    color: var(--muted);
  }

  .clear-btn:hover {
    background: color-mix(in srgb, var(--text) 10%, transparent);
    color: var(--text);
  }

  .search-popover {
    position: absolute;
    top: calc(100% + 8px);
    left: 0;
    right: 0;
    z-index: 45;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    animation: slideUp 140ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .pop-section {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .pop-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }

  .pop-clear {
    font-size: 11px;
    font-weight: 600;
    color: var(--accent-text);
    text-transform: none;
    letter-spacing: 0;
  }

  .pop-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .pop-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding: 0 10px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 500;
    color: var(--text);
    background: color-mix(in srgb, var(--text) 7%, transparent);
    border: 1px solid var(--border);
    transition: all var(--transition-fast);
  }

  .pop-chip:hover {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    border-color: color-mix(in srgb, var(--accent) 40%, transparent);
    color: var(--accent-text);
  }

  .pop-tip {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11.5px;
    color: var(--muted);
    padding-top: 8px;
    border-top: 1px solid var(--border);
  }

  .pop-tip code {
    font-family: ui-monospace, monospace;
    font-size: 11px;
    color: var(--accent-text);
  }

  .cmd-pill {
    padding: 0 10px;
    gap: 7px;
    font-size: 12px;
  }

  .cmd-label {
    color: var(--muted);
  }

  .rel-btn {
    position: relative;
  }

  .dl-dot {
    position: absolute;
    top: -3px;
    right: -3px;
    min-width: 16px;
    height: 16px;
    padding: 0 4px;
    border-radius: 999px;
    background: var(--accent-fill);
    color: var(--on-accent);
    font-size: 10px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  @media (max-width: 940px) {
    .cmd-label {
      display: none;
    }
  }

  @media (max-width: 820px) {
    .topbar {
      grid-template-columns: 1fr auto;
      grid-template-rows: auto auto;
    }
    .topbar-center {
      grid-column: 1 / -1;
      order: 3;
    }
  }
</style>
