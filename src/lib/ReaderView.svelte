<script lang="ts">
  import Icon from "./Icon.svelte";
  import type {
    BookContent,
    Bookmark,
    CatalogItem,
    Chapter,
    FitMode,
    ReaderMode,
  } from "./types";

  type PaperTheme = "obsidian" | "slate" | "sepia" | "paper";
  type FontFamily = "serif" | "sans" | "mono";

  interface SearchHit {
    chapterIdx: number;
    chapterTitle: string;
    paragraphIdx: number;
    snippet: string;
  }

  interface Props {
    item: CatalogItem;
    chapter?: Chapter | null;
    chapters?: Chapter[];
    mangaPages: string[];
    bookContent: BookContent | null;
    bookmarks: Bookmark[];
    initialPage?: number | null;
    initialBookChapter?: number | null;
    loading: boolean;
    readerMode: ReaderMode;
    readerRtl: boolean;
    invertReaderArrows?: boolean;
    onClose: () => void;
    onSelectChapter: (chapter: Chapter) => void;
    onChangeMode: (mode: ReaderMode) => void;
    onToggleRtl: () => void;
    onToggleInvertArrows?: () => void;
    onAddBookmark: (
      label: string,
      chapterId?: string | null,
      chapterIndex?: number | null,
      page?: number | null,
    ) => void;
    onRemoveBookmark: (bookmarkId: string) => void;
    onJumpBookmark: (bm: Bookmark) => void;
    onProgressChange: (percent: number, page: number) => void;
  }

  let {
    item,
    chapter = null,
    chapters = [],
    mangaPages,
    bookContent,
    bookmarks,
    initialPage = null,
    initialBookChapter = null,
    loading,
    readerMode,
    readerRtl,
    invertReaderArrows = false,
    onClose,
    onSelectChapter,
    onChangeMode,
    onToggleRtl,
    onToggleInvertArrows,
    onAddBookmark,
    onRemoveBookmark,
    onJumpBookmark,
    onProgressChange,
  }: Props = $props();

  let pageIndex = $state(0);
  let zoomPercent = $state(100);
  let fitMode = $state<FitMode>("height");
  let coverOffset = $state(false);
  let stripGap = $state(true);

  // Reading comfort controls (Manga & Ebook)
  let brightness = $state(100);
  let contrast = $state(100);
  let warmTint = $state(0);

  // HUD & drawers
  let immersive = $state(false);
  let isFullscreen = $state(false);
  let showStrip = $state(true);
  let showToc = $state(false);
  let showBookmarks = $state(false);
  let showComfort = $state(false);
  let showTypo = $state(false);
  let showBookSearch = $state(false);

  // E-Book Typography Studio
  let bookChapterIdx = $state(0);
  let paperTone = $state<PaperTheme>("obsidian");
  let fontFamily = $state<FontFamily>("serif");
  let fontSize = $state(18);
  let lineHeight = $state(1.8);
  let columnWidth = $state(68);
  let textAlign = $state<"left" | "justify">("left");

  // In-Book Full-Text Search
  let bookSearchQuery = $state("");
  let bookSearchInputEl = $state<HTMLInputElement | null>(null);
  let stageEl = $state<HTMLElement | null>(null);

  let isManga = $derived(item.kind === "manga");
  let totalPages = $derived(Math.max(mangaPages.length, 1));
  let bookChapters = $derived(bookContent?.chapters ?? []);
  let currentBookChapter = $derived(bookChapters[bookChapterIdx] ?? null);
  let currentChapterPos = $derived(
    chapter ? chapters.findIndex((c) => c.id === chapter.id) : -1,
  );

  let prevChapter = $derived(
    currentChapterPos > 0 ? chapters[currentChapterPos - 1] : null,
  );
  let nextChapter = $derived(
    currentChapterPos >= 0 && currentChapterPos + 1 < chapters.length
      ? chapters[currentChapterPos + 1]
      : null,
  );

  let readingPercent = $derived.by(() => {
    if (isManga) return Math.round(((pageIndex + 1) / totalPages) * 100);
    if (bookChapters.length > 0) {
      return Math.round(((bookChapterIdx + 1) / bookChapters.length) * 100);
    }
    return 0;
  });

  let chapterReadMinutes = $derived.by(() => {
    if (!currentBookChapter) return 0;
    const words = currentBookChapter.paragraphs.reduce(
      (sum, p) => sum + p.split(/\s+/).filter(Boolean).length,
      0,
    );
    return Math.max(1, Math.round(words / 230));
  });

  let searchHits = $derived.by((): SearchHit[] => {
    const q = bookSearchQuery.trim().toLowerCase();
    if (q.length < 2 || bookChapters.length === 0) return [];
    const hits: SearchHit[] = [];
    for (let cIdx = 0; cIdx < bookChapters.length; cIdx++) {
      const ch = bookChapters[cIdx];
      for (let pIdx = 0; pIdx < ch.paragraphs.length; pIdx++) {
        const para = ch.paragraphs[pIdx];
        const pos = para.toLowerCase().indexOf(q);
        if (pos >= 0) {
          const start = Math.max(0, pos - 42);
          const end = Math.min(para.length, pos + q.length + 68);
          const snippet =
            (start > 0 ? "…" : "") +
            para.slice(start, end).trim() +
            (end < para.length ? "…" : "");
          hits.push({
            chapterIdx: cIdx,
            chapterTitle: ch.title,
            paragraphIdx: pIdx,
            snippet,
          });
          if (hits.length >= 45) return hits;
        }
      }
    }
    return hits;
  });

  let spreadIndices = $derived.by((): number[] => {
    if (mangaPages.length === 0) return [];
    if (readerMode !== "double") return [pageIndex];
    if (coverOffset && pageIndex === 0) return [0];
    const second = pageIndex + 1 < mangaPages.length ? pageIndex + 1 : null;
    if (second === null) return [pageIndex];
    return readerRtl ? [second, pageIndex] : [pageIndex, second];
  });

  let reverseArrows = $derived(readerRtl !== Boolean(invertReaderArrows));

  let pageCounterLabel = $derived.by(() => {
    if (readerMode === "double" && spreadIndices.length === 2) {
      const a = Math.min(spreadIndices[0], spreadIndices[1]) + 1;
      const b = Math.max(spreadIndices[0], spreadIndices[1]) + 1;
      return `${a}–${b} / ${totalPages}`;
    }
    return `${pageIndex + 1} / ${totalPages}`;
  });

  let mangaFilterStyle = $derived(
    `brightness(${brightness}%) contrast(${contrast}%) sepia(${warmTint}%)`,
  );

  $effect(() => {
    chapter?.id;
    const target = initialPage && initialPage > 1 ? initialPage - 1 : 0;
    pageIndex = Math.max(0, Math.min(Math.max(mangaPages.length - 1, 0), target));
  });

  $effect(() => {
    item.id;
    const targetCh = initialBookChapter ?? 0;
    bookChapterIdx = Math.max(0, targetCh);
    showToc = false;
    showBookmarks = false;
    showBookSearch = false;
    showComfort = false;
    showTypo = false;
    bookSearchQuery = "";
  });

  // Preload next 4 manga pages in the background for instant zero-lag page turns
  $effect(() => {
    if (!isManga || mangaPages.length === 0) return;
    for (let offset = 1; offset <= 4; offset++) {
      const nextUrl = mangaPages[pageIndex + offset];
      if (nextUrl && !nextUrl.startsWith("data:")) {
        const img = new Image();
        img.referrerPolicy = "no-referrer";
        img.src = nextUrl;
      }
    }
  });

  function closePopovers() {
    showComfort = false;
    showTypo = false;
  }

  function goToPage(idx: number) {
    const clamped = Math.max(0, Math.min(totalPages - 1, idx));
    pageIndex = clamped;
    const pct = Math.round(((clamped + 1) / totalPages) * 100);
    onProgressChange(pct, clamped + 1);
  }

  function stepPage(delta: number) {
    let step = delta;
    if (readerMode === "double") {
      if (coverOffset && pageIndex === 0 && delta > 0) step = 1;
      else if (coverOffset && pageIndex === 1 && delta < 0) step = -1;
      else step = delta * 2;
    }
    const next = pageIndex + step;
    if (next >= totalPages && nextChapter) {
      onSelectChapter(nextChapter);
      return;
    }
    if (next < 0 && prevChapter) {
      onSelectChapter(prevChapter);
      return;
    }
    goToPage(next);
  }

  function selectBookChapter(idx: number) {
    const clamped = Math.max(0, Math.min(bookChapters.length - 1, idx));
    bookChapterIdx = clamped;
    stageEl?.scrollTo({ top: 0, behavior: "smooth" });
    const pct = Math.round(((clamped + 1) / Math.max(bookChapters.length, 1)) * 100);
    onProgressChange(pct, clamped + 1);
  }

  function handleAddCurrentBookmark() {
    if (isManga) {
      const chLabel = chapter ? `Ch. ${chapter.chapter ?? "?"}` : "Local CBZ";
      onAddBookmark(`${chLabel} · Page ${pageIndex + 1}`, chapter?.id ?? null, null, pageIndex + 1);
    } else {
      const chTitle = currentBookChapter?.title ?? `Chapter ${bookChapterIdx + 1}`;
      onAddBookmark(chTitle, null, bookChapterIdx, bookChapterIdx + 1);
    }
  }

  function toggleFullscreen() {
    if (typeof document === "undefined") return;
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen?.().catch(() => {});
      isFullscreen = true;
    } else {
      document.exitFullscreen?.().catch(() => {});
      isFullscreen = false;
    }
  }

  function splitHighlight(text: string, query: string): { part: string; hit: boolean }[] {
    const q = query.trim();
    if (q.length < 2) return [{ part: text, hit: false }];
    const lower = text.toLowerCase();
    const needle = q.toLowerCase();
    const out: { part: string; hit: boolean }[] = [];
    let cursor = 0;
    let idx = lower.indexOf(needle, cursor);
    while (idx >= 0) {
      if (idx > cursor) out.push({ part: text.slice(cursor, idx), hit: false });
      out.push({ part: text.slice(idx, idx + q.length), hit: true });
      cursor = idx + q.length;
      idx = lower.indexOf(needle, cursor);
    }
    if (cursor < text.length) out.push({ part: text.slice(cursor), hit: false });
    return out;
  }

  function handleKeydown(e: KeyboardEvent) {
    const target = e.target as HTMLElement | null;
    const tag = target?.tagName;
    const inputType = tag === "INPUT" ? (target as HTMLInputElement).type : "";
    const isTyping =
      tag === "TEXTAREA" ||
      tag === "SELECT" ||
      (tag === "INPUT" && inputType !== "checkbox" && inputType !== "button");

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f" && !isManga && !bookContent?.pdfUrl) {
      e.preventDefault();
      showBookSearch = true;
      showToc = false;
      showBookmarks = false;
      setTimeout(() => bookSearchInputEl?.focus(), 30);
      return;
    }

    if (e.key === "Escape") {
      if (showBookSearch) showBookSearch = false;
      else if (showToc) showToc = false;
      else if (showBookmarks) showBookmarks = false;
      else if (showComfort) showComfort = false;
      else if (showTypo) showTypo = false;
      else if (immersive) immersive = false;
      else onClose();
      return;
    }

    if (isTyping) return;

    if (e.key === "h" || e.key === "H") {
      immersive = !immersive;
      closePopovers();
    } else if (e.key === "b" || e.key === "B") {
      handleAddCurrentBookmark();
    } else if (e.key === "F11") {
      e.preventDefault();
      toggleFullscreen();
    } else if (e.key === "[" && isManga && prevChapter) {
      onSelectChapter(prevChapter);
    } else if (e.key === "]" && isManga && nextChapter) {
      onSelectChapter(nextChapter);
    } else if (e.key === "[" && !isManga && bookChapterIdx > 0) {
      selectBookChapter(bookChapterIdx - 1);
    } else if (e.key === "]" && !isManga && bookChapterIdx + 1 < bookChapters.length) {
      selectBookChapter(bookChapterIdx + 1);
    } else if (isManga && readerMode !== "strip") {
      if (e.key === "ArrowRight") stepPage(reverseArrows ? -1 : 1);
      else if (e.key === "ArrowLeft") stepPage(reverseArrows ? 1 : -1);
      else if (e.key === " ") {
        e.preventDefault();
        stepPage(1);
      } else if (e.key === "+" || e.key === "=") {
        zoomPercent = Math.min(240, zoomPercent + 15);
      } else if (e.key === "-") {
        zoomPercent = Math.max(50, zoomPercent - 15);
      } else if (e.key === "0") {
        zoomPercent = 100;
        fitMode = "height";
      }
    } else if (!isManga && !bookContent?.pdfUrl) {
      if (e.key === "ArrowRight" && bookChapterIdx + 1 < bookChapters.length) {
        selectBookChapter(bookChapterIdx + 1);
      } else if (e.key === "ArrowLeft" && bookChapterIdx > 0) {
        selectBookChapter(bookChapterIdx - 1);
      }
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class={["reader-overlay", immersive && "immersive"]}
  data-paper={isManga ? "obsidian" : paperTone}
>
  <!-- Top Reading Progress Hairline -->
  <div class="progress-hairline">
    <div class="progress-hairline-fill" style="width: {readingPercent}%"></div>
  </div>

  <!-- Floating Glass Header -->
  <header class={["reader-top", immersive && "hud-hidden"]}>
    <div class="reader-top-left">
      <button id="reader-back-btn" class="pill-btn glass-pill" onclick={onClose}>
        <Icon name="back" size={14} />
        <span>Back</span>
      </button>

      {#if !isManga && bookChapters.length > 1}
        <button
          id="reader-toc-btn"
          class={["pill-btn", "glass-pill", showToc && "hud-active"]}
          onclick={() => {
            showToc = !showToc;
            showBookmarks = false;
            showBookSearch = false;
          }}
          title="Table of Contents"
        >
          <Icon name="list" size={14} />
          <span>TOC ({bookChapters.length})</span>
        </button>
      {/if}

      {#if !isManga && !bookContent?.pdfUrl}
        <button
          id="reader-search-btn"
          class={["pill-btn", "glass-pill", showBookSearch && "hud-active"]}
          onclick={() => {
            showBookSearch = !showBookSearch;
            showToc = false;
            showBookmarks = false;
            if (showBookSearch) setTimeout(() => bookSearchInputEl?.focus(), 30);
          }}
          title="Search inside book (Ctrl+F)"
        >
          <Icon name="search" size={14} />
        </button>
      {/if}

      <button
        id="reader-bookmarks-btn"
        class={["pill-btn", "glass-pill", showBookmarks && "hud-active"]}
        onclick={() => {
          showBookmarks = !showBookmarks;
          showToc = false;
          showBookSearch = false;
        }}
        title="Bookmarks (Press B to add)"
      >
        <Icon name="bookmark" size={14} filled={bookmarks.length > 0} />
        {#if bookmarks.length > 0}
          <span>{bookmarks.length}</span>
        {/if}
      </button>
    </div>

    <div class="title-pill glass-pill">
      <span class="r-title">{item.title}</span>
      {#if isManga && chapter}
        <span class="r-sep">·</span>
        {#if chapters.length > 1}
          <select
            class="ch-select"
            value={chapter.id}
            onchange={(e) => {
              const found = chapters.find(
                (c) => c.id === (e.currentTarget as HTMLSelectElement).value,
              );
              if (found) onSelectChapter(found);
            }}
            aria-label="Select chapter"
          >
            {#each chapters as c}
              <option value={c.id}>
                {c.volume ? `Vol.${c.volume} ` : ""}Ch. {c.chapter ?? "?"}{c.title ? ` — ${c.title}` : ""}
              </option>
            {/each}
          </select>
        {:else}
          <span class="r-ch">Ch. {chapter.chapter ?? "1"}</span>
        {/if}
      {:else if isManga}
        <span class="r-sep">·</span>
        <span class="r-ch">Offline CBZ</span>
      {:else if currentBookChapter}
        <span class="r-sep">·</span>
        <span class="r-ch">{currentBookChapter.title}</span>
      {/if}
    </div>

    <div class="reader-top-right">
      {#if isManga}
        <div class="seg-group glass-pill">
          <button
            class={["seg-btn", readerMode === "single" && "active"]}
            onclick={() => onChangeMode("single")}
          >
            Single
          </button>
          <button
            class={["seg-btn", readerMode === "double" && "active"]}
            onclick={() => onChangeMode("double")}
          >
            Double
          </button>
          <button
            class={["seg-btn", readerMode === "strip" && "active"]}
            onclick={() => onChangeMode("strip")}
          >
            Strip
          </button>
        </div>

        <button
          id="reader-dir-btn"
          class="pill-btn glass-pill"
          onclick={onToggleRtl}
          title="Flip reading direction & double-page order (LTR: 1|2, → Next · RTL: 2|1, ← Next)"
        >
          {readerRtl ? "RTL · 2|1" : "LTR · 1|2"}
        </button>

        <button
          id="reader-comfort-btn"
          class={["pill-btn", "glass-pill", "icon-only", showComfort && "hud-active"]}
          onclick={() => (showComfort = !showComfort)}
          title="Reading Comfort, Fit & Flip Controls"
          aria-label="Reading Comfort"
        >
          <Icon name="sliders" size={14} />
        </button>
      {:else if !bookContent?.pdfUrl}
        <button
          id="reader-typo-btn"
          class={["pill-btn", "glass-pill", showTypo && "hud-active"]}
          onclick={() => (showTypo = !showTypo)}
          title="Typography & Paper Studio"
        >
          <strong>Aa</strong>
          <span>Studio</span>
        </button>
      {/if}

      <button
        id="reader-bookmark-add-btn"
        class="pill-btn glass-pill icon-only"
        onclick={handleAddCurrentBookmark}
        title="Bookmark this spot (B)"
        aria-label="Add bookmark"
      >
        <Icon name="bookmark" size={14} />
      </button>

      <button
        class="pill-btn glass-pill icon-only"
        onclick={() => {
          immersive = !immersive;
          closePopovers();
        }}
        title="Immersive mode (H)"
        aria-label="Immersive mode"
      >
        <Icon name="eye" size={14} />
      </button>

      <button
        class={["pill-btn", "glass-pill", "icon-only", isFullscreen && "hud-active"]}
        onclick={toggleFullscreen}
        title="Fullscreen (F11)"
        aria-label="Fullscreen"
      >
        <Icon name="maximize" size={14} />
      </button>
    </div>
  </header>

  {#if immersive}
    <button
      class="immersive-restore glass-pill"
      onclick={() => (immersive = false)}
      title="Show reader controls (H)"
    >
      <span>Show HUD (H)</span>
    </button>
  {/if}

  <!-- Manga Comfort Popover -->
  {#if showComfort && isManga}
    <div class="studio-popover glass-pop" role="dialog" aria-label="Reading Comfort">
      <div class="pop-title-row">
        <strong>Reading Comfort &amp; Fit</strong>
        <button
          class="reset-link"
          onclick={() => {
            brightness = 100;
            contrast = 100;
            warmTint = 0;
            fitMode = "height";
            zoomPercent = 100;
          }}
        >
          Reset
        </button>
      </div>

      <div class="pop-row">
        <span>Page Order</span>
        <div class="seg-group">
          <button
            class={["seg-btn", !readerRtl && "active"]}
            onclick={() => readerRtl && onToggleRtl()}
          >
            1 | 2 (LTR)
          </button>
          <button
            class={["seg-btn", readerRtl && "active"]}
            onclick={() => !readerRtl && onToggleRtl()}
          >
            2 | 1 (RTL)
          </button>
        </div>
      </div>

      {#if onToggleInvertArrows}
        <label class="pop-check">
          <input
            id="reader-flip-arrows-check"
            type="checkbox"
            checked={Boolean(invertReaderArrows)}
            onchange={() => onToggleInvertArrows()}
          />
          <span>Flip ← / → arrow keys &amp; edge clicks</span>
        </label>
      {/if}

      <div class="pop-row">
        <span>Page Fit</span>
        <div class="seg-group">
          <button class={["seg-btn", fitMode === "height" && "active"]} onclick={() => (fitMode = "height")}>
            Height
          </button>
          <button class={["seg-btn", fitMode === "width" && "active"]} onclick={() => (fitMode = "width")}>
            Width
          </button>
          <button class={["seg-btn", fitMode === "original" && "active"]} onclick={() => (fitMode = "original")}>
            1:1
          </button>
        </div>
      </div>

      {#if readerMode === "double"}
        <label class="pop-check">
          <input type="checkbox" bind:checked={coverOffset} />
          <span>Cover page offset (Page 1 solo)</span>
        </label>
      {/if}

      {#if readerMode === "strip"}
        <label class="pop-check">
          <input type="checkbox" bind:checked={stripGap} />
          <span>Show subtle gap between strip pages</span>
        </label>
      {/if}

      <label class="pop-slider">
        <span>Brightness <em>{brightness}%</em></span>
        <input type="range" class="folio-slider" min="55" max="125" bind:value={brightness} />
      </label>

      <label class="pop-slider">
        <span>Contrast <em>{contrast}%</em></span>
        <input type="range" class="folio-slider" min="75" max="140" bind:value={contrast} />
      </label>

      <label class="pop-slider">
        <span>Warm Night Tint <em>{warmTint}%</em></span>
        <input type="range" class="folio-slider" min="0" max="45" bind:value={warmTint} />
      </label>
    </div>
  {/if}

  <!-- E-Book Typography Studio Popover -->
  {#if showTypo && !isManga && !bookContent?.pdfUrl}
    <div class="studio-popover glass-pop" role="dialog" aria-label="Typography Studio">
      <div class="pop-title-row">
        <strong>Typography Studio</strong>
        <button
          class="reset-link"
          onclick={() => {
            paperTone = "obsidian";
            fontFamily = "serif";
            fontSize = 18;
            lineHeight = 1.8;
            columnWidth = 68;
            textAlign = "left";
          }}
        >
          Reset
        </button>
      </div>

      <div class="pop-section">
        <span class="pop-lbl">Paper Theme</span>
        <div class="paper-swatches">
          <button
            class={["paper-swatch", "sw-obsidian", paperTone === "obsidian" && "active"]}
            onclick={() => (paperTone = "obsidian")}
          >
            Obsidian
          </button>
          <button
            class={["paper-swatch", "sw-slate", paperTone === "slate" && "active"]}
            onclick={() => (paperTone = "slate")}
          >
            Slate
          </button>
          <button
            class={["paper-swatch", "sw-sepia", paperTone === "sepia" && "active"]}
            onclick={() => (paperTone = "sepia")}
          >
            Sepia
          </button>
          <button
            class={["paper-swatch", "sw-paper", paperTone === "paper" && "active"]}
            onclick={() => (paperTone = "paper")}
          >
            Paper
          </button>
        </div>
      </div>

      <div class="pop-row">
        <span>Typeface</span>
        <div class="seg-group">
          <button class={["seg-btn", fontFamily === "serif" && "active"]} onclick={() => (fontFamily = "serif")}>
            Serif
          </button>
          <button class={["seg-btn", fontFamily === "sans" && "active"]} onclick={() => (fontFamily = "sans")}>
            Sans
          </button>
          <button class={["seg-btn", fontFamily === "mono" && "active"]} onclick={() => (fontFamily = "mono")}>
            Mono
          </button>
        </div>
      </div>

      <div class="pop-row">
        <span>Alignment</span>
        <div class="seg-group">
          <button class={["seg-btn", textAlign === "left" && "active"]} onclick={() => (textAlign = "left")}>
            Left
          </button>
          <button class={["seg-btn", textAlign === "justify" && "active"]} onclick={() => (textAlign = "justify")}>
            Justify
          </button>
        </div>
      </div>

      <label class="pop-slider">
        <span>Font Size <em>{fontSize}px</em></span>
        <input type="range" class="folio-slider" min="13" max="28" bind:value={fontSize} />
      </label>

      <label class="pop-slider">
        <span>Line Height <em>{lineHeight.toFixed(2)}</em></span>
        <input type="range" class="folio-slider" min="1.4" max="2.2" step="0.05" bind:value={lineHeight} />
      </label>

      <label class="pop-slider">
        <span>Column Width <em>{columnWidth}ch</em></span>
        <input type="range" class="folio-slider" min="54" max="86" step="2" bind:value={columnWidth} />
      </label>
    </div>
  {/if}

  <!-- Table of Contents Drawer -->
  {#if showToc && !isManga && bookChapters.length > 1}
    <aside class="side-drawer glass-pop" aria-label="Table of Contents">
      <div class="drawer-head">
        <strong>Table of Contents</strong>
        <button class="pill-btn icon-only" onclick={() => (showToc = false)} aria-label="Close TOC">
          <Icon name="close" size={13} />
        </button>
      </div>
      <div class="drawer-list">
        {#each bookChapters as ch, idx (idx)}
          <button
            class={["toc-item", idx === bookChapterIdx && "active"]}
            onclick={() => {
              selectBookChapter(idx);
              showToc = false;
            }}
          >
            <span class="toc-idx">{idx + 1}.</span>
            <span class="toc-title">{ch.title}</span>
          </button>
        {/each}
      </div>
    </aside>
  {/if}

  <!-- In-Book Full-Text Search Drawer -->
  {#if showBookSearch && !isManga && !bookContent?.pdfUrl}
    <aside class="side-drawer glass-pop" aria-label="Search inside book">
      <div class="drawer-head">
        <strong>Search Inside Book</strong>
        <button class="pill-btn icon-only" onclick={() => (showBookSearch = false)} aria-label="Close search">
          <Icon name="close" size={13} />
        </button>
      </div>
      <div class="inbook-search-box inset-field">
        <Icon name="search" size={13} />
        <input
          id="inbook-search-input"
          bind:this={bookSearchInputEl}
          type="text"
          bind:value={bookSearchQuery}
          placeholder="Find word or phrase…"
        />
        {#if bookSearchQuery}
          <button class="clear-mini" onclick={() => (bookSearchQuery = "")}>
            <Icon name="close" size={11} />
          </button>
        {/if}
      </div>

      <div class="drawer-meta">
        {#if bookSearchQuery.trim().length < 2}
          Type at least 2 characters to search all {bookChapters.length} chapters.
        {:else}
          {searchHits.length} {searchHits.length === 1 ? "match" : "matches"} found
        {/if}
      </div>

      <div class="drawer-list">
        {#each searchHits as hit, i (i)}
          <button
            class="hit-card"
            onclick={() => {
              selectBookChapter(hit.chapterIdx);
            }}
          >
            <span class="hit-ch">{hit.chapterTitle}</span>
            <span class="hit-snip">{hit.snippet}</span>
          </button>
        {/each}
      </div>
    </aside>
  {/if}

  <!-- Bookmarks Drawer -->
  {#if showBookmarks}
    <aside class="side-drawer glass-pop" aria-label="Bookmarks">
      <div class="drawer-head">
        <strong>Bookmarks ({bookmarks.length})</strong>
        <div class="drawer-head-right">
          <button class="pill-btn primary tiny-btn" onclick={handleAddCurrentBookmark}>
            <Icon name="plus" size={11} />
            <span>Pin Here</span>
          </button>
          <button class="pill-btn icon-only" onclick={() => (showBookmarks = false)} aria-label="Close bookmarks">
            <Icon name="close" size={13} />
          </button>
        </div>
      </div>
      {#if bookmarks.length === 0}
        <div class="drawer-empty">
          No bookmarks yet. Press <span class="kbd">B</span> anytime to pin the current page or chapter.
        </div>
      {:else}
        <div class="drawer-list">
          {#each bookmarks as bm (bm.id)}
            <div class="bm-drawer-row">
              <button
                class="bm-drawer-jump"
                onclick={() => {
                  if (!isManga && bm.chapterIndex != null) {
                    selectBookChapter(bm.chapterIndex);
                  } else if (isManga && (!bm.chapterId || bm.chapterId === chapter?.id) && bm.page) {
                    goToPage(bm.page - 1);
                  } else {
                    onJumpBookmark(bm);
                  }
                  showBookmarks = false;
                }}
              >
                <Icon name="bookmark" size={12} filled />
                <span>{bm.label}</span>
              </button>
              <button
                class="bm-del"
                onclick={() => onRemoveBookmark(bm.id)}
                title="Delete bookmark"
                aria-label="Delete bookmark"
              >
                <Icon name="trash" size={12} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </aside>
  {/if}

  <!-- Main Stage -->
  <main class="reader-stage" bind:this={stageEl}>
    {#if loading}
      <div class="reader-loading">
        <div class="reader-spinner"></div>
        <span>Loading edition…</span>
      </div>
    {:else if isManga}
      {#if readerMode === "strip"}
        <div
          class={["manga-strip", !stripGap && "seamless"]}
          style="width: min({fitMode === 'width' ? 100 : zoomPercent * 8.2}px, 100%); filter: {mangaFilterStyle};"
        >
          {#each mangaPages as src, i}
            <img
              src={src}
              alt={`Page ${i + 1}`}
              loading="lazy"
              referrerpolicy="no-referrer"
              style={fitMode === "width" ? "width: 100%;" : ""}
            />
          {/each}

          {#if prevChapter || nextChapter}
            <div class="chapter-end-card glass-pop">
              <span>End of Ch. {chapter?.chapter ?? "?"}</span>
              <div class="chapter-end-btns">
                {#if prevChapter}
                  <button class="pill-btn" onclick={() => onSelectChapter(prevChapter)}>
                    <Icon name="chevron-left" size={13} />
                    <span>Prev: Ch. {prevChapter.chapter ?? "?"}</span>
                  </button>
                {/if}
                {#if nextChapter}
                  <button class="pill-btn primary" onclick={() => onSelectChapter(nextChapter)}>
                    <span>Next: Ch. {nextChapter.chapter ?? "?"}</span>
                    <Icon name="chevron-right" size={13} />
                  </button>
                {/if}
              </div>
            </div>
          {/if}
        </div>
      {:else}
        <div class="manga-paged">
          <button
            class="edge-tap left"
            onclick={() => stepPage(reverseArrows ? 1 : -1)}
            aria-label={reverseArrows ? "Next page" : "Previous page"}
          ></button>

          <button
            class="center-tap"
            onclick={() => {
              immersive = !immersive;
              closePopovers();
            }}
            aria-label="Toggle reader controls"
          ></button>

          <div
            class={[
              "spread-wrap",
              readerMode === "double" && spreadIndices.length === 2 && "double",
              `fit-${fitMode}`,
            ]}
            style="transform: scale({zoomPercent / 100}); filter: {mangaFilterStyle};"
          >
            {#each spreadIndices as pIdx (pIdx)}
              {#if mangaPages[pIdx]}
                <img
                  src={mangaPages[pIdx]}
                  alt={`Page ${pIdx + 1}`}
                  referrerpolicy="no-referrer"
                />
              {/if}
            {/each}
          </div>

          <button
            class="edge-tap right"
            onclick={() => stepPage(reverseArrows ? -1 : 1)}
            aria-label={reverseArrows ? "Previous page" : "Next page"}
          ></button>
        </div>
      {/if}
    {:else if bookContent?.pdfUrl}
      <div class="pdf-stage">
        <iframe title={item.title} src={bookContent.pdfUrl} class="pdf-frame"></iframe>
      </div>
    {:else if currentBookChapter}
      <article
        class={["ebook-column", `font-${fontFamily}`, `align-${textAlign}`]}
        style="font-size: {fontSize}px; line-height: {lineHeight}; max-width: {columnWidth}ch;"
      >
        <header class="ebook-head">
          <div class="ebook-meta-top">
            <span class="ebook-source">{bookContent?.sourceNote ?? "Folio Studio Reader"}</span>
            <span class="ebook-time">~{chapterReadMinutes} min read</span>
          </div>
          <h1>{currentBookChapter.title}</h1>
          {#if item.authors.length > 0}
            <p class="ebook-author">{item.title} · {item.authors.join(", ")}</p>
          {/if}
        </header>

        {#each currentBookChapter.paragraphs as para}
          <p>
            {#each splitHighlight(para, bookSearchQuery) as seg}
              {#if seg.hit}
                <mark class="search-mark">{seg.part}</mark>
              {:else}
                {seg.part}
              {/if}
            {/each}
          </p>
        {/each}

        {#if bookChapters.length > 1}
          <div class="ebook-chapter-nav">
            <button
              class="pill-btn"
              disabled={bookChapterIdx === 0}
              onclick={() => selectBookChapter(bookChapterIdx - 1)}
            >
              <Icon name="chevron-left" size={14} />
              <span>Previous Chapter</span>
            </button>
            <button
              class="pill-btn primary"
              disabled={bookChapterIdx >= bookChapters.length - 1}
              onclick={() => selectBookChapter(bookChapterIdx + 1)}
            >
              <span>Next Chapter</span>
              <Icon name="chevron-right" size={14} />
            </button>
          </div>
        {/if}
      </article>
    {/if}
  </main>

  <!-- Floating Glass Bottom Dock -->
  <footer class={["reader-dock-wrap", immersive && "hud-hidden"]}>
    <div class="reader-dock glass-pop">
      {#if isManga}
        {#if showStrip && mangaPages.length > 1}
          <div class="filmstrip">
            {#each mangaPages as src, i}
              <button
                class={["thumb", i === pageIndex && "active"]}
                onclick={() => goToPage(i)}
                title={`Page ${i + 1}`}
              >
                <img src={src} alt={`Thumbnail ${i + 1}`} loading="lazy" referrerpolicy="no-referrer" />
              </button>
            {/each}
          </div>
        {/if}

        <div class="dock-controls">
          <div class="dock-group">
            {#if prevChapter}
              <button
                class="dock-btn"
                onclick={() => onSelectChapter(prevChapter)}
                title="Previous chapter ([)"
                aria-label="Previous chapter"
              >
                «
              </button>
            {/if}
            <button
              class="dock-btn"
              onclick={() => stepPage(reverseArrows ? 1 : -1)}
              title={reverseArrows ? "Next page" : "Previous page"}
              aria-label={reverseArrows ? "Next page" : "Previous page"}
            >
              <Icon name="chevron-left" size={15} />
            </button>
            <span class="page-counter">{pageCounterLabel}</span>
            <button
              class="dock-btn"
              onclick={() => stepPage(reverseArrows ? -1 : 1)}
              title={reverseArrows ? "Previous page" : "Next page"}
              aria-label={reverseArrows ? "Previous page" : "Next page"}
            >
              <Icon name="chevron-right" size={15} />
            </button>
            {#if nextChapter}
              <button
                class="dock-btn"
                onclick={() => onSelectChapter(nextChapter)}
                title="Next chapter (])"
                aria-label="Next chapter"
              >
                »
              </button>
            {/if}
          </div>

          <div class="dock-group">
            <button
              class="dock-btn"
              onclick={() => (zoomPercent = Math.max(50, zoomPercent - 15))}
              aria-label="Zoom out"
            >
              <Icon name="minus" size={14} />
            </button>
            <button class="zoom-label" onclick={() => (zoomPercent = 100)} title="Reset zoom">
              {zoomPercent}%
            </button>
            <button
              class="dock-btn"
              onclick={() => (zoomPercent = Math.min(240, zoomPercent + 15))}
              aria-label="Zoom in"
            >
              <Icon name="plus" size={14} />
            </button>
          </div>

          <div class="dock-group">
            <button
              class={["dock-btn", showStrip && "active-icon"]}
              onclick={() => (showStrip = !showStrip)}
              title="Toggle page filmstrip"
              aria-label="Toggle filmstrip"
            >
              <Icon name="layers" size={14} />
            </button>
          </div>
        </div>
      {:else if !bookContent?.pdfUrl}
        <div class="dock-controls">
          {#if bookChapters.length > 1}
            <div class="dock-group">
              <button
                class="dock-btn"
                disabled={bookChapterIdx === 0}
                onclick={() => selectBookChapter(bookChapterIdx - 1)}
                aria-label="Previous chapter"
              >
                <Icon name="chevron-left" size={15} />
              </button>
              <span class="page-counter">Ch. {bookChapterIdx + 1} / {bookChapters.length}</span>
              <button
                class="dock-btn"
                disabled={bookChapterIdx >= bookChapters.length - 1}
                onclick={() => selectBookChapter(bookChapterIdx + 1)}
                aria-label="Next chapter"
              >
                <Icon name="chevron-right" size={15} />
              </button>
            </div>
          {/if}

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
              onclick={() => (fontSize = Math.min(28, fontSize + 1))}
              aria-label="Increase font size"
            >
              A+
            </button>
          </div>

          <div class="dock-group">
            <span class="pct-pill">{readingPercent}%</span>
          </div>
        </div>
      {:else}
        <div class="dock-controls">
          <span class="page-counter" style="min-width: auto;">Open-Access PDF View</span>
          <a
            class="pill-btn primary"
            style="height: 26px; font-size: 11.5px; text-decoration: none;"
            href={bookContent.pdfUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            <Icon name="external" size={12} />
            <span>Open PDF</span>
          </a>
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
    background: #0c0e12;
    color: #eef0f4;
    transition: background 220ms ease, color 220ms ease;
  }

  .reader-overlay[data-paper="slate"] {
    background: #171c24;
    color: #e6ebf2;
  }

  .reader-overlay[data-paper="sepia"] {
    background: #f4ede0;
    color: #2b2318;
  }

  .reader-overlay[data-paper="paper"] {
    background: #fafbfc;
    color: #15181e;
  }

  .progress-hairline {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: 2.5px;
    background: rgba(255, 255, 255, 0.08);
    z-index: 40;
  }

  .progress-hairline-fill {
    height: 100%;
    background: var(--accent-fill);
    transition: width 220ms ease;
  }

  .reader-top {
    position: absolute;
    top: 12px;
    left: 16px;
    right: 16px;
    z-index: 25;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    pointer-events: none;
    transition: opacity 200ms ease, transform 200ms ease;
  }

  .reader-top.hud-hidden {
    opacity: 0;
    transform: translateY(-10px);
    pointer-events: none;
  }

  .reader-top.hud-hidden > * {
    pointer-events: none;
  }

  .reader-top > * {
    pointer-events: auto;
  }

  .reader-top-left,
  .reader-top-right {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .glass-pill {
    background: rgba(20, 23, 29, 0.84) !important;
    color: #f0f2f6 !important;
    backdrop-filter: blur(18px) saturate(1.4);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: 0 8px 22px rgba(0, 0, 0, 0.35);
  }

  .hud-active {
    border-color: color-mix(in srgb, var(--accent) 65%, transparent) !important;
    color: var(--accent) !important;
  }

  .immersive-restore {
    position: fixed;
    top: 12px;
    right: 16px;
    z-index: 30;
    height: 28px;
    padding: 0 12px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 600;
    opacity: 0.45;
    transition: opacity var(--transition-fast);
  }

  .immersive-restore:hover {
    opacity: 1;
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
    max-width: 38vw;
  }

  .r-title,
  .r-ch {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .r-ch {
    color: var(--accent);
    max-width: 190px;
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
    max-width: 210px;
  }

  .ch-select option {
    background: #1b1e24;
    color: #f0f2f6;
  }

  /* Studio Popovers (Typography / Comfort) */
  .studio-popover {
    position: fixed;
    top: 54px;
    right: 16px;
    width: min(312px, calc(100vw - 32px));
    z-index: 35;
    padding: 15px 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    color: var(--text);
    animation: slideUp 150ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .pop-title-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 13px;
  }

  .reset-link {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--accent-text);
  }

  .pop-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 12.5px;
  }

  .pop-section {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .pop-lbl {
    font-size: 12px;
    color: var(--muted);
  }

  .paper-swatches {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
  }

  .paper-swatch {
    height: 30px;
    border-radius: 8px;
    font-size: 11px;
    font-weight: 600;
    border: 1.5px solid transparent;
    transition: border-color var(--transition-fast);
  }

  .paper-swatch.active {
    border-color: var(--accent);
  }

  .sw-obsidian {
    background: #0c0e12;
    color: #eef0f4;
  }
  .sw-slate {
    background: #171c24;
    color: #e6ebf2;
  }
  .sw-sepia {
    background: #f4ede0;
    color: #2b2318;
  }
  .sw-paper {
    background: #fafbfc;
    color: #15181e;
  }

  .pop-check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--text);
    cursor: pointer;
  }

  .pop-slider {
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 12px;
  }

  .pop-slider span {
    display: flex;
    justify-content: space-between;
    color: var(--muted);
  }

  .pop-slider em {
    font-style: normal;
    color: var(--text);
    font-weight: 600;
  }

  /* Side Drawers (TOC / Search / Bookmarks) */
  .side-drawer {
    position: fixed;
    top: 56px;
    left: 16px;
    bottom: 86px;
    width: min(320px, calc(100vw - 32px));
    z-index: 30;
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    color: var(--text);
  }

  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 13.5px;
  }

  .drawer-head-right {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .tiny-btn {
    height: 26px;
    padding: 0 9px;
    font-size: 11.5px;
  }

  .drawer-list {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .drawer-meta,
  .drawer-empty {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.5;
  }

  .inbook-search-box {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 32px;
    padding: 0 10px;
    color: var(--muted);
  }

  .inbook-search-box input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    outline: none;
    font-size: 12.5px;
    color: var(--text);
  }

  .clear-mini {
    color: var(--muted);
    display: inline-flex;
  }

  .hit-card {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 8px 10px;
    border-radius: 9px;
    text-align: left;
    background: color-mix(in srgb, var(--text) 5%, transparent);
    transition: background var(--transition-fast);
  }

  .hit-card:hover {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }

  .hit-ch {
    font-size: 11px;
    font-weight: 700;
    color: var(--accent-text);
  }

  .hit-snip {
    font-size: 12px;
    color: var(--text);
    line-height: 1.45;
  }

  .toc-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border-radius: 8px;
    text-align: left;
    font-size: 12.5px;
    color: var(--muted);
  }

  .toc-item:hover {
    background: color-mix(in srgb, var(--text) 7%, transparent);
    color: var(--text);
  }

  .toc-item.active {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent-text);
    font-weight: 600;
  }

  .toc-idx {
    opacity: 0.6;
    font-size: 11px;
  }

  .toc-title {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .bm-drawer-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--text) 5%, transparent);
  }

  .bm-drawer-jump {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 7px;
    text-align: left;
    font-size: 12px;
    color: var(--text);
    min-width: 0;
  }

  .bm-drawer-jump span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .bm-del {
    color: var(--muted);
    padding: 4px;
    border-radius: 6px;
  }

  .bm-del:hover {
    color: #ef4444;
  }

  /* Main Stage */
  .reader-stage {
    flex: 1;
    overflow-y: auto;
    display: flex;
    justify-content: center;
    padding: 60px 20px 136px;
  }

  .reader-overlay.immersive .reader-stage {
    padding: 16px 20px 24px;
  }

  .reader-loading {
    align-self: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    color: #9ba5b5;
  }

  .reader-spinner {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: 2.5px solid rgba(255, 255, 255, 0.16);
    border-top-color: var(--accent);
    animation: spin 700ms linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .pdf-stage {
    width: min(1060px, 100%);
    height: calc(100vh - 150px);
    border-radius: 12px;
    overflow: hidden;
    box-shadow: 0 20px 44px rgba(0, 0, 0, 0.5);
  }

  .pdf-frame {
    width: 100%;
    height: 100%;
    border: 0;
    background: #ffffff;
  }

  .manga-paged {
    position: relative;
    width: 100%;
    min-height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .spread-wrap {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    transition: transform 150ms ease;
  }

  .spread-wrap.fit-height img {
    max-height: calc(100vh - 190px);
    max-width: 92vw;
    object-fit: contain;
  }

  .reader-overlay.immersive .spread-wrap.fit-height img {
    max-height: calc(100vh - 36px);
  }

  .spread-wrap.fit-width img {
    width: min(92vw, 1100px);
    height: auto;
  }

  .spread-wrap.fit-original img {
    max-width: none;
    max-height: none;
  }

  .spread-wrap img {
    border-radius: 6px;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.6);
  }

  .spread-wrap.double.fit-height img {
    max-width: 46vw;
  }

  .spread-wrap.double.fit-width img {
    width: 46vw;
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

  .center-tap {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 28%;
    right: 28%;
    z-index: 4;
    cursor: pointer;
  }

  .manga-strip {
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-items: center;
  }

  .manga-strip.seamless {
    gap: 0;
  }

  .manga-strip img {
    width: 100%;
    border-radius: 6px;
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.4);
  }

  .manga-strip.seamless img {
    border-radius: 0;
    box-shadow: none;
  }

  .chapter-end-card {
    margin: 24px 0 10px;
    padding: 16px 22px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    color: var(--text);
  }

  .chapter-end-btns {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  /* Ebook Typography */
  .ebook-column {
    width: 100%;
    padding: 18px 0 44px;
  }

  .ebook-column.font-serif {
    font-family: Georgia, "Iowan Old Style", "Palatino Linotype", serif;
  }

  .ebook-column.font-sans {
    font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
  }

  .ebook-column.font-mono {
    font-family: ui-monospace, "SFMono-Regular", Menlo, monospace;
  }

  .ebook-column.align-justify p {
    text-align: justify;
    hyphens: auto;
  }

  .ebook-head {
    margin-bottom: 28px;
    padding-bottom: 16px;
    border-bottom: 1px solid color-mix(in srgb, currentColor 14%, transparent);
  }

  .ebook-meta-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 6px;
  }

  .ebook-source,
  .ebook-time {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    opacity: 0.58;
  }

  .ebook-head h1 {
    font-size: 1.65em;
    line-height: 1.25;
    margin-bottom: 6px;
  }

  .ebook-author {
    opacity: 0.7;
    font-size: 0.9em;
  }

  .ebook-column p {
    margin-bottom: 1.15em;
  }

  .search-mark {
    background: color-mix(in srgb, var(--accent) 42%, #facc15);
    color: #0b0e14;
    padding: 0 2px;
    border-radius: 3px;
  }

  .ebook-chapter-nav {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-top: 34px;
    padding-top: 18px;
    border-top: 1px solid color-mix(in srgb, currentColor 14%, transparent);
  }

  /* Floating Bottom Dock */
  .reader-dock-wrap {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 14px;
    display: flex;
    justify-content: center;
    pointer-events: none;
    z-index: 25;
    padding: 0 16px;
    transition: opacity 200ms ease, transform 200ms ease;
  }

  .reader-dock-wrap.hud-hidden {
    opacity: 0;
    transform: translateY(14px);
  }

  .reader-dock-wrap.hud-hidden .reader-dock {
    pointer-events: none;
  }

  .reader-dock {
    pointer-events: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 14px;
    border-radius: 16px;
    background: rgba(20, 23, 28, 0.88) !important;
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
    border: 1.5px solid transparent;
    opacity: 0.65;
    transition: opacity var(--transition-fast), border-color var(--transition-fast), transform var(--transition-fast);
  }

  .thumb:hover {
    opacity: 0.95;
  }

  .thumb.active {
    opacity: 1;
    border-color: var(--accent);
    transform: translateY(-2px);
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
    justify-content: center;
    gap: 14px;
    flex-wrap: wrap;
  }

  .dock-group {
    display: flex;
    align-items: center;
    gap: 5px;
  }

  .dock-btn {
    min-width: 28px;
    height: 28px;
    padding: 0 7px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: #e4e8ef;
    font-size: 12px;
    font-weight: 600;
    transition: background var(--transition-fast);
  }

  .dock-btn:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.12);
  }

  .dock-btn:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .dock-btn.active-icon {
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 20%, transparent);
  }

  .page-counter,
  .zoom-label,
  .pct-pill {
    font-size: 12px;
    font-weight: 600;
    color: #c8d0dc;
    min-width: 54px;
    text-align: center;
  }

  .pct-pill {
    min-width: auto;
    padding: 2px 8px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--accent);
  }
</style>
