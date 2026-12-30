<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import type { CatalogItem, LibraryEntry } from "./types";

  interface CommandAction {
    id: string;
    group: string;
    title: string;
    subtitle?: string;
    icon: string;
    shortcut?: string;
    run: () => void;
  }

  interface Props {
    libraryEntries: LibraryEntry[];
    recentSearches: string[];
    isDark: boolean;
    isGlass: boolean;
    isMatureOn: boolean;
    onSearchCatalog: (q: string) => void;
    onOpenItem: (item: CatalogItem) => void;
    onOpenLocalFile: () => void;
    onPickFolder: () => void;
    onOpenDownloads: () => void;
    onOpenSettings: () => void;
    onToggleTheme: () => void;
    onToggleDesign: () => void;
    onToggleMature: () => void;
    onClose: () => void;
  }

  let {
    libraryEntries,
    recentSearches,
    isDark,
    isGlass,
    isMatureOn,
    onSearchCatalog,
    onOpenItem,
    onOpenLocalFile,
    onPickFolder,
    onOpenDownloads,
    onOpenSettings,
    onToggleTheme,
    onToggleDesign,
    onToggleMature,
    onClose,
  }: Props = $props();

  let inputVal = $state("");
  let activeIndex = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);

  let commands = $derived.by((): CommandAction[] => {
    const q = inputVal.trim().toLowerCase();
    const list: CommandAction[] = [];

    if (q) {
      list.push({
        id: "run-search",
        group: "Search All Sources",
        title: `Search “${inputVal.trim()}” across Books, MangaDex & arXiv`,
        subtitle: "Supports title, author, ISBN, or pasted MangaDex URL",
        icon: "search",
        shortcut: "Enter",
        run: () => {
          onSearchCatalog(inputVal.trim());
          onClose();
        },
      });
    }

    for (const entry of libraryEntries) {
      const match =
        !q ||
        entry.item.title.toLowerCase().includes(q) ||
        entry.item.authors.some((a) => a.toLowerCase().includes(q));
      if (match) {
        list.push({
          id: `lib:${entry.item.id}`,
          group: "Your Library",
          title: entry.item.title,
          subtitle: `${entry.item.authors[0] ?? entry.item.kind}${entry.progressPercent > 0 ? ` · ${Math.round(entry.progressPercent)}% read` : ""}`,
          icon: entry.item.kind === "manga" ? "manga" : "book",
          run: () => {
            onOpenItem(entry.item);
            onClose();
          },
        });
      }
      if (list.length >= 7) break;
    }

    if (!q && recentSearches.length > 0) {
      for (const term of recentSearches.slice(0, 4)) {
        list.push({
          id: `recent:${term}`,
          group: "Recent Searches",
          title: term,
          icon: "clock",
          run: () => {
            onSearchCatalog(term);
            onClose();
          },
        });
      }
    }

    const actions: CommandAction[] = [
      {
        id: "act-open-file",
        group: "Actions",
        title: "Open Local File (EPUB, CBZ, PDF, TXT)…",
        icon: "file-open",
        shortcut: "Ctrl+O",
        run: () => {
          onClose();
          onOpenLocalFile();
        },
      },
      {
        id: "act-folder",
        group: "Actions",
        title: "Change Download Folder…",
        icon: "folder",
        run: () => {
          onClose();
          onPickFolder();
        },
      },
      {
        id: "act-downloads",
        group: "Actions",
        title: "Open Downloads Drawer",
        icon: "download",
        shortcut: "D",
        run: () => {
          onClose();
          onOpenDownloads();
        },
      },
      {
        id: "act-theme",
        group: "Appearance",
        title: isDark ? "Switch to Light Theme" : "Switch to Dark Theme",
        icon: isDark ? "sun" : "moon",
        run: () => {
          onToggleTheme();
          onClose();
        },
      },
      {
        id: "act-design",
        group: "Appearance",
        title: isGlass ? "Switch to Neumorphic Design" : "Switch to Frosted Glass Design",
        icon: "sliders",
        run: () => {
          onToggleDesign();
          onClose();
        },
      },
      {
        id: "act-mature",
        group: "MangaDex Filter",
        title: isMatureOn ? "Disable 18+ / Erotica MangaDex Filter" : "Enable 18+ / Erotica MangaDex Filter",
        icon: "eye",
        run: () => {
          onToggleMature();
          onClose();
        },
      },
      {
        id: "act-settings",
        group: "Actions",
        title: "Open Settings",
        icon: "settings",
        shortcut: "Ctrl+,",
        run: () => {
          onClose();
          onOpenSettings();
        },
      },
    ];

    for (const act of actions) {
      if (!q || act.title.toLowerCase().includes(q) || act.group.toLowerCase().includes(q)) {
        list.push(act);
      }
    }

    return list;
  });

  $effect(() => {
    inputVal;
    activeIndex = 0;
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      onClose();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      activeIndex = Math.min(commands.length - 1, activeIndex + 1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      activeIndex = Math.max(0, activeIndex - 1);
    } else if (e.key === "Enter") {
      e.preventDefault();
      commands[activeIndex]?.run();
    }
  }

  onMount(() => {
    inputEl?.focus();
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
<div class="modal-backdrop cmd-backdrop" role="presentation" onclick={onClose}>
  <div
    class="cmd-box glass-pop"
    role="dialog"
    aria-modal="true"
    aria-label="Command Palette"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
  >
    <div class="cmd-input-row">
      <Icon name="command" size={16} />
      <input
        id="command-palette-input"
        bind:this={inputEl}
        type="text"
        bind:value={inputVal}
        placeholder="Jump to a book, search any catalog, paste a MangaDex URL, or run a command…"
        onkeydown={handleKeydown}
      />
      <span class="kbd">Esc</span>
    </div>

    <div class="cmd-list">
      {#each commands as cmd, idx (cmd.id)}
        {#if idx === 0 || commands[idx - 1].group !== cmd.group}
          <div class="cmd-group-label">{cmd.group}</div>
        {/if}
        <button
          class={["cmd-row", idx === activeIndex && "active"]}
          onmouseenter={() => (activeIndex = idx)}
          onclick={cmd.run}
        >
          <span class="cmd-icon"><Icon name={cmd.icon} size={15} /></span>
          <span class="cmd-text">
            <strong>{cmd.title}</strong>
            {#if cmd.subtitle}
              <span>{cmd.subtitle}</span>
            {/if}
          </span>
          {#if cmd.shortcut}
            <span class="kbd">{cmd.shortcut}</span>
          {/if}
        </button>
      {/each}
    </div>
  </div>
</div>

<style>
  .cmd-backdrop {
    align-items: flex-start;
    padding-top: min(14vh, 110px);
  }

  .cmd-box {
    width: min(620px, 100%);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    animation: slideUp 150ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .cmd-input-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 16px;
    border-bottom: 1px solid var(--border);
    color: var(--muted);
  }

  .cmd-input-row input {
    flex: 1;
    border: 0;
    background: transparent;
    outline: none;
    font-size: 14.5px;
    color: var(--text);
  }

  .cmd-list {
    max-height: min(56vh, 420px);
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .cmd-group-label {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
    padding: 8px 10px 4px;
  }

  .cmd-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 10px;
    text-align: left;
    color: var(--text);
    transition: background var(--transition-fast);
  }

  .cmd-row.active {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }

  .cmd-icon {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: color-mix(in srgb, var(--text) 7%, transparent);
    color: var(--accent-text);
    flex-shrink: 0;
  }

  .cmd-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .cmd-text strong {
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .cmd-text span {
    font-size: 11.5px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
