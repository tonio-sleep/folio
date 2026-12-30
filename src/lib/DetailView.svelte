<script lang="ts">
  import Icon from "./Icon.svelte";
  import { generateCoverDataUri } from "./coverArt";
  import { formatNumber, sourceLabel } from "./prefs";
  import type { BookFormat, CatalogItem, Chapter, LibraryEntry } from "./types";

  interface Props {
    item: CatalogItem;
    libraryEntry?: LibraryEntry;
    chapters: Chapter[];
    chaptersLoading: boolean;
    mangaLang: string;
    onBack: () => void;
    onToggleFavorite: () => void;
    onDownloadFormat: (format: BookFormat, url: string) => void;
    onReadBook: () => void;
    onReadChapter: (chapter: Chapter) => void;
    onDownloadChapterCbz: (chapter: Chapter) => void;
    onChangeMangaLang: (lang: string) => void;
    onRemoveFromLibrary?: () => void;
  }

  let {
    item,
    libraryEntry,
    chapters,
    chaptersLoading,
    mangaLang,
    onBack,
    onToggleFavorite,
    onDownloadFormat,
    onReadBook,
    onReadChapter,
    onDownloadChapterCbz,
    onChangeMangaLang,
    onRemoveFromLibrary,
  }: Props = $props();

  let imgFailed = $state(false);
  let coverSrc = $derived(
    item.coverUrl && !imgFailed ? item.coverUrl : generateCoverDataUri(item),
  );
  let isFav = $derived(Boolean(libraryEntry?.favorite));
  let downloadableFormats = $derived(item.formats.filter((f) => f.format !== "web"));

  function formatDate(iso?: string | null): string {
    if (!iso) return "";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "";
    return d.toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" });
  }
</script>

<section class="detail-stage">
  <!-- Subtle Lumina-inspired ambient backdrop derived from cover art -->
  <div class="ambient-bg" style="background-image: url('{coverSrc}');"></div>

  <div class="detail-scroll">
    <div class="detail-nav">
      <button id="detail-back-btn" class="pill-btn" onclick={onBack}>
        <Icon name="back" size={14} />
        <span>Back to Gallery</span>
      </button>

      <div class="detail-nav-right">
        <button
          id="detail-fav-btn"
          class="pill-btn"
          class:fav-active={isFav}
          onclick={onToggleFavorite}
        >
          <Icon name="star" size={14} filled={isFav} />
          <span>{isFav ? "Favorited" : "Favorite"}</span>
        </button>

        {#if item.sourceUrl}
          <a
            class="pill-btn ext-link"
            href={item.sourceUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            <Icon name="external" size={14} />
            <span>{sourceLabel(item.source)}</span>
          </a>
        {/if}

        {#if libraryEntry && onRemoveFromLibrary}
          <button
            class="pill-btn icon-only"
            onclick={onRemoveFromLibrary}
            title="Remove from Library"
            aria-label="Remove from Library"
          >
            <Icon name="trash" size={14} />
          </button>
        {/if}
      </div>
    </div>

    <div class="hero-card glass-card">
      <div class="hero-cover">
        <img
          src={coverSrc}
          alt={item.title}
          onerror={() => {
            imgFailed = true;
          }}
        />
      </div>

      <div class="hero-body">
        <div class="meta-pills">
          <span class="badge badge-accent">{sourceLabel(item.source)}</span>
          <span class="badge badge-muted">{item.kind}</span>
          {#if item.status}
            <span class="badge badge-muted">{item.status}</span>
          {/if}
          {#if item.language}
            <span class="badge badge-muted">{item.language.toUpperCase()}</span>
          {/if}
        </div>

        <h1 class="detail-title">{item.title}</h1>
        {#if item.subtitle}
          <p class="detail-subtitle">{item.subtitle}</p>
        {/if}

        <div class="author-row">
          {#if item.authors.length > 0}
            <span>{item.authors.join(", ")}</span>
          {/if}
          {#if item.year}
            <span class="sep">·</span>
            <span>{item.year > 0 ? item.year : `${Math.abs(item.year)} BCE`}</span>
          {/if}
          {#if item.rating}
            <span class="sep">·</span>
            <span class="rating">★ {item.rating.toFixed(1)}</span>
          {/if}
          {#if item.downloads}
            <span class="sep">·</span>
            <span>{formatNumber(item.downloads)} reads</span>
          {/if}
          {#if item.isbn}
            <span class="sep">·</span>
            <span class="isbn">ISBN {item.isbn}</span>
          {/if}
        </div>

        {#if item.description}
          <p class="description">{item.description}</p>
        {/if}

        {#if item.tags.length > 0}
          <div class="tags-row">
            {#each item.tags as tag}
              <span class="tag-pill">{tag}</span>
            {/each}
          </div>
        {/if}

        <div class="actions-row">
          {#if item.kind === "manga"}
            <button
              id="detail-read-first-btn"
              class="pill-btn primary"
              onclick={() => chapters.length > 0 && onReadChapter(chapters[chapters.length - 1])}
              disabled={chapters.length === 0}
            >
              <Icon name="eye" size={15} />
              <span>Start Reading</span>
            </button>
            {#if chapters.length > 0}
              <button
                class="pill-btn"
                onclick={() => onReadChapter(chapters[0])}
              >
                <span>Latest: Ch. {chapters[0].chapter ?? "?"}</span>
              </button>
            {/if}
          {:else}
            <button id="detail-read-btn" class="pill-btn primary" onclick={onReadBook}>
              <Icon name="book" size={15} />
              <span>Read Now</span>
            </button>
            {#each downloadableFormats as link}
              <button
                class="pill-btn"
                onclick={() => onDownloadFormat(link.format, link.url)}
                title={`Download ${link.label}`}
              >
                <Icon name="download" size={14} />
                <span>{link.label}</span>
              </button>
            {/each}
          {/if}
        </div>

        {#if libraryEntry?.localPath}
          <div class="saved-banner">
            <Icon name="check" size={14} />
            <span>Saved locally: <code>{libraryEntry.localPath}</code></span>
          </div>
        {/if}
      </div>
    </div>

    {#if item.kind === "manga"}
      <section class="chapters-card glass-card">
        <div class="chapters-head">
          <div class="chapters-title-wrap">
            <h2>Chapters</h2>
            <span class="chapters-count">{chapters.length} available</span>
          </div>

          <div class="lang-filter seg-group" aria-label="Chapter language">
            {#each [["en", "EN"], ["ja", "JA"], ["es", "ES"], ["fr", "FR"], ["all", "ALL"]] as [code, label]}
              <button
                class="seg-btn"
                class:active={mangaLang === code}
                onclick={() => onChangeMangaLang(code)}
              >
                {label}
              </button>
            {/each}
          </div>
        </div>

        {#if chaptersLoading}
          <div class="chapters-empty">Loading chapters from MangaDex…</div>
        {:else if chapters.length === 0}
          <div class="chapters-empty">
            No chapters found for language <strong>{mangaLang.toUpperCase()}</strong>. Try switching to ALL above.
          </div>
        {:else}
          <div class="chapter-list">
            {#each chapters as ch (ch.id)}
              <div class="chapter-row">
                <button class="chapter-main" onclick={() => onReadChapter(ch)}>
                  <span class="ch-num">
                    {#if ch.volume}Vol. {ch.volume} · {/if}Ch. {ch.chapter ?? "Oneshot"}
                  </span>
                  <span class="ch-title">{ch.title || "Untitled chapter"}</span>
                  <span class="ch-meta">
                    <span class="badge badge-muted">{ch.language.toUpperCase()}</span>
                    {#if ch.scanlationGroup}
                      <span>{ch.scanlationGroup}</span>
                    {/if}
                    {#if ch.pages > 0}
                      <span>· {ch.pages}p</span>
                    {/if}
                    {#if ch.publishedAt}
                      <span>· {formatDate(ch.publishedAt)}</span>
                    {/if}
                  </span>
                </button>

                <div class="chapter-actions">
                  <button
                    class="pill-btn primary small-btn"
                    onclick={() => onReadChapter(ch)}
                  >
                    <Icon name="eye" size={13} />
                    <span>Read</span>
                  </button>
                  <button
                    class="pill-btn small-btn"
                    onclick={() => onDownloadChapterCbz(ch)}
                    title="Save chapter as CBZ archive"
                  >
                    <Icon name="download" size={13} />
                    <span>CBZ</span>
                  </button>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </section>
    {/if}
  </div>
</section>

<style>
  .detail-stage {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .ambient-bg {
    position: absolute;
    inset: -40px;
    background-size: cover;
    background-position: center;
    filter: blur(56px) saturate(1.4);
    opacity: 0.16;
    pointer-events: none;
    transform: scale(1.1);
  }

  .detail-scroll {
    position: relative;
    z-index: 2;
    height: 100%;
    overflow-y: auto;
    padding: 8px 24px 36px;
    max-width: 1080px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .detail-nav {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .detail-nav-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .ext-link {
    text-decoration: none;
  }

  .fav-active {
    color: var(--star);
  }

  .hero-card {
    display: grid;
    grid-template-columns: 210px 1fr;
    gap: 24px;
    padding: 22px;
  }

  .hero-cover {
    aspect-ratio: 2 / 3;
    border-radius: 12px;
    overflow: hidden;
    box-shadow: 0 18px 34px -12px rgba(0, 0, 0, 0.55);
  }

  .hero-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .hero-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }

  .meta-pills {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .detail-title {
    font-size: 24px;
    font-weight: 750;
    letter-spacing: -0.025em;
    line-height: 1.2;
  }

  .detail-subtitle {
    font-size: 14px;
    color: var(--muted);
    margin-top: -4px;
  }

  .author-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 7px;
    font-size: 13px;
    color: var(--muted);
    font-weight: 500;
  }

  .sep {
    opacity: 0.45;
  }

  .rating {
    color: var(--star);
    font-weight: 600;
  }

  .isbn {
    font-family: ui-monospace, monospace;
    font-size: 12px;
  }

  .description {
    font-size: 13.5px;
    line-height: 1.62;
    color: color-mix(in srgb, var(--text) 88%, var(--muted));
    max-width: 68ch;
  }

  .tags-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .tag-pill {
    font-size: 11.5px;
    padding: 3px 10px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 7%, transparent);
    color: var(--muted);
  }

  .actions-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 6px;
  }

  .saved-banner {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    margin-top: 4px;
    padding: 7px 12px;
    border-radius: 10px;
    font-size: 12px;
    color: var(--ok-text);
    background: color-mix(in srgb, var(--ok) 14%, transparent);
    width: fit-content;
  }

  .saved-banner code {
    font-family: ui-monospace, monospace;
    font-size: 11.5px;
  }

  .chapters-card {
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .chapters-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .chapters-title-wrap {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }

  .chapters-title-wrap h2 {
    font-size: 15.5px;
    font-weight: 700;
  }

  .chapters-count {
    font-size: 12px;
    color: var(--muted);
  }

  .chapter-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .chapter-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 12px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
    border: 1px solid var(--border);
    transition: background var(--transition-fast), border-color var(--transition-fast);
  }

  .chapter-row:hover {
    background: color-mix(in srgb, var(--accent) 8%, transparent);
    border-color: color-mix(in srgb, var(--accent) 32%, transparent);
  }

  .chapter-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    text-align: left;
    gap: 3px;
  }

  .ch-num {
    font-size: 12.5px;
    font-weight: 700;
    color: var(--accent-text);
  }

  .ch-title {
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }

  .ch-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    font-size: 11.5px;
    color: var(--muted);
  }

  .chapter-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .small-btn {
    height: 28px;
    padding: 0 10px;
    font-size: 12px;
  }

  .chapters-empty {
    padding: 24px 12px;
    text-align: center;
    color: var(--muted);
    font-size: 13px;
  }

  @media (max-width: 720px) {
    .hero-card {
      grid-template-columns: 1fr;
    }
    .hero-cover {
      max-width: 180px;
    }
  }
</style>
