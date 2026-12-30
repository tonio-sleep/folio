<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { CatalogItem, Chapter, ReaderMode } from "./types";

  interface Props {
    item: CatalogItem;
    chapter?: Chapter | null;
    chapters?: Chapter[];
    mangaPages: string[];
    bookText: string;
    loading: boolean;
    readerMode: ReaderMode;
    readerRtl: boolean;
    onClose: () => void;
    onSelectChapter: (chapter: Chapter) => void;
    onChangeMode: (mode: ReaderMode) => void;
    onToggleRtl: () => void;
    onProgressChange: (percent: number, page: number) => void;
  }

  let {
    item,
    chapter = null,
    chapters = [],
    mangaPages,
    bookText,
    loading,
    readerMode,
    readerRtl,
    onClose,
    onSelectChapter,
    onChangeMode,
    onToggleRtl,
    onProgressChange,
  }: Props = $props();

  let pageIndex = $state(0);
  let zoomPercent = $state(100);
  let showStrip = $state(true);
  let paperTone = $state<"dark" | "sepia" | "light">("dark");
  let fontSize = $state(17);
  let useSerif = $state(true);

  let isManga = $derived(item.kind === "manga");
  let totalPages = $derived(Math.max(mangaPages.length, 1));
  let paragraphs = $derived(
    bookText
      .split(/\n{2,}/)
      .map((p) => p.trim())
      .filter(Boolean),
  );

  $effect(() => {
    // Reset to first page whenever chapter changes
    chapter?.id;
    pageIndex = 0;
  });

  function goToPage(idx: number) {
    const clamped = Math.max(0, Math.min(totalPages - 1, idx));
    pageIndex = clamped;
    const pct = Math.round(((clamped + 1) / totalPages) * 100);
    onProgressChange(pct, clamped + 1);
  }

  function stepPage(delta: number) {
    const step = readerMode === "double" ? delta * 2 : delta;
    goToPage(pageIndex + step);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      onClose();
    } else if (isManga && readerMode !== "strip") {
      if (e.key === "ArrowRight") stepPage(readerRtl ? -1 : 1);
      else if (e.key === "ArrowLeft") stepPage(readerRtl ? 1 : -1);
      else if (e.key === " ") {
        e.preventDefault();
        stepPage(1);
      } else if (e.key === "+" || e.key === "=") {
        zoomPercent = Math.min(180, zoomPercent + 10);
      } else if (e.key === "-") {
        zoomPercent = Math.max(50, zoomPercent - 10);
      } else if (e.key === "0") {
        zoomPercent = 100;
      }
    }
  }

  function handleBookScroll(e: Event) {
    const el = e.currentTarget as HTMLElement;
    const max = el.scrollHeight - el.clientHeight;
    if (max > 0) {
      const pct = Math.min(100, Math.max(1, Math.round((el.scrollTop / max) * 100)));
      onProgressChange(pct, Math.max(1, Math.round(pct / 5)));
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="reader-overlay" data-paper={paperTone}>
  <!-- Floating Lumina-style glass header pills -->
  <header class="reader-top">
    <button id="reader-back-btn" class="pill-btn glass-pill" onclick={onClose}>
      <Icon name="back" size={14} />
      <span>Back</span>
    </button>

    <div class="title-pill glass-pill">
      <span class="r-title">{item.title}</span>
      {#if isManga && chapter}
        <span class="r-sep">·</span>
        {#if chapters.length > 1}
          <select
            class="ch-select"
            value={chapter.id}
            onchange={(e) => {
              const found = chapters.find((c) => c.id === (e.currentTarget as HTMLSelectElement).value);
              if (found) onSelectChapter(found);
            }}
            aria-label="Select chapter"
          >
            {#each chapters as c}
              <option value={c.id}>Ch. {c.chapter ?? "?"}{c.title ? ` — ${c.title}` : ""}</option>
            {/each}
          </select>
        {:else}
          <span class="r-ch">Ch. {chapter.chapter ?? "1"}</span>
        {/if}
      {/if}
    </div>

    <div class="reader-top-right">
      {#if isManga}
        <div class="seg-group glass-pill">
          <button
            class="seg-btn"
            class:active={readerMode === "single"}
            onclick={() => onChangeMode("single")}
          >
            Single
          </button>
          <button
            class="seg-btn"
            class:active={readerMode === "double"}
            onclick={() => onChangeMode("double")}
          >
            Double
          </button>
          <button
            class="seg-btn"
            class:active={readerMode === "strip"}
            onclick={() => onChangeMode("strip")}
          >
            Strip
          </button>
        </div>
        <button
          class="pill-btn glass-pill"
          onclick={onToggleRtl}
          title="Toggle Manga reading direction"
        >
          {readerRtl ? "RTL ←" : "LTR →"}
        </button>
      {:else}
        <div class="seg-group glass-pill">
          <button
            class="seg-btn"
            class:active={paperTone === "dark"}
            onclick={() => (paperTone = "dark")}
          >
            Night
          </button>
          <button
            class="seg-btn"
            class:active={paperTone === "sepia"}
            onclick={() => (paperTone = "sepia")}
          >
            Sepia
          </button>
          <button
            class="seg-btn"
            class:active={paperTone === "light"}
            onclick={() => (paperTone = "light")}
          >
            Paper
          </button>
        </div>
      {/if}
    </div>
  </header>

  <!-- Main stage -->
  <main class="reader-stage" onscroll={!isManga ? handleBookScroll : undefined}>
    {#if loading}
      <div class="reader-loading">Loading pages…</div>
    {:else if isManga}
      {#if readerMode === "strip"}
        <div class="manga-strip" style="width: min({zoomPercent * 7.8}px, 100%);">
          {#each mangaPages as src, i}
            <img src={src} alt={`Page ${i + 1}`} loading="lazy" />
          {/each}
        </div>
      {:else}
        <div class="manga-paged">
          <button
            class="edge-tap left"
            onclick={() => stepPage(readerRtl ? 1 : -1)}
            aria-label="Previous page"
          ></button>

          <div
            class="spread-wrap"
            class:double={readerMode === "double"}
            style="transform: scale({zoomPercent / 100});"
          >
            {#if readerMode === "double" && pageIndex + 1 < mangaPages.length}
              {#if readerRtl}
                <img src={mangaPages[pageIndex + 1]} alt={`Page ${pageIndex + 2}`} />
                <img src={mangaPages[pageIndex]} alt={`Page ${pageIndex + 1}`} />
              {:else}
                <img src={mangaPages[pageIndex]} alt={`Page ${pageIndex + 1}`} />
                <img src={mangaPages[pageIndex + 1]} alt={`Page ${pageIndex + 2}`} />
              {/if}
            {:else if mangaPages[pageIndex]}
              <img src={mangaPages[pageIndex]} alt={`Page ${pageIndex + 1}`} />
            {/if}
          </div>

          <button
            class="edge-tap right"
            onclick={() => stepPage(readerRtl ? -1 : 1)}
            aria-label="Next page"
          ></button>
        </div>
      {/if}
    {:else}
      <article
        class="ebook-column"
        class:serif={useSerif}
        style="font-size: {fontSize}px;"
      >
        <header class="ebook-head">
          <h1>{item.title}</h1>
          {#if item.authors.length > 0}
            <p class="ebook-author">{item.authors.join(", ")}</p>
          {/if}
        </header>
        {#each paragraphs as para}
          <p>{para}</p>
        {/each}
      </article>
    {/if}
  </main>

  <!-- Lumina-style floating glass bottom dock with filmstrip / typography controls -->
  <footer class="reader-dock-wrap">
    <div class="reader-dock glass-pop">
      {#if isManga}
        {#if showStrip && mangaPages.length > 1}
          <div class="filmstrip">
            {#each mangaPages as src, i}
              <button
                class="thumb"
                class:active={i === pageIndex}
                onclick={() => goToPage(i)}
                title={`Page ${i + 1}`}
              >
                <img src={src} alt={`Thumbnail ${i + 1}`} loading="lazy" />
              </button>
            {/each}
          </div>
        {/if}

        <div class="dock-controls">
          <div class="dock-group">
            <button class="dock-btn" onclick={() => stepPage(-1)} aria-label="Previous">
              <Icon name="chevron-left" size={15} />
            </button>
            <span class="page-counter">{pageIndex + 1} / {totalPages}</span>
            <button class="dock-btn" onclick={() => stepPage(1)} aria-label="Next">
              <Icon name="chevron-right" size={15} />
            </button>
          </div>

          <div class="dock-group">
            <button
              class="dock-btn"
              onclick={() => (zoomPercent = Math.max(50, zoomPercent - 10))}
              aria-label="Zoom out"
            >
              <Icon name="minus" size={14} />
            </button>
            <button class="zoom-label" onclick={() => (zoomPercent = 100)}>
              {zoomPercent}%
            </button>
            <button
              class="dock-btn"
              onclick={() => (zoomPercent = Math.min(180, zoomPercent + 10))}
              aria-label="Zoom in"
            >
              <Icon name="plus" size={14} />
            </button>
          </div>

          <div class="dock-group">
            <button
              class="dock-btn"
              class:active-icon={showStrip}
              onclick={() => (showStrip = !showStrip)}
              title="Toggle page filmstrip"
              aria-label="Toggle filmstrip"
            >
              <Icon name="layers" size={14} />
            </button>
          </div>
        </div>
      {:else}
        <div class="dock-controls">
          <div class="dock-group">
            <button
              class="dock-btn"
              onclick={() => (fontSize = Math.max(13, fontSize - 1))}
              aria-label="Decrease font size"
            >
              A−
            </button>
            <span class="page-counter">{fontSize}px</span>
            <button
              class="dock-btn"
              onclick={() => (fontSize = Math.min(26, fontSize + 1))}
              aria-label="Increase font size"
            >
              A+
            </button>
          </div>

          <div class="dock-group">
            <button
              class="pill-btn"
              style="height: 26px; font-size: 11.5px;"
              onclick={() => (useSerif = !useSerif)}
            >
              {useSerif ? "Serif" : "Sans"}
            </button>
          </div>
        </div>
      {/if}
    </div>
  </footer>
</div>

<style>
  .reader-overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    flex-direction: column;
    background: #0d0f13;
    color: #eef0f4;
  }

  .reader-overlay[data-paper="sepia"] {
    background: #f5efe2;
    color: #2b2419;
  }

  .reader-overlay[data-paper="light"] {
    background: #f8f9fb;
    color: #17191e;
  }

  .reader-top {
    position: absolute;
    top: 12px;
    left: 16px;
    right: 16px;
    z-index: 15;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    pointer-events: none;
  }

  .reader-top > * {
    pointer-events: auto;
  }

  .glass-pill {
    background: rgba(22, 25, 30, 0.78) !important;
    color: #f0f2f6 !important;
    backdrop-filter: blur(18px) saturate(1.4);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: 0 8px 22px rgba(0, 0, 0, 0.35);
  }

  .title-pill {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 14px;
    border-radius: 999px;
    font-size: 12.5px;
    font-weight: 600;
    max-width: 44vw;
  }

  .r-title {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .r-sep {
    opacity: 0.5;
  }

  .ch-select {
    background: transparent;
    border: 0;
    color: var(--accent);
    font-weight: 600;
    font-size: 12.5px;
    outline: none;
    cursor: pointer;
    max-width: 190px;
  }

  .ch-select option {
    background: #1b1e24;
    color: #f0f2f6;
  }

  .reader-top-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .reader-stage {
    flex: 1;
    overflow-y: auto;
    display: flex;
    justify-content: center;
    padding: 64px 20px 136px;
  }

  .reader-loading {
    align-self: center;
    color: var(--muted);
  }

  .manga-paged {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .spread-wrap {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    max-height: calc(100vh - 190px);
    transition: transform 150ms ease;
  }

  .spread-wrap img {
    max-height: calc(100vh - 195px);
    max-width: 90vw;
    border-radius: 6px;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.6);
    object-fit: contain;
  }

  .spread-wrap.double img {
    max-width: 45vw;
  }

  .edge-tap {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 28%;
    z-index: 5;
    cursor: pointer;
  }

  .edge-tap.left {
    left: 0;
  }

  .edge-tap.right {
    right: 0;
  }

  .manga-strip {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: center;
  }

  .manga-strip img {
    width: 100%;
    border-radius: 6px;
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.4);
  }

  .ebook-column {
    width: min(68ch, 100%);
    line-height: 1.78;
    padding: 16px 0 40px;
  }

  .ebook-column.serif {
    font-family: Georgia, "Iowan Old Style", "Palatino Linotype", serif;
  }

  .ebook-head {
    margin-bottom: 28px;
    padding-bottom: 16px;
    border-bottom: 1px solid currentColor;
    border-bottom-color: color-mix(in srgb, currentColor 14%, transparent);
  }

  .ebook-head h1 {
    font-size: 1.7em;
    line-height: 1.25;
    margin-bottom: 6px;
  }

  .ebook-author {
    opacity: 0.72;
    font-size: 0.92em;
  }

  .ebook-column p {
    margin-bottom: 1.15em;
  }

  .reader-dock-wrap {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 14px;
    display: flex;
    justify-content: center;
    pointer-events: none;
    z-index: 20;
    padding: 0 16px;
  }

  .reader-dock {
    pointer-events: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 14px;
    border-radius: 16px;
    background: rgba(20, 23, 28, 0.84) !important;
    color: #f0f2f6;
    border: 1px solid rgba(255, 255, 255, 0.14);
    max-width: min(760px, 100%);
  }

  .filmstrip {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow-x: auto;
    padding: 2px 0;
  }

  .thumb {
    width: 34px;
    height: 46px;
    border-radius: 6px;
    overflow: hidden;
    flex-shrink: 0;
    opacity: 0.56;
    border: 2px solid transparent;
    transition: opacity 140ms ease, border-color 140ms ease, transform 140ms ease;
  }

  .thumb:hover {
    opacity: 0.9;
  }

  .thumb.active {
    opacity: 1;
    border-color: var(--accent);
    transform: translateY(-1px);
  }

  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .dock-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
  }

  .dock-group {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .dock-btn {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: #d8dde6;
    font-size: 12px;
    font-weight: 600;
  }

  .dock-btn:hover {
    background: rgba(255, 255, 255, 0.12);
    color: #ffffff;
  }

  .dock-btn.active-icon {
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }

  .page-counter,
  .zoom-label {
    font-size: 12px;
    font-weight: 600;
    min-width: 44px;
    text-align: center;
    color: #eef1f6;
  }
</style>
