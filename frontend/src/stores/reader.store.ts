import { defineStore } from "pinia";
import type { BookMetadata, ReadingProgress, Bookmark, ReaderSettings } from "@/types";

export const useReaderStore = defineStore("reader", {
  state: () => ({
    currentBook: null as BookMetadata | null,
    currentChapterIndex: 0,
    chapterCfi: "" as string,
    progress: 0,
    bookmarks: [] as Bookmark[],
    readerSettings: {
      fontSize: 18,
      fontFamily: "serif",
      lineHeight: 1.8,
      marginHorizontal: 40,
      theme: "light" as "light" | "sepia" | "dark",
      paginationMode: "scroll" as "paginated" | "scroll",
    } as ReaderSettings,
    chapterContent: "" as string,
    isLoading: false,
  }),
  persist: true,
  getters: {
    currentChapter(state): string {
      return (
        state.currentBook?.chapters.find(
          (ch) => ch.index === state.currentChapterIndex
        )?.title ?? ""
      );
    },
    totalChapters(state): number {
      return state.currentBook?.chapterCount ?? 0;
    },
    hasPrevChapter(state): boolean {
      return state.currentChapterIndex > 0;
    },
    hasNextChapter(state): boolean {
      return (
        state.currentChapterIndex < (state.currentBook?.chapterCount ?? 0) - 1
      );
    },
  },
  actions: {
    setBook(book: BookMetadata) {
      this.currentBook = book;
      this.currentChapterIndex = 0;
      this.chapterCfi = "";
      this.progress = 0;
      this.chapterContent = "";
    },
    setChapter(index: number, content: string) {
      this.currentChapterIndex = index;
      this.chapterContent = content;
      this.chapterCfi = "";
      if (this.currentBook) {
        // Use TOC position (not spine index) for progress percentage
        const tocPos = this.currentBook.chapters.findIndex(
          (ch) => ch.index === index
        );
        if (tocPos >= 0) {
          this.progress = Math.round(
            ((tocPos + 1) / this.currentBook.chapterCount) * 100
          );
        }
      }
    },
    updateCfi(cfi: string) {
      this.chapterCfi = cfi;
    },
    restoreProgress(progress: ReadingProgress) {
      this.currentChapterIndex = progress.chapterIndex;
      this.chapterCfi = progress.cfi;
      this.progress = progress.percentage;
    },
    updateSettings(settings: Partial<ReaderSettings>) {
      Object.assign(this.readerSettings, settings);
    },
    addBookmark(bookmark: Bookmark) {
      this.bookmarks.push(bookmark);
    },
    removeBookmark(id: number) {
      this.bookmarks = this.bookmarks.filter((b) => b.id !== id);
    },
    getBookmarksForBook(bookId: number): Bookmark[] {
      return this.bookmarks.filter((b) => b.bookId === bookId);
    },
    closeBook() {
      this.currentBook = null;
      this.currentChapterIndex = 0;
      this.chapterCfi = "";
      this.progress = 0;
      this.chapterContent = "";
    },
  },
});
