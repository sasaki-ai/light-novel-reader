import { defineStore } from "pinia";
import type { AppSettings, ReaderSettings } from "@/types";

const defaultReaderSettings: ReaderSettings = {
  fontSize: 18,
  fontFamily: "serif",
  lineHeight: 1.8,
  marginHorizontal: 40,
  theme: "light",
  paginationMode: "scroll",
};

export const useSettingsStore = defineStore("settings", {
  state: () => ({
    theme: "light" as "light" | "dark",
    language: "zh-CN",
    syncEnabled: false,
    defaultReaderSettings,
  }),
  persist: true,
  actions: {
    setTheme(theme: "light" | "dark") {
      this.theme = theme;
    },
    updateReaderDefaults(settings: Partial<ReaderSettings>) {
      Object.assign(this.defaultReaderSettings, settings);
    },
  },
});
