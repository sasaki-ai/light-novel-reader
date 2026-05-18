<script setup lang="ts">
import { useAuthStore } from "@/stores/auth.store";

const auth = useAuthStore();
</script>

<template>
  <div class="community-page">
    <h2>社区</h2>
    <div v-if="!auth.isLoggedIn" class="offline-notice">
      <el-empty description="请先登录以访问社区功能" />
    </div>
    <div v-else class="placeholder-content">
      <p>社区功能正在建设中...</p>
    </div>
  </div>
</template>

<style scoped>
.community-page { padding: 24px; height: 100%; overflow-y: auto; }
.offline-notice { padding-top: 80px; }
.placeholder-content { padding-top: 40px; text-align: center; color: var(--el-text-color-secondary); }
</style>
