import { createRouter, createWebHistory } from "vue-router";

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: "/",
      redirect: "/library",
    },
    {
      path: "/library",
      name: "Library",
      component: () => import("@/views/LibraryView.vue"),
    },
    {
      path: "/library/:id",
      name: "BookDetail",
      component: () => import("@/views/BookDetailView.vue"),
    },
    {
      path: "/reader/:id",
      name: "Reader",
      component: () => import("@/views/ReaderView.vue"),
    },
    {
      path: "/community",
      name: "Community",
      component: () => import("@/views/CommunityView.vue"),
    },
    {
      path: "/settings",
      name: "Settings",
      component: () => import("@/views/SettingsView.vue"),
    },
    {
      path: "/auth",
      name: "Auth",
      component: () => import("@/views/AuthView.vue"),
    },
  ],
});

export default router;
