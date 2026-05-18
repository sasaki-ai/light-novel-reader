import { invoke } from "@tauri-apps/api/core";
import type { BookMetadata, LocalBook, ReadingProgress, Bookmark } from "@/types";

export async function importBook(filePath: string): Promise<BookMetadata> {
  return invoke<BookMetadata>("import_book", { filePath });
}

export async function getChapter(
  filePath: string,
  chapterIndex: number,
  endSpineIndex?: number
): Promise<string> {
  return invoke<string>("get_chapter", {
    filePath,
    chapterIndex,
    endSpineIndex: endSpineIndex ?? null,
  });
}

export async function searchInBook(
  filePath: string,
  query: string
): Promise<{ chapterIndex: number; context: string }[]> {
  return invoke("search_in_book", { filePath, query });
}

export async function saveLocalProgress(
  bookId: number,
  chapterIndex: number,
  chapterTitle: string,
  cfi: string,
  percentage: number
): Promise<void> {
  return invoke("save_local_progress", {
    bookId,
    chapterIndex,
    chapterTitle,
    cfi,
    percentage,
  });
}

export async function getLocalProgress(
  bookId: number
): Promise<ReadingProgress | null> {
  return invoke<ReadingProgress | null>("get_local_progress", { bookId });
}

export async function saveLocalBook(metadata: BookMetadata): Promise<LocalBook> {
  return invoke<LocalBook>("save_local_book", { metadata });
}

export async function deleteLocalBook(id: number): Promise<void> {
  return invoke("delete_local_book", { id });
}

export async function updateBookTitle(
  id: number,
  title: string
): Promise<void> {
  return invoke("update_book_title", { id, title });
}

export async function getLocalBooks(): Promise<LocalBook[]> {
  return invoke<LocalBook[]>("get_local_books");
}

export async function addBookmark(
  bookId: number,
  chapterIndex: number,
  cfi: string,
  label: string
): Promise<Bookmark> {
  return invoke<Bookmark>("add_bookmark", { bookId, chapterIndex, cfi, label });
}

export async function removeBookmark(id: number): Promise<void> {
  return invoke("remove_bookmark", { id });
}

export async function getBookmarks(bookId: number): Promise<Bookmark[]> {
  return invoke<Bookmark[]>("get_bookmarks", { bookId });
}

export async function openFileDialog(): Promise<string | null> {
  return invoke<string | null>("open_file_dialog");
}

export async function dumpImages(filePath: string): Promise<string> {
  return invoke<string>("dump_images", { filePath });
}
