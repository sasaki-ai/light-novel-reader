<script setup lang="ts">
import { ref, computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import { useLibraryStore } from "@/stores/library.store";
import { deleteLocalBook, updateBookTitle } from "@/services/tauriCommands";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  ArrowLeft,
  Edit,
  Delete,
  Clock,
  Timer,
  Reading,
} from "@element-plus/icons-vue";

const route = useRoute();
const router = useRouter();
const library = useLibraryStore();
const bookId = computed(() => Number(route.params.id));
const book = computed(() => library.getBookById(bookId.value));

const editing = ref(false);
const editTitle = ref("");

function formatDate(isoStr?: string): string {
  if (!isoStr) return "—";
  try {
    const d = new Date(isoStr);
    return d.toLocaleDateString("zh-CN", {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
    });
  } catch {
    return isoStr.slice(0, 10);
  }
}

function startReading() {
  router.push(`/reader/${bookId.value}`);
}

function startEdit() {
  if (!book.value) return;
  editTitle.value = book.value.title;
  editing.value = true;
}

async function confirmEdit() {
  if (!book.value) return;
  const newTitle = editTitle.value.trim();
  if (!newTitle || newTitle === book.value.title) {
    editing.value = false;
    return;
  }
  try {
    await updateBookTitle(bookId.value, newTitle);
    book.value.title = newTitle;
    ElMessage.success("标题已更新");
  } catch (e) {
    console.error("Update title failed:", e);
    ElMessage.error("更新标题失败");
  }
  editing.value = false;
}

async function confirmDelete() {
  if (!book.value) return;
  try {
    await ElMessageBox.confirm(
      `确定要删除《${book.value.title}》吗？阅读进度和书签也将一并删除。`,
      "确认删除",
      { confirmButtonText: "删除", cancelButtonText: "取消", type: "warning" }
    );
    await deleteLocalBook(bookId.value);
    library.removeBook(bookId.value);
    ElMessage.success("已删除");
    router.push("/library");
  } catch {
    // cancelled
  }
}
</script>

<template>
  <div class="detail-page" v-if="book">
    <div class="detail-header">
      <el-button text @click="router.back()">
        <el-icon><ArrowLeft /></el-icon>
        返回
      </el-button>
    </div>

    <div class="detail-content">
      <div class="detail-cover">
        <img v-if="book.coverDataUrl" :src="book.coverDataUrl" alt="封面" />
        <div v-else class="cover-placeholder">{{ book.title[0] }}</div>
      </div>

      <div class="detail-info">
        <div class="title-row">
          <template v-if="editing">
            <el-input
              v-model="editTitle"
              ref="titleInputRef"
              size="large"
              @keyup.enter="confirmEdit"
              @blur="confirmEdit"
            />
          </template>
          <template v-else>
            <h2>{{ book.title }}</h2>
            <el-button text size="small" @click="startEdit" title="编辑标题">
              <el-icon><Edit /></el-icon>
            </el-button>
          </template>
        </div>

        <p class="authors">{{ book.authors.join(", ") }}</p>

        <el-descriptions :column="1" border size="small" style="margin-top: 16px">
          <el-descriptions-item label="格式">
            {{ book.format }}
          </el-descriptions-item>
          <el-descriptions-item label="章节数">
            {{ book.chapterCount }}
          </el-descriptions-item>
          <el-descriptions-item label="添加日期">
            <el-icon><Clock /></el-icon>
            {{ formatDate(book.addedAt) }}
          </el-descriptions-item>
          <el-descriptions-item label="上次阅读">
            <el-icon><Timer /></el-icon>
            {{ book.lastOpenedAt ? formatDate(book.lastOpenedAt) : "尚未阅读" }}
          </el-descriptions-item>
        </el-descriptions>

        <el-progress
          v-if="book.progressPercent > 0"
          :percentage="book.progressPercent"
          :stroke-width="8"
          style="margin-top: 16px"
        />

        <div class="action-buttons">
          <el-button type="primary" size="large" @click="startReading">
            <el-icon><Reading /></el-icon>
            {{ book.progressPercent > 0 ? "继续阅读" : "开始阅读" }}
          </el-button>
          <el-button type="danger" size="large" plain @click="confirmDelete">
            <el-icon><Delete /></el-icon>
            删除
          </el-button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.detail-page {
  padding: 24px;
  height: 100%;
  overflow-y: auto;
}

.detail-header {
  margin-bottom: 16px;
}

.detail-content {
  display: flex;
  gap: 32px;
}

.detail-cover {
  width: 240px;
  aspect-ratio: 3/4;
  border-radius: 12px;
  overflow: hidden;
  background: var(--el-color-primary-light-9);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.detail-cover img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.cover-placeholder {
  font-size: 48px;
  color: var(--el-color-primary);
}

.detail-info {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-width: 500px;
}

.title-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.title-row h2 {
  margin: 0;
}

.authors {
  color: var(--el-text-color-secondary);
  font-size: 15px;
}

.action-buttons {
  display: flex;
  gap: 12px;
  margin-top: 20px;
}
</style>
