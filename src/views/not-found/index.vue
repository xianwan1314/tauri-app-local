<script setup>
import { useRouter } from "vue-router";

const router = useRouter();
</script>

<template>
  <section class="not-found-page">
    <el-result
      icon="warning"
      sub-title="当前访问的页面不存在，或者还没有被注册到路由表中。"
      title="404"
    >
      <template #extra>
        <el-space wrap>
          <el-button type="primary" @click="router.push('/dashboard')">
            返回控制台
          </el-button>
          <el-button plain @click="router.back()">返回上一页</el-button>
        </el-space>
      </template>
    </el-result>
  </section>
</template>

<style scoped>
.not-found-page {
  display: grid;
  place-items: center;
  min-height: calc(100vh - 220px);
  padding: 24px;
  border: 1px solid var(--app-border-color);
  border-radius: var(--app-radius-xl);
  background: var(--app-surface-color);
  box-shadow: var(--app-shadow);
}
</style>
