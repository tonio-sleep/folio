export type MediaKind = "book" | "manga" | "paper";

export type SourceId =
  | "gutenberg"
  | "open-library"
  | "internet-archive"
  | "standard-ebooks"
  | "arxiv"
  | "manga-dex"
  | "opds";

export type BookFormat = "epub" | "pdf" | "cbz" | "txt" | "html" | "mobi" | "web";

export type SortOrder = "relevance" | "popular" | "recent" | "title-asc" | "year-desc";

export type ThemeMode = "system" | "dark" | "light";
export type DesignStyle = "glass" | "neumorphic";
export type AccentName =
  | "cyan"
  | "blue"
  | "teal"
  | "indigo"
  | "violet"
  | "rose"
  | "orange"
  | "red"
  | "green"
  | "yellow";

export type ReaderMode = "single" | "double" | "strip";
export type FitMode = "height" | "width" | "original";
export type VolumeDownloadMode = "folder" | "single-cbz";
export type ContentRating = "safe" | "suggestive" | "erotica" | "pornographic";
export type ViewLayout = "grid" | "list";
export type ReadingStatus = "unread" | "reading" | "completed" | "plan-to-read" | "on-hold";

export type NavView = "discover" | "continue" | "library" | "favorites" | "collection";

export interface FormatLink {
  format: BookFormat;
  label: string;
  url: string;
  mimeType?: string | null;
  sizeBytes?: number | null;
}

export interface CatalogItem {
  id: string;
  source: SourceId;
  kind: MediaKind;
  title: string;
  subtitle?: string | null;
  authors: string[];
  year?: number | null;
  language?: string | null;
  description?: string | null;
  coverUrl?: string | null;
  sourceUrl?: string | null;
  tags: string[];
  rating?: number | null;
  downloads?: number | null;
  status?: string | null;
  isbn?: string | null;
  formats: FormatLink[];
  chapterCount?: number | null;
}

export interface Chapter {
  id: string;
  mangaId: string;
  source: SourceId;
  volume?: string | null;
  chapter?: string | null;
  title?: string | null;
  language: string;
  scanlationGroup?: string | null;
  pages: number;
  publishedAt?: string | null;
  externalUrl?: string | null;
  altCount?: number;
  isExternal?: boolean;
}

export interface VolumeGroup {
  volume: string;
  label: string;
  chapters: Chapter[];
  totalPages: number;
  chapterRange: string;
}

export interface ChapterPages {
  chapterId: string;
  baseUrl: string;
  hash: string;
  pages: string[];
  dataSaverPages: string[];
}

export interface BookChapter {
  title: string;
  paragraphs: string[];
}

export interface BookContent {
  title: string;
  authors: string[];
  format: BookFormat;
  chapters: BookChapter[];
  pdfUrl?: string | null;
  sourceNote: string;
}

export interface Bookmark {
  id: string;
  label: string;
  chapterId?: string | null;
  chapterIndex?: number | null;
  page?: number | null;
  createdAt: string;
}

export interface SearchQuery {
  q: string;
  kind?: MediaKind | null;
  sources: SourceId[];
  sort: SortOrder;
  language?: string | null;
  page: number;
  limit: number;
  contentRatings?: ContentRating[];
}

export interface SearchBatchEvent {
  requestId: string;
  source: SourceId;
  sourceName: string;
  items: CatalogItem[];
  doneCount: number;
  totalSources: number;
  warning?: string | null;
}

export interface SearchResult {
  items: CatalogItem[];
  total: number;
  page: number;
  hasMore: boolean;
  warnings: string[];
}

export interface LibraryEntry {
  item: CatalogItem;
  localPath?: string | null;
  format?: BookFormat | null;
  fileSize?: number | null;
  sha256?: string | null;
  addedAt: string;
  lastOpenedAt?: string | null;
  progressPercent: number;
  lastChapterId?: string | null;
  lastPage?: number | null;
  favorite: boolean;
  status?: ReadingStatus;
  collections?: string[];
  bookmarks?: Bookmark[];
}

export interface OpdsFeed {
  id: string;
  name: string;
  url: string;
  enabled: boolean;
}

export interface Settings {
  theme: ThemeMode;
  design: DesignStyle;
  accent: AccentName;
  downloadDir: string;
  mangaLang: string;
  dataSaver: boolean;
  readerMode: ReaderMode;
  readerRtl: boolean;
  invertReaderArrows?: boolean;
  enabledSources: SourceId[];
  opdsFeeds: OpdsFeed[];
  volumeDownloadMode: VolumeDownloadMode;
  organizeSubfolders: boolean;
  deduplicateChapters: boolean;
  contentRatings: ContentRating[];
}

export interface DownloadTask {
  id: string;
  itemId: string;
  title: string;
  detail?: string;
  format: BookFormat;
  percent: number;
  bytesReceived: number;
  totalBytes?: number | null;
  status: "downloading" | "completed" | "failed";
  localPath?: string;
  error?: string;
}

export interface DownloadProgressPayload {
  taskId: string;
  title: string;
  detail?: string | null;
  bytesReceived: number;
  totalBytes?: number | null;
  percent: number;
  status: string;
}

export interface VolumeDownloadOutcome {
  outputPath: string;
  chaptersDownloaded: number;
  chaptersSkipped: number;
  totalBytes: number;
}

export interface SourceMeta {
  id: SourceId;
  name: string;
  shortName: string;
  kind: MediaKind;
  description: string;
}

export const SOURCES_META: readonly SourceMeta[] = [
  {
    id: "gutenberg",
    name: "Project Gutenberg",
    shortName: "Gutenberg",
    kind: "book",
    description: "70,000+ free public-domain books in EPUB, Kindle, HTML, and Plain Text via Gutendex.",
  },
  {
    id: "open-library",
    name: "Open Library",
    shortName: "Open Library",
    kind: "book",
    description: "Internet Archive open book catalog with editions, ISBN lookup, and open-access scans.",
  },
  {
    id: "internet-archive",
    name: "Internet Archive",
    shortName: "Archive",
    kind: "book",
    description: "Digitized public-domain texts and historical editions in EPUB, PDF, and TXT.",
  },
  {
    id: "standard-ebooks",
    name: "Standard Ebooks",
    shortName: "Standard Ebooks",
    kind: "book",
    description: "Carefully typeset public-domain EPUB editions via OPDS catalog.",
  },
  {
    id: "manga-dex",
    name: "MangaDex",
    shortName: "MangaDex",
    kind: "manga",
    description: "Official public MangaDex v5 catalog, paginated volumes, reader, and zero-duplicate CBZ saver.",
  },
  {
    id: "arxiv",
    name: "arXiv",
    shortName: "arXiv",
    kind: "paper",
    description: "Open-access scientific papers, preprints, and monographs in direct PDF.",
  },
];

export const READING_STATUS_LABELS: Record<ReadingStatus, string> = {
  unread: "Unread",
  reading: "Reading",
  "plan-to-read": "Plan to Read",
  "on-hold": "On Hold",
  completed: "Completed",
};
