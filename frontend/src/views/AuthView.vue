<script setup lang="ts">
import { ref } from "vue";
import { useRouter } from "vue-router";
import { useAuthStore } from "@/stores/auth.store";
import httpClient from "@/services/httpClient";

const router = useRouter();
const auth = useAuthStore();

const isLogin = ref(true);
const username = ref("");
const email = ref("");
const password = ref("");
const loading = ref(false);
const errorMsg = ref("");

async function handleSubmit() {
  loading.value = true;
  errorMsg.value = "";
  try {
    const endpoint = isLogin.value ? "/auth/login" : "/auth/register";
    const body = isLogin.value
      ? { username: username.value, password: password.value }
      : { username: username.value, email: email.value, password: password.value };
    const { data } = await httpClient.post(endpoint, body);
    auth.setTokens(data.data.accessToken, data.data.refreshToken);
    if (data.data.user) {
      auth.setUser(data.data.user);
    }
    router.push("/library");
  } catch (e: unknown) {
    const err = e as { response?: { data?: { message?: string } } };
    errorMsg.value = err.response?.data?.message || "操作失败，请重试";
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="auth-page">
    <el-card style="width: 400px">
      <template #header>
        <h3>{{ isLogin ? "登录" : "注册" }}</h3>
      </template>
      <el-form label-position="top" @submit.prevent="handleSubmit">
        <el-form-item label="用户名">
          <el-input v-model="username" placeholder="请输入用户名" />
        </el-form-item>
        <el-form-item v-if="!isLogin" label="邮箱">
          <el-input v-model="email" type="email" placeholder="请输入邮箱" />
        </el-form-item>
        <el-form-item label="密码">
          <el-input v-model="password" type="password" placeholder="请输入密码" show-password />
        </el-form-item>
        <el-alert v-if="errorMsg" :title="errorMsg" type="error" show-icon :closable="false" style="margin-bottom: 12px" />
        <el-button type="primary" native-type="submit" :loading="loading" style="width: 100%">
          {{ isLogin ? "登录" : "注册" }}
        </el-button>
      </el-form>
      <p class="toggle-text">
        {{ isLogin ? "没有账号？" : "已有账号？" }}
        <el-button link type="primary" @click="isLogin = !isLogin; errorMsg = ''">
          {{ isLogin ? "去注册" : "去登录" }}
        </el-button>
      </p>
    </el-card>
  </div>
</template>

<style scoped>
.auth-page {
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--el-bg-color-page);
}
.toggle-text { margin-top: 16px; text-align: center; font-size: 14px; }
</style>
