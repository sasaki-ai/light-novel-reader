import { defineStore } from "pinia";
import type { LocalBook } from "@/types";

export const useLibraryStore = defineStore("library", {
  state: () => ({
    books: [] as LocalBook[],
    sortBy: "lastOpenedAt" as "title" | "addedAt" | "lastOpenedAt",
    sortOrder: "desc" as "asc" | "desc",
  }),
  persist: true,
  getters: {
    sortedBooks(state): LocalBook[] {
      const sorted = [...state.books].sort((a, b) => {
        let cmp = 0;
        if (state.sortBy === "title") {
          cmp = a.title.localeCompare(b.title);
        } else if (state.sortBy === "addedAt") {
          cmp = a.addedAt.localeCompare(b.addedAt);
        } else {
          cmp = (a.lastOpenedAt || a.addedAt).localeCompare(
            b.lastOpenedAt || b.addedAt
          );
        }
        return state.sortOrder === "asc" ? cmp : -cmp;
      });
      return sorted;
    },
    getBookById(state) {
      return (id: number) => state.books.find((b) => b.id === id);
    },
  },
  actions: {
    addBook(book: LocalBook) {
      const existing = this.books.find((b) => b.fileHash === book.fileHash);
      if (existing) {
        Object.assign(existing, book);
      } else {
        this.books.unshift(book);
      }
    },
    removeBook(id: number) {
      this.books = this.books.filter((b) => b.id !== id);
    },
    updateProgress(bookId: number, percent: number) {
      const book = this.books.find((b) => b.id === bookId);
      if (book) {
        book.progressPercent = percent;
        book.lastOpenedAt = new Date().toISOString();
      }
    },
  },
});
