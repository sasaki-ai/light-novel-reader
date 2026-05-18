<script setup lang="ts">
import { useSettingsStore } from "@/stores/settings.store";
import { useReaderStore } from "@/stores/reader.store";
import { useAuthStore } from "@/stores/auth.store";

const settings = useSettingsStore();
const reader = useReaderStore();
const auth = useAuthStore();
</script>

<template>
  <div class="settings-page">
    <h2>设置</h2>

    <el-divider content-position="left">外观</el-divider>
    <div class="setting-row">
      <span>主题</span>
      <el-radio-group v-model="settings.theme" @change="settings.setTheme">
        <el-radio-button value="light">浅色</el-radio-button>
        <el-radio-button value="dark">深色</el-radio-button>
      </el-radio-group>
    </div>

    <el-divider content-position="left">默认阅读设置</el-divider>
    <div class="setting-row">
      <span>字体大小</span>
      <el-slider
        v-model="settings.defaultReaderSettings.fontSize"
        :min="12"
        :max="32"
        :step="1"
        style="width: 200px"
        show-input
      />
    </div>
    <div class="setting-row">
      <span>行高</span>
      <el-slider
        v-model="settings.defaultReaderSettings.lineHeight"
        :min="1.2"
        :max="3.0"
        :step="0.1"
        style="width: 200px"
        show-input
      />
    </div>
    <div class="setting-row">
      <span>阅读主题</span>
      <el-radio-group v-model="settings.defaultReaderSettings.theme">
        <el-radio-button value="light">浅色</el-radio-button>
        <el-radio-button value="sepia">护眼</el-radio-button>
        <el-radio-button value="dark">深色</el-radio-button>
      </el-radio-group>
    </div>

    <el-divider content-position="left">同步</el-divider>
    <div class="setting-row">
      <span>启用云同步</span>
      <el-switch v-model="settings.syncEnabled" :disabled="!auth.isLoggedIn" />
    </div>
    <p v-if="!auth.isLoggedIn" style="color: var(--el-text-color-secondary); font-size: 13px;">
      请先登录以使用云同步功能
    </p>
  </div>
</template>

<style scoped>
.settings-page { padding: 24px; height: 100%; overflow-y: auto; max-width: 600px; }
.setting-row {
  display: flex; justify-content: space-between; align-items: center;
  padding: 8px 0;
}
</style>
