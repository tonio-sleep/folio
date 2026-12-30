<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { MediaKind, NavView } from "./types";

  interface Props {
    collapsed: boolean;
    activeView: NavView;
    selectedKind: MediaKind | null;
    activeCollection: string | null;
    continueCount: number;
    libraryCount: number;
    favoritesCount: number;
    collections: { name: string; count: number }[];
    downloadDir: string;
    onNavigate: (view: NavView, kind?: MediaKind | null, collection?: string | null) => void;
    onCreateCollection: (name: string) => void;
    onOpenLocalFile: () => void;
    onPickFolder: () => void;
    onOpenFolder: () => void;
  }

  let {
    collapsed,
    activeView,
    selectedKind,
    activeCollection,
    continueCount,
    libraryCount,
    favoritesCount,
    collections,
    downloadDir,
    onNavigate,
    onCreateCollection,
    onOpenLocalFile,
    onPickFolder,
    onOpenFolder,
  }: Props = $props();

  let addingCollection = $state(false);
  let newColName = $state("");

  function submitCollection() {
    const trimmed = newColName.trim();
    if (trimmed) {
      onCreateCollection(trimmed);
      newColName = "";
    }
    addingCollection = false;
  }
</script>

<aside class={["sidebar", "glass-bar", collapsed && "collapsed"]} aria-label="Library navigation">
  <div class="sb-scroll">
    <div class="sb-group">
      {#if !collapsed}
        <span class="sb-heading">Browse</span>
      {/if}
      <button
        id="sb-discover"
        class={["sb-item", activeView === "discover" && selectedKind === null && "active"]}
        onclick={() => onNavigate("discover", null, null)}
        title="Discover"
      >
        <Icon name="compass" size={15} />
        {#if !collapsed}<span class="sb-label">Discover</span>{/if}
      </button>
      <button
        id="sb-books"
        class={["sb-item", activeView === "discover" && selectedKind === "book" && "active"]}
        onclick={() => onNavigate("discover", "book", null)}
        title="Books"
      >
        <Icon name="book" size={15} />
        {#if !collapsed}<span class="sb-label">Books</span>{/if}
      </button>
      <button
        id="sb-manga"
        class={["sb-item", activeView === "discover" && selectedKind === "manga" && "active"]}
        onclick={() => onNavigate("discover", "manga", null)}
        title="Manga"
      >
        <Icon name="manga" size={15} />
        {#if !collapsed}<span class="sb-label">Manga</span>{/if}
      </button>
      <button
        id="sb-papers"
        class={["sb-item", activeView === "discover" && selectedKind === "paper" && "active"]}
        onclick={() => onNavigate("discover", "paper", null)}
        title="Research Papers"
      >
        <Icon name="layers" size={15} />
        {#if !collapsed}<span class="sb-label">Papers</span>{/if}
      </button>
    </div>

    <div class="sb-group">
      {#if !collapsed}
        <span class="sb-heading">Your Shelf</span>
      {/if}
      <button
        id="sb-continue"
        class={["sb-item", activeView === "continue" && "active"]}
        onclick={() => onNavigate("continue", null, null)}
        title="Continue Reading"
      >
        <Icon name="clock" size={15} />
        {#if !collapsed}
          <span class="sb-label">Continue Reading</span>
          {#if continueCount > 0}<span class="sb-badge">{continueCount}</span>{/if}
        {/if}
      </button>
      <button
        id="sb-library"
        class={["sb-item", activeView === "library" && "active"]}
        onclick={() => onNavigate("library", null, null)}
        title="Library"
      >
        <Icon name="grid" size={15} />
        {#if !collapsed}
          <span class="sb-label">Library</span>
          {#if libraryCount > 0}<span class="sb-badge">{libraryCount}</span>{/if}
        {/if}
      </button>
      <button
        id="sb-favorites"
        class={["sb-item", activeView === "favorites" && "active"]}
        onclick={() => onNavigate("favorites", null, null)}
        title="Favorites"
      >
        <Icon name="star" size={15} filled={activeView === "favorites"} />
        {#if !collapsed}
          <span class="sb-label">Favorites</span>
          {#if favoritesCount > 0}<span class="sb-badge">{favoritesCount}</span>{/if}
        {/if}
      </button>
    </div>

    {#if !collapsed}
      <div class="sb-group">
        <div class="sb-heading-row">
          <span class="sb-heading">Collections</span>
          <button
            class="sb-add-btn"
            onclick={() => (addingCollection = !addingCollection)}
            title="New collection"
            aria-label="New collection"
          >
            <Icon name="plus" size={12} />
          </button>
        </div>

        {#if addingCollection}
          <form
            class="sb-new-col"
            onsubmit={(e) => {
              e.preventDefault();
              submitCollection();
            }}
          >
            <input
              type="text"
              class="inset-field"
              placeholder="Shelf name…"
              bind:value={newColName}
              onkeydown={(e) => e.key === "Escape" && (addingCollection = false)}
            />
          </form>
        {/if}

        {#each collections as col (col.name)}
          <button
            class={["sb-item", activeView === "collection" && activeCollection === col.name && "active"]}
            onclick={() => onNavigate("collection", null, col.name)}
          >
            <Icon name="tag" size={14} />
            <span class="sb-label">{col.name}</span>
            <span class="sb-badge">{col.count}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>

  <div class="sb-footer">
    <button
      id="sb-open-file-btn"
      class="sb-action-btn"
      onclick={onOpenLocalFile}
      title="Open local EPUB, CBZ, PDF, or TXT (Ctrl+O)"
    >
      <Icon name="file-open" size={15} />
      {#if !collapsed}
        <span class="sb-label">Open File</span>
        <span class="kbd">Ctrl+O</span>
      {/if}
    </button>

    {#if !collapsed}
      <div class="sb-folder-box">
        <button class="sb-folder-main" onclick={onPickFolder} title={`Change folder: ${downloadDir}`}>
          <Icon name="folder" size={13} />
          <code>{downloadDir}</code>
        </button>
        <button class="sb-folder-open" onclick={onOpenFolder} title="Open in Explorer" aria-label="Open download folder">
          <Icon name="folder-open" size={13} />
        </button>
      </div>
    {:else}
      <button class="sb-action-btn" onclick={onPickFolder} title={`Download folder: ${downloadDir}`}>
        <Icon name="folder" size={15} />
      </button>
    {/if}
  </div>
</aside>

<style>
  .sidebar {
    width: 218px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--border);
    padding: 10px 10px 12px;
    transition: width 180ms cubic-bezier(0.2, 0.8, 0.2, 1);
    overflow: hidden;
    box-shadow: none;
  }

  .sidebar.collapsed {
    width: 56px;
    padding: 10px 7px 12px;
  }

  .sb-scroll {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .sb-group {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .sb-heading-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-right: 4px;
  }

  .sb-heading {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
    padding: 0 9px 4px;
  }

  .sb-add-btn {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
  }

  .sb-add-btn:hover {
    color: var(--text);
    background: color-mix(in srgb, var(--text) 10%, transparent);
  }

  .sb-new-col {
    padding: 2px 4px 4px;
  }

  .sb-new-col input {
    width: 100%;
    height: 28px;
    padding: 0 10px;
    font-size: 12px;
    outline: none;
  }

  .sb-item {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 33px;
    padding: 0 10px;
    border-radius: 10px;
    font-size: 13px;
    font-weight: 500;
    color: var(--muted);
    text-align: left;
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .sidebar.collapsed .sb-item,
  .sidebar.collapsed .sb-action-btn {
    justify-content: center;
    padding: 0;
  }

  .sb-item:hover {
    color: var(--text);
    background: color-mix(in srgb, var(--text) 7%, transparent);
  }

  .sb-item.active {
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    font-weight: 600;
  }

  .sb-label {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sb-badge {
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    padding: 1px 6px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 7%, transparent);
  }

  .sb-footer {
    padding-top: 10px;
    border-top: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .sb-action-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 10px;
    border-radius: 10px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
    background: color-mix(in srgb, var(--text) 6%, transparent);
    transition: background var(--transition-fast);
  }

  .sb-action-btn:hover {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent-text);
  }

  .sb-folder-box {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 6px 4px 9px;
    border-radius: 9px;
    background: color-mix(in srgb, var(--text) 4.5%, transparent);
    border: 1px solid var(--border);
  }

  .sb-folder-main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    text-align: left;
  }

  .sb-folder-main:hover {
    color: var(--text);
  }

  .sb-folder-main code {
    font-family: ui-monospace, monospace;
    font-size: 10.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sb-folder-open {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    flex-shrink: 0;
  }

  .sb-folder-open:hover {
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }

  @media (max-width: 820px) {
    .sidebar {
      display: none;
    }
  }
</style>
