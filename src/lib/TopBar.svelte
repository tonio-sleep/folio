<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { ThemeMode } from "./types";

  interface Props {
    searchQuery: string;
    isSearching: boolean;
    activeView: "discover" | "library" | "favorites";
    libraryCount: number;
    favoritesCount: number;
    activeDownloadsCount: number;
    theme: ThemeMode;
    onSearchInput: (value: string) => void;
    onSearchSubmit: () => void;
    onViewChange: (view: "discover" | "library" | "favorites") => void;
    onToggleTheme: () => void;
    onOpenDownloads: () => void;
    onOpenSettings: () => void;
    onOpenShortcuts: () => void;
    searchInputEl?: HTMLInputElement | null;
  }

  let {
    searchQuery = $bindable(),
    isSearching,
    activeView,
    libraryCount,
    favoritesCount,
    activeDownloadsCount,
    theme,
    onSearchInput,
    onSearchSubmit,
    onViewChange,
    onToggleTheme,
    onOpenDownloads,
    onOpenSettings,
    onOpenShortcuts,
    searchInputEl = $bindable(null),
  }: Props = $props();

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      onSearchSubmit();
    } else if (e.key === "Escape") {
      if (searchQuery) {
        searchQuery = "";
        onSearchInput("");
      }
      searchInputEl?.blur();
    }
  }
</script>

<header class="topbar">
  <div class="topbar-left">
    <button
      id="brand-home-btn"
      class="brand-pill pill-btn"
      onclick={() => onViewChange("discover")}
      title="Folio — Discover"
    >
      <span class="brand-mark">
        <Icon name="book" size={15} />
      </span>
      <span class="brand-name">Folio</span>
    </button>

    <nav class="seg-group nav-seg" aria-label="Primary views">
      <button
        id="nav-discover"
        class={["seg-btn", activeView === "discover" && "active"]}
        onclick={() => onViewChange("discover")}
      >
        Discover
      </button>
      <button
        id="nav-library"
        class={["seg-btn", activeView === "library" && "active"]}
        onclick={() => onViewChange("library")}
      >
        Library
        {#if libraryCount > 0}
          <span class="nav-count">{libraryCount}</span>
        {/if}
      </button>
      <button
        id="nav-favorites"
        class={["seg-btn", activeView === "favorites" && "active"]}
        onclick={() => onViewChange("favorites")}
      >
        Favorites
        {#if favoritesCount > 0}
          <span class="nav-count">{favoritesCount}</span>
        {/if}
      </button>
    </nav>
  </div>

  <div class="topbar-center">
    <div class={["search-pill", "inset-field", isSearching && "searching"]}>
      <span class={["search-icon", isSearching && "spinning"]}>
        <Icon name="search" size={14} />
      </span>
      <input
        id="global-search-input"
        bind:this={searchInputEl}
        type="text"
        value={searchQuery}
        placeholder="Search books, manga, authors, ISBN, or arXiv…"
        oninput={(e) => onSearchInput((e.currentTarget as HTMLInputElement).value)}
        onkeydown={handleKeydown}
        aria-label="Search books, manga, authors, or papers"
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
  </div>

  <div class="topbar-right">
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
    grid-template-columns: auto minmax(220px, 520px) auto;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 12px 18px 8px;
    flex-shrink: 0;
    z-index: 20;
  }

  .topbar-left,
  .topbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .brand-pill {
    padding: 0 13px 0 9px;
    gap: 7px;
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    color: var(--accent-text);
  }

  .brand-name {
    font-weight: 700;
    letter-spacing: -0.02em;
    font-size: 13.5px;
  }

  .nav-count {
    margin-left: 4px;
    font-size: 11px;
    color: var(--muted);
    font-weight: 600;
  }

  .topbar-center {
    width: 100%;
    display: flex;
    justify-content: center;
  }

  .search-pill {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 34px;
    padding: 0 10px 0 12px;
    transition: box-shadow 180ms ease;
  }

  .search-pill.searching {
    box-shadow:
      var(--inset-sm),
      0 0 0 1px color-mix(in srgb, var(--accent) 45%, transparent);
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

  @media (max-width: 860px) {
    .topbar {
      grid-template-columns: 1fr auto;
      grid-template-rows: auto auto;
    }
    .topbar-center {
      grid-column: 1 / -1;
      order: 3;
    }
    .nav-seg {
      display: none;
    }
  }
</style>
