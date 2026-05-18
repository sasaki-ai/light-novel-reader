<script setup lang="ts">
import { ref, onMounted, onUnmounted } from "vue";
import { useRouter } from "vue-router";
import { useLibraryStore } from "@/stores/library.store";
import { openFileDialog, importBook, saveLocalBook } from "@/services/tauriCommands";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { ElMessage } from "element-plus";
import { Plus, UploadFilled, Loading } from "@element-plus/icons-vue";

const library = useLibraryStore();
const router = useRouter();
const importing = ref(false);
const isDragging = ref(false);

let unlisten: (() => void) | null = null;

async function processFile(filePath: string) {
  try {
    const metadata = await importBook(filePath);
    const book = await saveLocalBook(metadata);
    library.addBook(book);
    return true;
  } catch (e) {
    console.error("Import failed:", e);
    return false;
  }
}

async function handleImport() {
  importing.value = true;
  try {
    const filePath = await openFileDialog();
    if (!filePath) return;
    await processFile(filePath);
  } finally {
    importing.value = false;
  }
}

async function handleDropPaths(paths: string[]) {
  const supported = paths.filter(
    (p) => p.endsWith(".epub") || p.endsWith(".txt")
  );
  if (supported.length === 0) {
    ElMessage.warning("请拖入 .epub 或 .txt 文件");
    return;
  }
  importing.value = true;
  let imported = 0;
  for (const path of supported) {
    if (await processFile(path)) imported++;
  }
  importing.value = false;
  if (imported > 0) {
    ElMessage.success(`成功导入 ${imported} 本书`);
  }
}

function openBook(bookId: number) {
  router.push(`/library/${bookId}`);
}

onMounted(() => {
  const webview = getCurrentWebviewWindow();
  webview.onDragDropEvent((event) => {
    const { type } = event.payload;
    if (type === "enter") {
      const paths = (event.payload as { paths: string[] }).paths || [];
      const hasSupported = paths.some(
        (p: string) => p.endsWith(".epub") || p.endsWith(".txt")
      );
      isDragging.value = hasSupported;
    } else if (type === "over") {
      // over event doesn't carry paths, maintain current dragging state
    } else if (type === "drop") {
      isDragging.value = false;
      const paths = (event.payload as { paths: string[] }).paths || [];
      handleDropPaths(paths);
    } else if (type === "leave") {
      isDragging.value = false;
    }
  }).then((fn) => {
    unlisten = fn;
  });
});

onUnmounted(() => {
  if (unlisten) unlisten();
});
</script>

<template>
  <div class="library-page">
    <div class="toolbar">
      <h2>我的书架</h2>
      <el-button type="primary" :loading="importing" @click="handleImport">
        <el-icon><Plus /></el-icon>
        导入书籍
      </el-button>
    </div>

    <div v-if="library.books.length === 0" class="empty-state">
      <el-empty description="书架空空如也，拖拽 EPUB 或 TXT 文件到此处，或点击上方按钮导入" />
    </div>

    <div v-else class="book-grid">
      <div
        v-for="book in library.sortedBooks"
        :key="book.id"
        class="book-card"
        @click="openBook(book.id)"
      >
        <div class="book-cover">
          <img v-if="book.coverDataUrl" :src="book.coverDataUrl" alt="封面" />
          <div v-else class="cover-placeholder">
            <span>{{ book.title[0] }}</span>
          </div>
        </div>
        <div class="book-info">
          <p class="book-title">{{ book.title }}</p>
          <p class="book-author">{{ book.authors.join(", ") }}</p>
          <el-progress
            v-if="book.progressPercent > 0"
            :percentage="book.progressPercent"
            :stroke-width="4"
            :show-text="false"
          />
        </div>
      </div>
    </div>

    <!-- Drag overlay -->
    <Transition name="fade">
      <div v-if="isDragging" class="drag-overlay">
        <div class="drag-box">
          <el-icon :size="48"><UploadFilled /></el-icon>
          <p>释放文件以导入</p>
          <p class="drag-hint">支持 .epub / .txt 格式</p>
        </div>
      </div>
    </Transition>

    <!-- Import loading -->
    <Transition name="fade">
      <div v-if="importing && library.books.length === 0" class="drag-overlay">
        <div class="drag-box">
          <el-icon :size="48" class="is-loading"><Loading /></el-icon>
          <p>正在导入...</p>
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.library-page {
  padding: 24px;
  height: 100%;
  overflow-y: auto;
  position: relative;
}

.toolbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
}

.book-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 20px;
}

.book-card {
  cursor: pointer;
  border-radius: 8px;
  overflow: hidden;
  transition: transform 0.2s, box-shadow 0.2s;
}

.book-card:hover {
  transform: translateY(-4px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

.book-cover {
  aspect-ratio: 3/4;
  background: var(--el-color-primary-light-9);
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 8px 8px 0 0;
  overflow: hidden;
}

.book-cover img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.cover-placeholder {
  font-size: 32px;
  color: var(--el-color-primary);
  font-weight: bold;
}

.book-info {
  padding: 8px 4px;
}

.book-title {
  font-size: 14px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.book-author {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  margin: 4px 0;
}

.empty-state {
  display: flex;
  justify-content: center;
  padding-top: 120px;
}

/* Drag overlay */
.drag-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.drag-box {
  background: #fff;
  border-radius: 16px;
  padding: 48px 64px;
  text-align: center;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.2);
}

.drag-box p {
  margin-top: 12px;
  font-size: 18px;
  font-weight: 500;
}

.drag-hint {
  font-size: 13px !important;
  color: var(--el-text-color-secondary);
  font-weight: 400 !important;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
