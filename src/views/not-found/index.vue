<script setup>
import { useRouter } from "vue-router";

const router = useRouter();
</script>

<template>
  <section class="not-found">
    <div class="not-found__panel">
      <p class="not-found__eyebrow">404</p>
      <h1>页面不存在</h1>
      <p>当前地址没有对应的工作区页面，请返回主修补面板继续操作。</p>

      <el-space wrap>
        <el-button type="primary" size="large" @click="router.push('/')">
          返回工作台
        </el-button>
        <el-button plain size="large" @click="router.back()">
          返回上一页
        </el-button>
      </el-space>
    </div>
  </section>
</template>

<style scoped>
.not-found {
  display: grid;
  place-items: center;
  min-height: calc(100vh - 220px);
}

.not-found__panel {
  width: min(640px, 100%);
  padding: 36px;
  border: 1px solid var(--app-border-color);
  border-radius: 28px;
  background: linear-gradient(180deg, rgba(14, 20, 35, 0.92), rgba(9, 14, 24, 0.86));
  box-shadow: var(--app-shadow);
}

.not-found__eyebrow {
  margin: 0 0 10px;
  color: var(--app-accent-soft);
  letter-spacing: 0.14em;
  text-transform: uppercase;
}

.not-found h1 {
  margin: 0;
  color: var(--app-text-primary);
  font-size: clamp(34px, 6vw, 52px);
}

.not-found p {
  margin: 14px 0 24px;
  color: var(--app-text-secondary);
  line-height: 1.8;
}
</style>
