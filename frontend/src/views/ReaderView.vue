<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, nextTick, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { useReaderStore } from "@/stores/reader.store";
import { useLibraryStore } from "@/stores/library.store";
import {
  importBook,
  getChapter,
  getLocalProgress,
  saveLocalProgress,
  searchInBook,
  addBookmark,
  removeBookmark,
  getBookmarks,
} from "@/services/tauriCommands";
import type { Bookmark } from "@/types";
import {
  ArrowLeft,
  Search,
  CollectionTag,
  Setting,
  List,
  ArrowLeftBold,
  ArrowRightBold,
  ArrowDown,
  Plus,
  Delete,
  WarningFilled,
  Fold,
  Expand,
  Picture,
} from "@element-plus/icons-vue";

const route = useRoute();
const router = useRouter();
const reader = useReaderStore();
const library = useLibraryStore();

const bookId = computed(() => Number(route.params.id));
const book = computed(() => library.getBookById(bookId.value));

// Drawers / dialogs
const showToc = ref(false);
const showSearch = ref(false);
const showSettings = ref(false);
const showBookmarks = ref(false);
const showSidebar = ref(true);

// Search
const searchQuery = ref("");
const searchResults = ref<{ chapterIndex: number; context: string }[]>([]);
const searching = ref(false);

// Bookmarks
const bookmarkLabel = ref("");
const bookmarks = ref<Bookmark[]>([]);

const chapterHtml = ref("");

const themeClass = computed(() => `theme-${reader.readerSettings.theme}`);

const readerStyle = computed(() => ({
  fontSize: `${reader.readerSettings.fontSize}px`,
  fontFamily: reader.readerSettings.fontFamily,
  lineHeight: reader.readerSettings.lineHeight,
  padding: `0 ${reader.readerSettings.marginHorizontal}px`,
}));

const themeNames: Record<string, string> = { light: "浅色", sepia: "护眼", dark: "深色" };
const themeLabel = computed(() => themeNames[reader.readerSettings.theme] || "浅色");

// ── Navigation ────────────────────────────────────
const loadError = ref("");

async function loadChapter(index: number) {
  if (!book.value) return;
  reader.isLoading = true;
  loadError.value = "";
  try {
    const ch = reader.currentBook?.chapters.find((c) => c.index === index);
    const content = await getChapter(book.value.filePath, index, ch?.nextTocIndex);
    if (!content || content.trim().length === 0) {
      loadError.value = "章节内容为空";
      return;
    }
    reader.setChapter(index, content);
    chapterHtml.value = content;
    library.updateProgress(bookId.value, reader.progress);
    await saveLocalProgress(
      bookId.value,
      index,
      reader.currentChapter,
      reader.chapterCfi,
      reader.progress
    );
  } catch (e) {
    console.error("Failed to load chapter:", e);
    loadError.value = `加载失败: ${e}`;
  } finally {
    reader.isLoading = false;
  }
}

// Current position in the TOC chapter list (find by spine index)
const tocPosition = computed(() => {
  return reader.currentBook?.chapters.findIndex(
    (ch) => ch.index === reader.currentChapterIndex
  ) ?? -1;
});

const canGoPrev = computed(() => tocPosition.value > 0);
const canGoNext = computed(() => {
  const chapters = reader.currentBook?.chapters;
  return chapters ? tocPosition.value >= 0 && tocPosition.value < chapters.length - 1 : false;
});

function prevChapter() {
  if (!canGoPrev.value || !reader.currentBook) return;
  const prev = reader.currentBook.chapters[tocPosition.value - 1];
  loadChapter(prev.index);
}

function nextChapter() {
  if (!canGoNext.value || !reader.currentBook) return;
  const next = reader.currentBook.chapters[tocPosition.value + 1];
  loadChapter(next.index);
}

// Scroll sidebar to active chapter
const tocListRef = ref<HTMLElement | null>(null);
watch(
  () => reader.currentChapterIndex,
  async () => {
    await nextTick();
    const el = tocListRef.value?.querySelector(".toc-sidebar-item.active");
    el?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
);

function goBack() {
  reader.closeBook();
  router.push("/library");
}

function jumpToChapter(index: number) {
  showToc.value = false;
  showSearch.value = false;
  currentPage.value = 0;
  loadChapter(index);
}

// ── Pagination ────────────────────────────────────
const isPaginated = computed(
  () => reader.readerSettings.paginationMode === "paginated"
);
const currentPage = ref(0);
const totalPages = ref(1);
const goToLastPage = ref(false);
const contentWrapperRef = ref<HTMLElement | null>(null);
const contentAreaRef = ref<HTMLElement | null>(null);

function recalcPages() {
  if (!contentAreaRef.value || !contentWrapperRef.value) return;
  const pageHeight = contentAreaRef.value.clientHeight;
  const contentHeight = contentWrapperRef.value.scrollHeight;
  totalPages.value = Math.max(1, Math.ceil(contentHeight / pageHeight));
}

function goToPage(page: number) {
  currentPage.value = Math.max(0, Math.min(page, totalPages.value - 1));
  if (contentWrapperRef.value && contentAreaRef.value) {
    const offset = currentPage.value * contentAreaRef.value.clientHeight;
    contentWrapperRef.value.style.transform = `translateY(-${offset}px)`;
  }
}

function nextPage() {
  if (currentPage.value < totalPages.value - 1) {
    goToPage(currentPage.value + 1);
  } else if (canGoNext.value) {
    // Last page of chapter → next chapter
    nextChapter();
    currentPage.value = 0;
  }
}

function prevPage() {
  if (currentPage.value > 0) {
    goToPage(currentPage.value - 1);
  } else if (canGoPrev.value && reader.currentBook) {
    const prev = reader.currentBook.chapters[tocPosition.value - 1];
    goToLastPage.value = true;
    loadChapter(prev.index);
  }
}

// After loading a chapter, reset page and recalculate
// Use double rAF to let browser decode images and perform layout before measuring
watch([chapterHtml, isPaginated], async () => {
  await nextTick();
  await new Promise((r) => requestAnimationFrame(r));
  await new Promise((r) => requestAnimationFrame(r));
  recalcPages();
  if (goToLastPage.value) {
    goToLastPage.value = false;
    goToPage(totalPages.value - 1);
  } else {
    currentPage.value = 0;
    if (contentWrapperRef.value) {
      contentWrapperRef.value.style.transform = "translateY(0px)";
    }
  }
});

// Recalculate pages on resize or when content height changes (images render)
let resizeHandler: (() => void) | null = null;
let contentObserver: ResizeObserver | null = null;
onMounted(() => {
  resizeHandler = () => recalcPages();
  window.addEventListener("resize", resizeHandler);
  if (contentWrapperRef.value) {
    contentObserver = new ResizeObserver(() => recalcPages());
    contentObserver.observe(contentWrapperRef.value);
  }
});
onUnmounted(() => {
  if (resizeHandler) window.removeEventListener("resize", resizeHandler);
  if (contentObserver) contentObserver.disconnect();
});

// ── Theme ─────────────────────────────────────────
function cycleTheme() {
  const themes = ["light", "sepia", "dark"] as const;
  const idx = themes.indexOf(reader.readerSettings.theme);
  reader.updateSettings({ theme: themes[(idx + 1) % themes.length] });
}

// ── Search ────────────────────────────────────────
async function doSearch() {
  if (!book.value || !searchQuery.value.trim()) return;
  searching.value = true;
  try {
    searchResults.value = await searchInBook(
      book.value.filePath,
      searchQuery.value.trim()
    );
  } catch (e) {
    console.error("Search failed:", e);
    searchResults.value = [];
  } finally {
    searching.value = false;
  }
}

// ── Bookmarks ─────────────────────────────────────
async function loadBookmarks() {
  if (!book.value) return;
  try {
    bookmarks.value = await getBookmarks(bookId.value);
  } catch {
    bookmarks.value = [];
  }
}

async function handleAddBookmark() {
  if (!book.value || !bookmarkLabel.value.trim()) return;
  try {
    const bm = await addBookmark(
      bookId.value,
      reader.currentChapterIndex,
      reader.chapterCfi,
      bookmarkLabel.value.trim()
    );
    bookmarks.value.unshift(bm);
    bookmarkLabel.value = "";
  } catch (e) {
    console.error("Failed to add bookmark:", e);
  }
}

async function handleRemoveBookmark(id: number) {
  try {
    await removeBookmark(id);
    bookmarks.value = bookmarks.value.filter((b) => b.id !== id);
  } catch (e) {
    console.error("Failed to remove bookmark:", e);
  }
}

// ── Lifecycle ─────────────────────────────────────
onMounted(async () => {
  if (!book.value) {
    router.push("/library");
    return;
  }
  // Re-parse book to get full metadata (chapters list) for reader store
  try {
    const metadata = await importBook(book.value.filePath);
    reader.setBook(metadata);
  } catch (e) {
    console.error("Failed to load book metadata:", e);
  }
  const progress = await getLocalProgress(bookId.value);
  const startIndex = progress?.chapterIndex ?? 0;
  reader.currentChapterIndex = startIndex;
  await loadChapter(startIndex);
  if (progress?.cfi) reader.chapterCfi = progress.cfi;
  await loadBookmarks();
});
</script>

<template>
  <div class="reader-page" :class="themeClass">
    <!-- ═══ TOP BAR ═══ -->
    <div class="reader-topbar">
      <el-button text @click="goBack">
        <el-icon><ArrowLeft /></el-icon>
        返回
      </el-button>
      <span class="chapter-title">{{ reader.currentChapter }}</span>
      <div class="topbar-actions">
        <el-button text @click="showSidebar = !showSidebar" title="目录侧栏">
          <el-icon><Fold v-if="showSidebar" /><Expand v-else /></el-icon>
        </el-button>
        <el-button text @click="showSearch = !showSearch" title="搜索">
          <el-icon><Search /></el-icon>
        </el-button>
        <el-button text @click="showBookmarks = !showBookmarks; loadBookmarks()" title="书签">
          <el-icon><CollectionTag /></el-icon>
        </el-button>
        <el-button text @click="showSettings = !showSettings" title="设置">
          <el-icon><Setting /></el-icon>
        </el-button>
      </div>
    </div>

    <!-- ═══ MAIN AREA: SIDEBAR + CONTENT ═══ -->
    <div class="reader-main">
      <aside v-show="showSidebar" class="toc-sidebar">
        <div class="toc-sidebar-header">目录</div>
        <div ref="tocListRef" class="toc-sidebar-list">
          <div
            v-for="(ch, i) in reader.currentBook?.chapters"
            :key="ch.index"
            class="toc-sidebar-item"
            :class="{ active: ch.index === reader.currentChapterIndex }"
            @click="jumpToChapter(ch.index)"
          >
            <span class="toc-idx">{{ i + 1 }}</span>
            <span class="toc-label">{{ ch.title }}</span>
          </div>
        </div>
      </aside>

      <div
        ref="contentAreaRef"
        class="reader-content"
        :class="{ paginated: isPaginated }"
        v-loading="reader.isLoading"
      >
        <div v-show="loadError" class="reader-error">
          <el-icon :size="32"><WarningFilled /></el-icon>
          <p>{{ loadError }}</p>
          <el-button @click="loadChapter(reader.currentChapterIndex)">重试</el-button>
        </div>
        <div
          v-show="!loadError"
          ref="contentWrapperRef"
          class="chapter-html"
          :class="{ paginated: isPaginated }"
          v-html="chapterHtml"
          :style="readerStyle"
        />
      </div>
    </div>

    <!-- ═══ BOTTOM BAR ═══ -->
    <div class="reader-bottombar">
      <!-- Chapter navigation -->
      <el-button text :disabled="!canGoPrev" @click="prevChapter">
        <el-icon><ArrowLeftBold /></el-icon> 上一章
      </el-button>

      <!-- Page navigation (paginated mode only) -->
      <div v-if="isPaginated" class="page-nav">
        <el-button text :disabled="currentPage <= 0" @click="prevPage">
          <el-icon><ArrowLeftBold /></el-icon>
        </el-button>
        <span class="progress-text">{{ currentPage + 1 }} / {{ totalPages }} 页</span>
        <el-button
          text
          :disabled="currentPage >= totalPages - 1 && !canGoNext"
          @click="nextPage"
        >
          <el-icon><ArrowRightBold /></el-icon>
        </el-button>
      </div>

      <!-- Chapter progress (scroll mode) -->
      <span v-else class="progress-text">
        {{ tocPosition + 1 }} / {{ reader.totalChapters }}
      </span>

      <el-button text :disabled="!canGoNext" @click="nextChapter">
        下一章 <el-icon><ArrowRightBold /></el-icon>
      </el-button>
    </div>

    <!-- ═══ TOC DRAWER ═══ -->
    <el-drawer v-model="showToc" title="目录" size="300px">
      <div
        v-for="(ch, i) in reader.currentBook?.chapters"
        :key="ch.index"
        class="toc-item"
        :class="{ active: ch.index === reader.currentChapterIndex }"
        @click="jumpToChapter(ch.index); showToc = false"
      >
        <span class="toc-item-idx">{{ i + 1 }}</span>
        {{ ch.title }}
      </div>
    </el-drawer>

    <!-- ═══ SEARCH DRAWER ═══ -->
    <el-drawer v-model="showSearch" title="书内搜索" size="360px">
      <div class="search-bar">
        <el-input
          v-model="searchQuery"
          placeholder="输入关键词..."
          @keyup.enter="doSearch"
        >
          <template #append>
            <el-button :loading="searching" @click="doSearch">
              <el-icon><Search /></el-icon>
            </el-button>
          </template>
        </el-input>
      </div>
      <div v-if="searchResults.length > 0" class="search-results">
        <p class="result-count">找到 {{ searchResults.length }} 条结果</p>
        <div
          v-for="(r, i) in searchResults"
          :key="i"
          class="search-result-item"
          @click="jumpToChapter(r.chapterIndex)"
        >
          <p class="result-chapter">
            {{ reader.currentBook?.chapters[r.chapterIndex]?.title ?? `第${r.chapterIndex + 1}章` }}
          </p>
          <p class="result-context">{{ r.context }}</p>
        </div>
      </div>
      <el-empty v-else-if="!searching && searchQuery" description="未找到匹配内容" />
    </el-drawer>

    <!-- ═══ SETTINGS DRAWER ═══ -->
    <el-drawer v-model="showSettings" title="阅读设置" size="300px">
      <div class="settings-section">
        <h4>主题</h4>
        <div class="theme-buttons">
          <el-button
            v-for="t in (['light','sepia','dark'] as const)"
            :key="t"
            :type="reader.readerSettings.theme === t ? 'primary' : ''"
            @click="reader.updateSettings({ theme: t })"
          >
            {{ themeNames[t] }}
          </el-button>
        </div>
      </div>
      <el-divider />
      <div class="settings-section">
        <h4>字号: {{ reader.readerSettings.fontSize }}px</h4>
        <el-slider
          :model-value="reader.readerSettings.fontSize"
          :min="12"
          :max="32"
          :step="1"
          show-input
          @update:model-value="reader.updateSettings({ fontSize: $event })"
        />
      </div>
      <el-divider />
      <div class="settings-section">
        <h4>行高: {{ reader.readerSettings.lineHeight }}</h4>
        <el-slider
          :model-value="reader.readerSettings.lineHeight"
          :min="1.2"
          :max="3.0"
          :step="0.1"
          show-input
          @update:model-value="reader.updateSettings({ lineHeight: $event })"
        />
      </div>
      <el-divider />
      <div class="settings-section">
        <h4>字体</h4>
        <el-select
          :model-value="reader.readerSettings.fontFamily"
          @update:model-value="reader.updateSettings({ fontFamily: $event })"
          style="width: 100%"
        >
          <el-option label="宋体 (serif)" value="serif" />
          <el-option label="黑体 (sans-serif)" value="sans-serif" />
          <el-option label="楷体 (KaiTi)" value="KaiTi, STKaiti, serif" />
        </el-select>
      </div>
      <el-divider />
      <div class="settings-section">
        <h4>翻页模式</h4>
        <el-radio-group
          :model-value="reader.readerSettings.paginationMode"
          @change="reader.updateSettings({ paginationMode: $event as 'paginated' | 'scroll' })"
        >
          <el-radio value="scroll">滚动</el-radio>
          <el-radio value="paginated">翻页</el-radio>
        </el-radio-group>
      </div>
    </el-drawer>

    <!-- ═══ BOOKMARKS DRAWER ═══ -->
    <el-drawer v-model="showBookmarks" title="书签" size="320px">
      <div class="bookmark-add">
        <el-input
          v-model="bookmarkLabel"
          placeholder="书签名称..."
          @keyup.enter="handleAddBookmark"
        >
          <template #append>
            <el-button @click="handleAddBookmark" :disabled="!bookmarkLabel.trim()">
              <el-icon><Plus /></el-icon>
            </el-button>
          </template>
        </el-input>
      </div>
      <div v-if="bookmarks.length > 0" class="bookmark-list">
        <div
          v-for="bm in bookmarks"
          :key="bm.id"
          class="bookmark-item"
          @click="jumpToChapter(bm.chapterIndex)"
        >
          <div class="bookmark-info">
            <p class="bookmark-label">{{ bm.label }}</p>
            <p class="bookmark-chapter">
              {{ reader.currentBook?.chapters[bm.chapterIndex]?.title ?? `第${bm.chapterIndex + 1}章` }}
            </p>
          </div>
          <el-button
            text
            type="danger"
            size="small"
            @click.stop="handleRemoveBookmark(bm.id)"
          >
            <el-icon><Delete /></el-icon>
          </el-button>
        </div>
      </div>
      <el-empty v-else description="暂无书签" />
    </el-drawer>
  </div>
</template>

<style scoped>
/* ── Page Layout ─────────────────────────────── */
.reader-page {
  height: 100%;
  display: flex;
  flex-direction: column;
  background: #f5f5f5;
}

.reader-page.theme-light  { background: #fff;    color: #333;    }
.reader-page.theme-sepia  { background: #f4ecd8; color: #5b4636; }
.reader-page.theme-dark   { background: #1a1a1a; color: #ccc;    }

/* ── Top Bar ─────────────────────────────────── */
.reader-topbar {
  display: flex;
  align-items: center;
  padding: 8px 16px;
  border-bottom: 1px solid var(--el-border-color-lighter);
  gap: 12px;
  flex-shrink: 0;
}

.chapter-title {
  flex: 1;
  text-align: center;
  font-size: 14px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.topbar-actions {
  display: flex;
  gap: 4px;
}

/* ── Main Area (sidebar + content) ───────────── */
.reader-main {
  flex: 1;
  display: flex;
  overflow: hidden;
}

/* ── TOC Sidebar ─────────────────────────────── */
.toc-sidebar {
  width: 220px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  border-right: 1px solid var(--el-border-color-lighter);
  background: var(--el-bg-color);
}

.toc-sidebar-header {
  padding: 12px 16px;
  font-size: 13px;
  font-weight: 600;
  color: var(--el-text-color-secondary);
  border-bottom: 1px solid var(--el-border-color-lighter);
  flex-shrink: 0;
}

.toc-sidebar-list {
  flex: 1;
  overflow-y: auto;
  padding: 4px 0;
}

.toc-sidebar-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 16px;
  cursor: pointer;
  transition: background 0.15s;
  font-size: 13px;
}

.toc-sidebar-item:hover {
  background: var(--el-color-primary-light-9);
}

.toc-sidebar-item.active {
  background: var(--el-color-primary-light-8);
  color: var(--el-color-primary);
  font-weight: 600;
}

.toc-idx {
  font-size: 11px;
  color: var(--el-text-color-placeholder);
  min-width: 20px;
  text-align: right;
  flex-shrink: 0;
}

.toc-label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.toc-sidebar-section-header {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 16px;
  font-size: 12px;
  color: var(--el-text-color-secondary);
  cursor: pointer;
  border-top: 1px solid var(--el-border-color-lighter);
  margin-top: 4px;
  user-select: none;
}
.toc-sidebar-section-header:hover {
  background: var(--el-color-primary-light-9);
}

.illustration-item {
  padding-left: 24px;
}
.illustration-item .toc-label {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}
.illu-idx {
  color: var(--el-color-primary);
}

/* ── TOC Drawer items ────────────────────────── */
.toc-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 16px;
  cursor: pointer;
  border-radius: 6px;
  font-size: 14px;
  transition: background 0.15s;
}
.toc-item:hover {
  background: var(--el-color-primary-light-9);
}
.toc-item.active {
  background: var(--el-color-primary-light-8);
  color: var(--el-color-primary);
  font-weight: 600;
}
.toc-item-idx {
  font-size: 11px;
  color: var(--el-text-color-placeholder);
  min-width: 20px;
}

.illu-section-title {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 16px;
  font-size: 13px;
  color: var(--el-text-color-secondary);
  cursor: pointer;
  user-select: none;
}
.illu-section-title:hover {
  background: var(--el-color-primary-light-9);
}

.illu-item {
  padding-left: 24px;
  font-size: 13px;
  color: var(--el-text-color-secondary);
}

/* ── Content ─────────────────────────────────── */
.reader-content {
  flex: 1;
  overflow-y: auto;
  display: flex;
  justify-content: center;
}

.reader-content.paginated {
  overflow: hidden;
}

.chapter-html {
  max-width: 800px;
  width: 100%;
  padding: 24px 40px;
}

.chapter-html.paginated {
  padding-bottom: 48px;
  transition: transform 0.3s ease;
}

.chapter-html :deep(img) {
  max-width: 100%;
  height: auto;
}

/* ── Page navigation ────────────────────────── */
.page-nav {
  display: flex;
  align-items: center;
  gap: 8px;
}

/* ── Bottom Bar ──────────────────────────────── */
.reader-bottombar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 16px;
  border-top: 1px solid var(--el-border-color-lighter);
  flex-shrink: 0;
}

.progress-text {
  font-size: 13px;
  color: var(--el-text-color-secondary);
}

/* ── TOC ─────────────────────────────────────── */
.toc-item {
  padding: 10px 16px;
  cursor: pointer;
  border-radius: 6px;
  transition: background 0.2s;
}

.toc-item:hover  { background: var(--el-color-primary-light-9); }
.toc-item.active { color: var(--el-color-primary); font-weight: 600; }

/* ── Search ──────────────────────────────────── */
.search-bar {
  margin-bottom: 16px;
}

.result-count {
  font-size: 13px;
  color: var(--el-text-color-secondary);
  margin-bottom: 12px;
}

.search-result-item {
  padding: 10px 8px;
  cursor: pointer;
  border-radius: 6px;
  margin-bottom: 8px;
  border: 1px solid var(--el-border-color-lighter);
  transition: background 0.15s;
}

.search-result-item:hover {
  background: var(--el-color-primary-light-9);
}

.result-chapter {
  font-size: 13px;
  font-weight: 600;
  margin-bottom: 4px;
}

.result-context {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  word-break: break-all;
}

/* ── Settings ────────────────────────────────── */
.settings-section h4 {
  margin-bottom: 12px;
  font-size: 14px;
}

.theme-buttons {
  display: flex;
  gap: 8px;
}

/* ── Bookmarks ───────────────────────────────── */
.bookmark-add {
  margin-bottom: 16px;
}

.bookmark-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 8px;
  cursor: pointer;
  border-radius: 6px;
  margin-bottom: 6px;
  border: 1px solid var(--el-border-color-lighter);
  transition: background 0.15s;
}

.bookmark-item:hover {
  background: var(--el-color-primary-light-9);
}

.bookmark-label {
  font-size: 14px;
  font-weight: 500;
}

.bookmark-chapter {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  margin-top: 2px;
}

.reader-error {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  color: var(--el-text-color-secondary);
  padding: 48px;
}
</style>
