<script lang="ts">
  import Icon from "./Icon.svelte";
  import { ACCENTS, ACCENT_ORDER, DESIGN_STYLES, THEME_MODES } from "./prefs";
  import {
    SOURCES_META,
    type AccentName,
    type DesignStyle,
    type ReaderMode,
    type Settings,
    type SourceId,
    type ThemeMode,
  } from "./types";

  interface Props {
    settings: Settings;
    onUpdate: (next: Settings) => void;
    onClose: () => void;
  }

  let { settings, onUpdate, onClose }: Props = $props();

  let newFeedName = $state("");
  let newFeedUrl = $state("");
  let activeTab = $state<"appearance" | "sources" | "reader">("appearance");

  function setTheme(theme: ThemeMode) {
    onUpdate({ ...settings, theme });
  }

  function setDesign(design: DesignStyle) {
    onUpdate({ ...settings, design });
  }

  function setAccent(accent: AccentName) {
    onUpdate({ ...settings, accent });
  }

  function toggleSource(id: SourceId) {
    const exists = settings.enabledSources.includes(id);
    const next = exists
      ? settings.enabledSources.filter((s) => s !== id)
      : [...settings.enabledSources, id];
    onUpdate({ ...settings, enabledSources: next.length ? next : [id] });
  }

  function addOpdsFeed() {
    const name = newFeedName.trim();
    const url = newFeedUrl.trim();
    if (!name || !/^https?:\/\//i.test(url)) return;
    onUpdate({
      ...settings,
      opdsFeeds: [
        ...settings.opdsFeeds,
        { id: `opds-${Date.now()}`, name, url, enabled: true },
      ],
    });
    newFeedName = "";
    newFeedUrl = "";
  }

  function removeOpdsFeed(id: string) {
    onUpdate({
      ...settings,
      opdsFeeds: settings.opdsFeeds.filter((f) => f.id !== id),
    });
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="modal-backdrop" onclick={onClose}>
  <div
    class="modal-sheet glass-pop"
    role="dialog"
    aria-modal="true"
    aria-label="Folio Settings"
    onclick={(e) => e.stopPropagation()}
  >
    <div class="sheet-header">
      <h2>Settings</h2>
      <button class="pill-btn icon-only" onclick={onClose} aria-label="Close settings">
        <Icon name="close" size={14} />
      </button>
    </div>

    <div class="seg-group tabs-row">
      <button
        class="seg-btn"
        class:active={activeTab === "appearance"}
        onclick={() => (activeTab = "appearance")}
      >
        Appearance
      </button>
      <button
        class="seg-btn"
        class:active={activeTab === "sources"}
        onclick={() => (activeTab = "sources")}
      >
        Sources &amp; OPDS
      </button>
      <button
        class="seg-btn"
        class:active={activeTab === "reader"}
        onclick={() => (activeTab = "reader")}
      >
        Reader &amp; Downloads
      </button>
    </div>

    {#if activeTab === "appearance"}
      <div class="section">
        <div class="setting-row">
          <div>
            <h3>Design Language</h3>
            <p class="hint">Switch between Lumina's frosted Glass look and tactile Neumorphic surfaces.</p>
          </div>
          <div class="seg-group">
            {#each DESIGN_STYLES as style}
              <button
                id={`design-${style}`}
                class="seg-btn"
                class:active={settings.design === style}
                onclick={() => setDesign(style)}
              >
                {style === "glass" ? "Glass" : "Neumorphic"}
              </button>
            {/each}
          </div>
        </div>

        <div class="setting-row">
          <div>
            <h3>Theme</h3>
            <p class="hint">Follow your system appearance or pin Dark / Light mode.</p>
          </div>
          <div class="seg-group">
            {#each THEME_MODES as mode}
              <button
                id={`theme-${mode}`}
                class="seg-btn"
                class:active={settings.theme === mode}
                onclick={() => setTheme(mode)}
              >
                {mode.charAt(0).toUpperCase() + mode.slice(1)}
              </button>
            {/each}
          </div>
        </div>

        <div class="setting-block">
          <h3>Accent Color</h3>
          <p class="hint">Ten contrast-checked WCAG AA accents across both themes.</p>
          <div class="swatch-grid">
            {#each ACCENT_ORDER as name}
              {@const color = ACCENTS[name].dark.accent}
              <button
                class="swatch"
                class:active={settings.accent === name}
                style="--sw: {color};"
                onclick={() => setAccent(name)}
                title={name}
                aria-label={`Accent ${name}`}
              >
                {#if settings.accent === name}
                  <Icon name="check" size={13} />
                {/if}
              </button>
            {/each}
          </div>
        </div>
      </div>
    {:else if activeTab === "sources"}
      <div class="section">
        <div class="setting-block">
          <h3>Built-in Open Catalogs</h3>
          <p class="hint">All built-in providers use official public or open-access APIs with zero keys required.</p>
          <div class="source-list">
            {#each SOURCES_META as src}
              {@const enabled = settings.enabledSources.includes(src.id)}
              <label class="source-item">
                <input
                  type="checkbox"
                  checked={enabled}
                  onchange={() => toggleSource(src.id)}
                />
                <div class="source-info">
                  <strong>{src.name}</strong>
                  <span>{src.description}</span>
                </div>
              </label>
            {/each}
          </div>
        </div>

        <div class="setting-block">
          <h3>Custom OPDS Catalogs</h3>
          <p class="hint">
            Connect self-hosted libraries (Calibre, Kavita, Komga) or any standard OPDS 1.2 Atom feed.
          </p>

          <div class="opds-form">
            <input
              class="inset-field text-input"
              type="text"
              placeholder="Catalog name (e.g. Home Calibre)"
              bind:value={newFeedName}
            />
            <input
              class="inset-field text-input"
              type="url"
              placeholder="https://example.org/opds"
              bind:value={newFeedUrl}
            />
            <button class="pill-btn primary" onclick={addOpdsFeed}>
              <Icon name="plus" size={14} />
              <span>Add</span>
            </button>
          </div>

          {#if settings.opdsFeeds.length > 0}
            <div class="feed-list">
              {#each settings.opdsFeeds as feed}
                <div class="feed-row">
                  <div class="feed-meta">
                    <Icon name="rss" size={14} />
                    <div>
                      <strong>{feed.name}</strong>
                      <span>{feed.url}</span>
                    </div>
                  </div>
                  <button
                    class="pill-btn icon-only"
                    onclick={() => removeOpdsFeed(feed.id)}
                    aria-label={`Remove ${feed.name}`}
                  >
                    <Icon name="trash" size={13} />
                  </button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    {:else}
      <div class="section">
        <div class="setting-row">
          <div>
            <h3>Default Manga Reader Mode</h3>
            <p class="hint">Choose single-page, double-page spread, or continuous webtoon strip.</p>
          </div>
          <div class="seg-group">
            {#each [["single", "Single"], ["double", "Double"], ["strip", "Strip"]] as [mode, label]}
              <button
                class="seg-btn"
                class:active={settings.readerMode === mode}
                onclick={() => onUpdate({ ...settings, readerMode: mode as ReaderMode })}
              >
                {label}
              </button>
            {/each}
          </div>
        </div>

        <div class="setting-row">
          <div>
            <h3>Right-to-Left Manga Reading</h3>
            <p class="hint">Use traditional Japanese right-to-left page turns in Single &amp; Double views.</p>
          </div>
          <button
            class="pill-btn"
            class:active={settings.readerRtl}
            onclick={() => onUpdate({ ...settings, readerRtl: !settings.readerRtl })}
          >
            {settings.readerRtl ? "RTL Enabled" : "LTR"}
          </button>
        </div>

        <div class="setting-row">
          <div>
            <h3>MangaDex Data Saver</h3>
            <p class="hint">Load compressed pages for faster reading on slower connections.</p>
          </div>
          <button
            class="pill-btn"
            class:active={settings.dataSaver}
            onclick={() => onUpdate({ ...settings, dataSaver: !settings.dataSaver })}
          >
            {settings.dataSaver ? "On" : "Off"}
          </button>
        </div>

        <div class="setting-block">
          <h3>Download Directory (Desktop)</h3>
          <input
            class="inset-field text-input full"
            type="text"
            value={settings.downloadDir}
            onchange={(e) =>
              onUpdate({ ...settings, downloadDir: (e.currentTarget as HTMLInputElement).value })}
          />
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .sheet-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 14px;
  }

  .sheet-header h2 {
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .tabs-row {
    margin-bottom: 18px;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .setting-row > div:first-child {
    flex: 1;
    min-width: 220px;
  }

  .setting-block {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  h3 {
    font-size: 13.5px;
    font-weight: 600;
  }

  .hint {
    font-size: 12px;
    color: var(--muted);
    margin-top: 2px;
  }

  .swatch-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 4px;
  }

  .swatch {
    width: 30px;
    height: 30px;
    border-radius: 999px;
    background: var(--sw);
    color: #141414;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.25);
    transition: transform var(--transition-fast);
  }

  .swatch:hover {
    transform: scale(1.1);
  }

  .swatch.active {
    box-shadow: 0 0 0 2px var(--bg), 0 0 0 4px var(--sw);
  }

  .source-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .source-item {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
    border: 1px solid var(--border);
    cursor: pointer;
  }

  .source-item input {
    margin-top: 3px;
    accent-color: var(--accent-fill);
  }

  .source-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .source-info strong {
    font-size: 13px;
  }

  .source-info span {
    font-size: 11.5px;
    color: var(--muted);
  }

  .opds-form {
    display: grid;
    grid-template-columns: 1fr 1.3fr auto;
    gap: 8px;
  }

  .text-input {
    height: 34px;
    padding: 0 12px;
    font-size: 12.5px;
    outline: none;
  }

  .text-input.full {
    width: 100%;
  }

  .feed-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 6px;
  }

  .feed-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--text) 5%, transparent);
  }

  .feed-meta {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .feed-meta strong {
    display: block;
    font-size: 12.5px;
  }

  .feed-meta span {
    display: block;
    font-size: 11.5px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
