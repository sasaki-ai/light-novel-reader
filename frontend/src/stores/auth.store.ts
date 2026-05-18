import { defineStore } from "pinia";
import type { UserProfile } from "@/types";

type AuthState = "ANONYMOUS" | "REFRESHING" | "AUTHENTICATED" | "EXPIRED";

export const useAuthStore = defineStore("auth", {
  state: () => ({
    accessToken: "" as string,
    refreshToken: "" as string,
    user: null as UserProfile | null,
    authState: "ANONYMOUS" as AuthState,
  }),
  persist: true,
  getters: {
    isLoggedIn(state): boolean {
      return state.authState === "AUTHENTICATED" && !!state.accessToken;
    },
  },
  actions: {
    setTokens(accessToken: string, refreshToken: string) {
      this.accessToken = accessToken;
      this.refreshToken = refreshToken;
      this.authState = "AUTHENTICATED";
    },
    setUser(user: UserProfile) {
      this.user = user;
    },
    logout() {
      this.accessToken = "";
      this.refreshToken = "";
      this.user = null;
      this.authState = "ANONYMOUS";
    },
    expired() {
      this.authState = "EXPIRED";
    },
  },
});
