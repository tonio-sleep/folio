/**
 * Curated open-access catalog used for instant initial render and graceful offline fallback
 * when running in browser preview without external API reachability.
 * Every record points to real public-domain books, MangaDex titles, or open-access arXiv papers.
 */
import type { CatalogItem, Chapter } from "./types";

export const CURATED_CATALOG: CatalogItem[] = [
  {
    id: "gutenberg:84",
    source: "gutenberg",
    kind: "book",
    title: "Frankenstein; Or, The Modern Prometheus",
    authors: ["Mary Wollstonecraft Shelley"],
    year: 1818,
    language: "en",
    description:
      "Victor Frankenstein's obsession with unlocking the secret of life gives birth to an intelligent, forsaken creature — a foundational masterpiece of gothic and speculative fiction.",
    coverUrl: "https://www.gutenberg.org/cache/epub/84/pg84.cover.medium.jpg",
    sourceUrl: "https://www.gutenberg.org/ebooks/84",
    tags: ["Gothic Fiction", "Science Fiction", "Classic Literature"],
    rating: 4.5,
    downloads: 148200,
    status: "Public Domain",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/84.epub3.images" },
      { format: "mobi", label: "Kindle", url: "https://www.gutenberg.org/ebooks/84.kf8.images" },
      { format: "html", label: "HTML", url: "https://www.gutenberg.org/ebooks/84.html.images" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/84/84-0.txt" },
    ],
  },
  {
    id: "mangadex:b0b721ff-c388-4486-aa0f-c2b0bb321512",
    source: "manga-dex",
    kind: "manga",
    title: "Sousou no Frieren",
    subtitle: "Frieren: Beyond Journey's End",
    authors: ["Kanehito Yamada", "Tsukasa Abe"],
    year: 2020,
    language: "ja",
    description:
      "After a ten-year quest to defeat the Demon King alongside the hero Himmel, the elven mage Frieren embarks on a quiet journey across the continent to understand mortals and the meaning of time.",
    coverUrl: null,
    sourceUrl: "https://mangadex.org/title/b0b721ff-c388-4486-aa0f-c2b0bb321512",
    tags: ["Fantasy", "Adventure", "Slice of Life", "Drama"],
    rating: 4.9,
    downloads: 942000,
    status: "Ongoing",
    chapterCount: 138,
    formats: [
      {
        format: "cbz",
        label: "Save Chapter CBZ",
        url: "https://mangadex.org/title/b0b721ff-c388-4486-aa0f-c2b0bb321512",
      },
      {
        format: "web",
        label: "MangaDex",
        url: "https://mangadex.org/title/b0b721ff-c388-4486-aa0f-c2b0bb321512",
      },
    ],
  },
  {
    id: "standard-ebooks:pride-and-prejudice",
    source: "standard-ebooks",
    kind: "book",
    title: "Pride and Prejudice",
    authors: ["Jane Austen"],
    year: 1813,
    language: "en",
    description:
      "Finely typeset Standard Ebooks edition of Jane Austen's sharpest comedy of manners, following Elizabeth Bennet and Fitzwilliam Darcy across Regency England.",
    coverUrl: "https://www.gutenberg.org/cache/epub/1342/pg1342.cover.medium.jpg",
    sourceUrl: "https://standardebooks.org/ebooks/jane-austen/pride-and-prejudice",
    tags: ["Classic", "Romance", "Regency", "Typeset EPUB"],
    rating: 4.7,
    downloads: 112400,
    status: "Standard Ebooks",
    formats: [
      {
        format: "epub",
        label: "EPUB",
        url: "https://www.gutenberg.org/ebooks/1342.epub3.images",
      },
      {
        format: "txt",
        label: "Plain Text",
        url: "https://www.gutenberg.org/files/1342/1342-0.txt",
      },
    ],
  },
  {
    id: "mangadex:d1a9fdeb-f713-407f-960c-8326b586e6fd",
    source: "manga-dex",
    kind: "manga",
    title: "Vagabond",
    authors: ["Takehiko Inoue"],
    year: 1998,
    language: "ja",
    description:
      "Striving for enlightenment by way of the sword, young Shinmen Takezo leaves his village behind and walks the harsh road toward becoming the legendary swordsman Miyamoto Musashi.",
    coverUrl: null,
    sourceUrl: "https://mangadex.org/title/d1a9fdeb-f713-407f-960c-8326b586e6fd",
    tags: ["Historical", "Seinen", "Martial Arts", "Philosophy"],
    rating: 4.9,
    downloads: 785000,
    status: "Hiatus",
    chapterCount: 327,
    formats: [
      {
        format: "cbz",
        label: "Save Chapter CBZ",
        url: "https://mangadex.org/title/d1a9fdeb-f713-407f-960c-8326b586e6fd",
      },
      {
        format: "web",
        label: "MangaDex",
        url: "https://mangadex.org/title/d1a9fdeb-f713-407f-960c-8326b586e6fd",
      },
    ],
  },
  {
    id: "gutenberg:2701",
    source: "gutenberg",
    kind: "book",
    title: "Moby-Dick; or, The Whale",
    authors: ["Herman Melville"],
    year: 1851,
    language: "en",
    description:
      "Ishmael signs aboard the whaling ship Pequod, commanded by the monomaniacal Captain Ahab in relentless pursuit of the great white sperm whale.",
    coverUrl: "https://www.gutenberg.org/cache/epub/2701/pg2701.cover.medium.jpg",
    sourceUrl: "https://www.gutenberg.org/ebooks/2701",
    tags: ["Adventure", "Sea Stories", "American Literature"],
    rating: 4.4,
    downloads: 98500,
    status: "Public Domain",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/2701.epub3.images" },
      { format: "html", label: "HTML", url: "https://www.gutenberg.org/ebooks/2701.html.images" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/2701/2701-0.txt" },
    ],
  },
  {
    id: "mangadex:67e7453b-9ee5-4ae5-9316-215b03e4a71d",
    source: "manga-dex",
    kind: "manga",
    title: "Witch Hat Atelier",
    subtitle: "Tongari Boushi no Atelier",
    authors: ["Kamome Shirahama"],
    year: 2016,
    language: "ja",
    description:
      "In a world where magic is drawn with intricate glyph ink, Coco discovers the secret behind spellcraft and becomes apprentice to the mysterious witch Qifrey.",
    coverUrl: null,
    sourceUrl: "https://mangadex.org/title/67e7453b-9ee5-4ae5-9316-215b03e4a71d",
    tags: ["Fantasy", "Magic", "Seinen", "Award Winning"],
    rating: 4.8,
    downloads: 520000,
    status: "Ongoing",
    chapterCount: 84,
    formats: [
      {
        format: "cbz",
        label: "Save Chapter CBZ",
        url: "https://mangadex.org/title/67e7453b-9ee5-4ae5-9316-215b03e4a71d",
      },
      {
        format: "web",
        label: "MangaDex",
        url: "https://mangadex.org/title/67e7453b-9ee5-4ae5-9316-215b03e4a71d",
      },
    ],
  },
  {
    id: "openlibrary:OL45804W",
    source: "open-library",
    kind: "book",
    title: "The Great Gatsby",
    authors: ["F. Scott Fitzgerald"],
    year: 1925,
    language: "en",
    description:
      "Set on the glittering shores of Long Island in the summer of 1922, Nick Carraway observes the enigmatic millionaire Jay Gatsby and his longing for Daisy Buchanan.",
    coverUrl: "https://covers.openlibrary.org/b/id/8432047-L.jpg",
    sourceUrl: "https://openlibrary.org/works/OL45804W",
    tags: ["Jazz Age", "Classic Fiction", "Open Access"],
    rating: 4.5,
    downloads: 86400,
    status: "Open Access",
    isbn: "9780743273565",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/64317.epub3.images" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/64317/64317-0.txt" },
      { format: "web", label: "Open Library", url: "https://openlibrary.org/works/OL45804W" },
    ],
  },
  {
    id: "arxiv:1706.03762",
    source: "arxiv",
    kind: "paper",
    title: "Attention Is All You Need",
    authors: ["Ashish Vaswani", "Noam Shazeer", "Niki Parmar", "Jakob Uszkoreit"],
    year: 2017,
    language: "en",
    description:
      "Introduces the Transformer architecture based solely on attention mechanisms, dispensing with recurrence and convolutions entirely while achieving superior parallelizability and translation quality.",
    coverUrl: null,
    sourceUrl: "https://arxiv.org/abs/1706.03762",
    tags: ["cs.CL", "cs.LG", "Transformers", "Deep Learning"],
    rating: 4.9,
    downloads: 410000,
    status: "Open Access",
    formats: [
      { format: "pdf", label: "PDF", url: "https://arxiv.org/pdf/1706.03762.pdf" },
      { format: "web", label: "Abstract", url: "https://arxiv.org/abs/1706.03762" },
    ],
  },
  {
    id: "archive:meditations00marc",
    source: "internet-archive",
    kind: "book",
    title: "Meditations",
    authors: ["Marcus Aurelius"],
    year: 180,
    language: "en",
    description:
      "Private philosophical notebooks written by the Roman Emperor Marcus Aurelius on Stoic discipline, clarity of mind, duty, and impermanence.",
    coverUrl: "https://www.gutenberg.org/cache/epub/2680/pg2680.cover.medium.jpg",
    sourceUrl: "https://www.gutenberg.org/ebooks/2680",
    tags: ["Philosophy", "Stoicism", "Classical Antiquity"],
    rating: 4.8,
    downloads: 124900,
    status: "Public Domain",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/2680.epub3.images" },
      { format: "pdf", label: "PDF", url: "https://archive.org/download/meditations00marc/meditations00marc.pdf" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/2680/2680-0.txt" },
    ],
  },
  {
    id: "mangadex:58be6aa6-06cb-4ca5-bd20-f1392ce451fb",
    source: "manga-dex",
    kind: "manga",
    title: "Vinland Saga",
    authors: ["Makoto Yukimura"],
    year: 2005,
    language: "ja",
    description:
      "Raised on tales of the distant western land of Vinland, young Thorfinn grows from a vengeance-driven warrior into a seeker of peace across eleventh-century Europe.",
    coverUrl: null,
    sourceUrl: "https://mangadex.org/title/58be6aa6-06cb-4ca5-bd20-f1392ce451fb",
    tags: ["Historical", "Action", "Drama", "Seinen"],
    rating: 4.8,
    downloads: 615000,
    status: "Ongoing",
    chapterCount: 215,
    formats: [
      {
        format: "cbz",
        label: "Save Chapter CBZ",
        url: "https://mangadex.org/title/58be6aa6-06cb-4ca5-bd20-f1392ce451fb",
      },
      {
        format: "web",
        label: "MangaDex",
        url: "https://mangadex.org/title/58be6aa6-06cb-4ca5-bd20-f1392ce451fb",
      },
    ],
  },
  {
    id: "gutenberg:35",
    source: "gutenberg",
    kind: "book",
    title: "The Time Machine",
    authors: ["H. G. Wells"],
    year: 1895,
    language: "en",
    description:
      "A Victorian inventor journeys eight hundred thousand years into the future, encountering the gentle Eloi and the subterranean Morlocks in a haunting vision of human evolution.",
    coverUrl: "https://www.gutenberg.org/cache/epub/35/pg35.cover.medium.jpg",
    sourceUrl: "https://www.gutenberg.org/ebooks/35",
    tags: ["Science Fiction", "Time Travel", "Classic"],
    rating: 4.4,
    downloads: 79300,
    status: "Public Domain",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/35.epub3.images" },
      { format: "html", label: "HTML", url: "https://www.gutenberg.org/ebooks/35.html.images" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/35/35-0.txt" },
    ],
  },
  {
    id: "arxiv:1512.03385",
    source: "arxiv",
    kind: "paper",
    title: "Deep Residual Learning for Image Recognition",
    authors: ["Kaiming He", "Xiangyu Zhang", "Shaoqing Ren", "Jian Sun"],
    year: 2015,
    language: "en",
    description:
      "Presents a residual learning framework to ease the training of substantially deeper neural networks by reformulating layers as learning residual functions with skip connections.",
    coverUrl: null,
    sourceUrl: "https://arxiv.org/abs/1512.03385",
    tags: ["cs.CV", "ResNet", "Computer Vision"],
    rating: 4.8,
    downloads: 325000,
    status: "Open Access",
    formats: [
      { format: "pdf", label: "PDF", url: "https://arxiv.org/pdf/1512.03385.pdf" },
      { format: "web", label: "Abstract", url: "https://arxiv.org/abs/1512.03385" },
    ],
  },
  {
    id: "standard-ebooks:odyssey",
    source: "standard-ebooks",
    kind: "book",
    title: "The Odyssey",
    authors: ["Homer"],
    year: -725,
    language: "en",
    description:
      "Odysseus's ten-year voyage home to Ithaca after the fall of Troy — navigating sirens, cyclopes, gods, and the suitors besieging his palace.",
    coverUrl: "https://www.gutenberg.org/cache/epub/1727/pg1727.cover.medium.jpg",
    sourceUrl: "https://www.gutenberg.org/ebooks/1727",
    tags: ["Epic Poetry", "Mythology", "Classical"],
    rating: 4.6,
    downloads: 91200,
    status: "Standard Ebooks",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/1727.epub3.images" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/1727/1727-0.txt" },
    ],
  },
  {
    id: "gutenberg:345",
    source: "gutenberg",
    kind: "book",
    title: "Dracula",
    authors: ["Bram Stoker"],
    year: 1897,
    language: "en",
    description:
      "Told through journals, letters, and ship logs, Jonathan Harker's trip to Transylvania awakens an ancient vampire determined to cross to Victorian London.",
    coverUrl: "https://www.gutenberg.org/cache/epub/345/pg345.cover.medium.jpg",
    sourceUrl: "https://www.gutenberg.org/ebooks/345",
    tags: ["Gothic Horror", "Epistolary", "Classic"],
    rating: 4.5,
    downloads: 132000,
    status: "Public Domain",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/345.epub3.images" },
      { format: "mobi", label: "Kindle", url: "https://www.gutenberg.org/ebooks/345.kf8.images" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/345/345-0.txt" },
    ],
  },
  {
    id: "mangadex:d90ea6cb-7bc3-4d80-8af0-28557e6c4e17",
    source: "manga-dex",
    kind: "manga",
    title: "Dungeon Meshi",
    subtitle: "Delicious in Dungeon",
    authors: ["Ryoko Kui"],
    year: 2014,
    language: "ja",
    description:
      "Broke and stranded after a dragon defeats their party, Laios and his companions decide to survive their rescue mission by cooking the dungeon's monsters into gourmet meals.",
    coverUrl: null,
    sourceUrl: "https://mangadex.org/title/d90ea6cb-7bc3-4d80-8af0-28557e6c4e17",
    tags: ["Fantasy", "Comedy", "Adventure", "Cooking"],
    rating: 4.9,
    downloads: 498000,
    status: "Completed",
    chapterCount: 97,
    formats: [
      {
        format: "cbz",
        label: "Save Chapter CBZ",
        url: "https://mangadex.org/title/d90ea6cb-7bc3-4d80-8af0-28557e6c4e17",
      },
      {
        format: "web",
        label: "MangaDex",
        url: "https://mangadex.org/title/d90ea6cb-7bc3-4d80-8af0-28557e6c4e17",
      },
    ],
  },
  {
    id: "gutenberg:2554",
    source: "gutenberg",
    kind: "book",
    title: "Crime and Punishment",
    authors: ["Fyodor Dostoevsky"],
    year: 1866,
    language: "en",
    description:
      "Through the fevered alleys of Saint Petersburg, impoverished former student Rodion Raskolnikov wrestles with guilt, philosophy, and redemption after a desperate crime.",
    coverUrl: "https://www.gutenberg.org/cache/epub/2554/pg2554.cover.medium.jpg",
    sourceUrl: "https://www.gutenberg.org/ebooks/2554",
    tags: ["Psychological Fiction", "Russian Literature", "Classic"],
    rating: 4.7,
    downloads: 109400,
    status: "Public Domain",
    formats: [
      { format: "epub", label: "EPUB", url: "https://www.gutenberg.org/ebooks/2554.epub3.images" },
      { format: "txt", label: "Plain Text", url: "https://www.gutenberg.org/files/2554/2554-0.txt" },
    ],
  },
];

export function fallbackChaptersFor(item: CatalogItem): Chapter[] {
  const baseDate = Date.parse("2026-12-01T12:00:00Z");
  const titles = [
    "The Journey Begins",
    "Lanterns Over the Ridge",
    "Ink and Ash",
    "Across the Northern Sea",
    "The Quiet Archive",
    "Echoes of Tomorrow",
  ];
  return titles.map((t, i) => ({
    id: `demo-ch-${item.id}-${titles.length - i}`,
    mangaId: item.id,
    source: "manga-dex",
    volume: String(Math.ceil((titles.length - i) / 3)),
    chapter: String(titles.length - i),
    title: t,
    language: "en",
    scanlationGroup: "Folio Open Preview",
    pages: 6,
    publishedAt: new Date(baseDate - i * 86400 * 9 * 1000).toISOString(),
    externalUrl: null,
  }));
}

/**
 * Generates crisp artistic manga reader demo plates when offline or when a MangaDex
 * chapter is external-only, so the reader UX can always be previewed cleanly.
 */
export function generateDemoMangaPages(title: string, chapterLabel: string, count = 6): string[] {
  const scenes = [
    ["#141923", "#253447", "#4dd0e1", "PROLOGUE PANEL"],
    ["#1c1824", "#362b46", "#b388ff", "THE ARCHIVE HALL"],
    ["#16221e", "#26413a", "#69f0ae", "HORIZON PASS"],
    ["#231b17", "#423026", "#ffb74d", "EVENING CAMP"],
    ["#151f26", "#233947", "#80deea", "STARLIGHT MAP"],
    ["#1b1d24", "#2e3342", "#90caf9", "NEXT CHAPTER →"],
  ];

  return Array.from({ length: count }, (_, idx) => {
    const [bg1, bg2, acc, caption] = scenes[idx % scenes.length];
    const pageNum = idx + 1;
    const safeTitle = title.replace(/[<>&"]/g, "");
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 1160" width="800" height="1160">
      <defs>
        <linearGradient id="pbg" x1="0" y1="0" x2="0.4" y2="1">
          <stop offset="0%" stop-color="${bg1}"/>
          <stop offset="100%" stop-color="${bg2}"/>
        </linearGradient>
      </defs>
      <rect width="800" height="1160" fill="#0d0f13"/>
      <rect x="34" y="34" width="732" height="1092" rx="8" fill="url(#pbg)" stroke="#ffffff" stroke-opacity="0.18" stroke-width="2"/>
      <!-- Top wide establishing panel -->
      <rect x="58" y="64" width="684" height="390" rx="6" fill="#0b0e13" fill-opacity="0.55" stroke="#ffffff" stroke-opacity="0.22" stroke-width="2"/>
      <circle cx="${520 - idx * 35}" cy="195" r="76" fill="${acc}" fill-opacity="0.22"/>
      <circle cx="${520 - idx * 35}" cy="195" r="24" fill="#ffffff" fill-opacity="0.82"/>
      <path d="M58 360 L210 275 L340 330 L515 245 L742 340 L742 454 L58 454 Z" fill="${bg1}" fill-opacity="0.85"/>
      <path d="M58 400 L195 340 L390 385 L590 315 L742 378 L742 454 L58 454 Z" fill="#090c10" fill-opacity="0.9"/>
      <!-- Middle split panels -->
      <rect x="58" y="476" width="330" height="320" rx="6" fill="#0b0e13" fill-opacity="0.48" stroke="#ffffff" stroke-opacity="0.2" stroke-width="2"/>
      <rect x="412" y="476" width="330" height="320" rx="6" fill="#0b0e13" fill-opacity="0.48" stroke="#ffffff" stroke-opacity="0.2" stroke-width="2"/>
      <line x1="94" y1="538" x2="245" y2="538" stroke="${acc}" stroke-width="3" stroke-linecap="round"/>
      <text x="94" y="582" fill="#f3f6fa" font-family="Inter, Segoe UI, sans-serif" font-size="22" font-weight="700">${safeTitle.slice(0, 22)}</text>
      <text x="94" y="616" fill="#aeb7c4" font-family="Inter, Segoe UI, sans-serif" font-size="16">Chapter ${chapterLabel} · Page ${pageNum} / ${count}</text>
      <text x="94" y="685" fill="${acc}" font-family="Inter, Segoe UI, sans-serif" font-size="13" font-weight="700" letter-spacing="0.14em">${caption}</text>
      <!-- Speech bubble silhouette -->
      <rect x="448" y="530" width="258" height="128" rx="22" fill="#ffffff" fill-opacity="0.08" stroke="${acc}" stroke-opacity="0.45" stroke-width="1.5"/>
      <text x="577" y="585" text-anchor="middle" fill="#eef2f7" font-family="Inter, Segoe UI, sans-serif" font-size="16" font-weight="500">Folio Native Manga Reader</text>
      <text x="577" y="614" text-anchor="middle" fill="#9ea8b8" font-family="Inter, Segoe UI, sans-serif" font-size="13">Switch Single · Double · Strip below</text>
      <!-- Bottom wide cinematic panel -->
      <rect x="58" y="818" width="684" height="260" rx="6" fill="#0b0e13" fill-opacity="0.58" stroke="#ffffff" stroke-opacity="0.2" stroke-width="2"/>
      <path d="M58 1005 Q260 915 440 968 T742 938 L742 1078 L58 1078 Z" fill="${acc}" fill-opacity="0.16"/>
      <text x="400" y="1108" text-anchor="middle" fill="#8b95a6" font-family="ui-monospace, monospace" font-size="13">${String(pageNum).padStart(2, "0")} / ${String(count).padStart(2, "0")}</text>
    </svg>`;
    return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  });
}

export function fallbackBookText(item: CatalogItem): string {
  const author = item.authors.join(", ") || "Open Edition";
  return `${item.title}
by ${author}${item.year ? ` (${item.year})` : ""}

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Chapter I

${item.description || "This open-access edition is ready for reading directly inside Folio."}

When you open an ebook in Folio, the reader automatically strips away clutter so typography, line measure, and page rhythm take center stage. Switch between Dark, Warm Sepia, and Crisp Light paper themes from the floating glass dock below, or adjust font size and width with keyboard shortcuts.

In the native Tauri desktop app, Folio streams full EPUB, PDF, HTML, and Plain Text files directly to your local library folder with SHA-256 verification and remembers your exact reading position across sessions.

Chapter II

Use the Download buttons on the title sheet to save this edition in your preferred format (EPUB for e-readers, PDF for fixed-layout papers, or CBZ archives for MangaDex chapters).

Press ? at any time to view all keyboard shortcuts, or open Settings (Ctrl+,) to toggle between Lumina's signature Glass design and Neumorphic mode across ten contrast-checked accent colors.`;
}
