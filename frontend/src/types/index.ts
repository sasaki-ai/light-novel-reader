export interface BookMetadata {
  title: string;
  authors: string[];
  coverUrl?: string;
  description?: string;
  language: string;
  publisher?: string;
  chapterCount: number;
  chapters: ChapterInfo[];
  format: "EPUB" | "TXT";
  filePath: string;
  fileHash: string;
}

export interface ChapterInfo {
  index: number;
  title: string;
  href?: string;
  source: "toc" | "spine";
  nextTocIndex?: number;
}

export interface LocalBook {
  id: number;
  title: string;
  authors: string[];
  coverDataUrl?: string;
  format: "EPUB" | "TXT";
  filePath: string;
  fileHash: string;
  chapterCount: number;
  lastOpenedAt?: string;
  addedAt: string;
  progressPercent: number;
}

export interface ReadingProgress {
  bookId: number;
  chapterIndex: number;
  chapterTitle: string;
  cfi: string;
  percentage: number;
  updatedAt: string;
}

export interface Bookmark {
  id: number;
  bookId: number;
  chapterIndex: number;
  cfi: string;
  label: string;
  createdAt: string;
}

export interface ReaderSettings {
  fontSize: number;
  fontFamily: string;
  lineHeight: number;
  marginHorizontal: number;
  theme: "light" | "sepia" | "dark";
  paginationMode: "paginated" | "scroll";
}

export interface AppSettings {
  theme: "light" | "dark";
  language: string;
  syncEnabled: boolean;
  defaultReaderSettings: ReaderSettings;
}

export interface UserProfile {
  id: number;
  username: string;
  displayName: string;
  avatarUrl?: string;
  bio?: string;
}

export interface Review {
  id: number;
  userId: number;
  username: string;
  bookId: number;
  rating: number;
  title: string;
  body: string;
  spoilerTags: string[];
  likeCount: number;
  commentCount: number;
  createdAt: string;
}

export interface OnlineBook {
  id: number;
  title: string;
  authors: string[];
  coverUrl?: string;
  description?: string;
  language: string;
  status: "ONGOING" | "COMPLETED" | "HIATUS" | "DROPPED";
  genres: string[];
  tags: string[];
  averageRating: number;
  ratingCount: number;
  viewCount: number;
}

export interface SyncQueueItem {
  id: number;
  entityType: "PROGRESS" | "LIBRARY" | "BOOKMARK";
  entityId: number;
  operation: "CREATE" | "UPDATE" | "DELETE";
  payload: Record<string, unknown>;
}
