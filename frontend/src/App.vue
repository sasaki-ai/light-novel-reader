<script setup lang="ts">
import { useSettingsStore } from "@/stores/settings.store";
import { Reading, ChatLineRound, Setting } from "@element-plus/icons-vue";

const settings = useSettingsStore();

const navItems = [
  { to: "/library", icon: Reading, label: "书架" },
  { to: "/community", icon: ChatLineRound, label: "社区" },
  { to: "/settings", icon: Setting, label: "设置" },
];
</script>

<template>
  <el-container :class="settings.theme" class="app-container">
    <el-aside width="56px" class="app-sidebar">
      <div class="logo">LN</div>
      <nav class="nav-items">
        <router-link
          v-for="item in navItems"
          :key="item.to"
          :to="item.to"
          :title="item.label"
        >
          <el-icon :size="22">
            <component :is="item.icon" />
          </el-icon>
        </router-link>
      </nav>
      <div class="sidebar-spacer" />
    </el-aside>
    <el-main class="app-main">
      <router-view />
    </el-main>
  </el-container>
</template>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

html,
body,
#app {
  height: 100%;
  overflow: hidden;
}

.app-container {
  height: 100%;
  display: flex;
}

.el-container.app-container {
  height: 100%;
}

.app-sidebar {
  height: 100%;
  background: var(--el-color-primary-light-9);
  display: flex;
  flex-direction: column;
  align-items: center;
  padding-top: 16px;
  border-right: 1px solid var(--el-border-color-light);
  overflow: hidden;
  flex-shrink: 0;
}

.app-sidebar .logo {
  font-size: 20px;
  font-weight: 800;
  color: var(--el-color-primary);
  margin-bottom: 28px;
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 8px;
  background: var(--el-color-primary-light-7);
  flex-shrink: 0;
}

.nav-items {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  flex: 1;
}

.nav-items a {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: 10px;
  color: var(--el-text-color-secondary);
  transition: all 0.2s;
}

.nav-items a:hover {
  color: var(--el-color-primary);
  background: var(--el-color-primary-light-8);
}

.nav-items a.router-link-active {
  color: #fff;
  background: var(--el-color-primary);
}

.sidebar-spacer {
  flex-shrink: 0;
  height: 16px;
}

.app-main {
  padding: 0;
  overflow: hidden;
  height: 100%;
}
</style>
