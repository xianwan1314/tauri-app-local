<script setup>
import { useRouter } from "vue-router";
import {
  APP_DESCRIPTION,
  APP_FEATURES,
  APP_TITLE,
  EXTENSION_POINTS,
} from "@/constants/app";

const router = useRouter();
</script>

<template>
  <section class="page-grid">
    <el-card class="hero-card" shadow="never">
      <section class="hero-panel">
        <div class="hero-copy">
          <el-space wrap>
            <el-tag effect="dark" round size="large" type="primary">
              Ready for Tauri
            </el-tag>
            <el-tag round size="large">适合开源模板</el-tag>
          </el-space>

          <h1>{{ APP_TITLE }}</h1>
          <p>{{ APP_DESCRIPTION }}</p>

          <el-space wrap>
            <el-button type="primary" @click="router.push('/examples')">
              查看初始化清单
            </el-button>
            <el-button plain @click="router.push('/missing-page')">
              体验 404 页面
            </el-button>
          </el-space>
        </div>

        <el-card class="hero-panel__summary" shadow="never">
          <template #header>默认能力</template>

          <ul class="summary-list">
            <li v-for="item in APP_FEATURES" :key="item.title">
              <el-icon class="summary-list__icon">
                <component :is="item.icon" />
              </el-icon>
              <div>
                <strong>{{ item.title }}</strong>
                <p>{{ item.description }}</p>
              </div>
            </li>
          </ul>
        </el-card>
      </section>
    </el-card>

    <section>
      <h2 class="section-title">为什么这套骨架适合继续扩展</h2>
      <p class="section-description">
        入口层只负责装配，路由、状态、布局和样式被拆到独立目录。后续你无论加业务页面、权限、API
        模块还是多窗口能力，都不会把 `main.js` 挤成一个难维护的大文件。
      </p>
    </section>

    <section class="card-grid card-grid--2">
      <el-card
        v-for="item in EXTENSION_POINTS"
        :key="item.title"
        class="section-card"
        shadow="never"
      >
        <div class="extension-card">
          <el-icon class="extension-card__icon">
            <component :is="item.icon" />
          </el-icon>
          <div>
            <h3>{{ item.title }}</h3>
            <p>{{ item.description }}</p>
          </div>
        </div>
      </el-card>
    </section>
  </section>
</template>

<style scoped>
.hero-panel {
  display: grid;
  gap: 24px;
}

.hero-copy {
  display: grid;
  gap: 20px;
}

.hero-copy h1 {
  margin: 0;
  font-size: clamp(32px, 5vw, 52px);
  line-height: 1.08;
}

.hero-copy p {
  max-width: 720px;
  margin: 0;
  color: var(--app-text-secondary);
  font-size: 16px;
  line-height: 1.8;
}

.hero-panel__summary {
  border-radius: 24px;
  background: linear-gradient(180deg, rgba(248, 250, 252, 0.95), rgba(241, 245, 249, 0.96));
}

.summary-list {
  display: grid;
  gap: 18px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.summary-list li {
  display: flex;
  gap: 14px;
  align-items: flex-start;
}

.summary-list strong {
  display: block;
  margin-bottom: 6px;
}

.summary-list p,
.extension-card p {
  margin: 0;
  color: var(--app-text-secondary);
  line-height: 1.7;
}

.summary-list__icon,
.extension-card__icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 42px;
  height: 42px;
  border-radius: 14px;
  background: rgba(64, 158, 255, 0.12);
  color: #2563eb;
  font-size: 20px;
  flex-shrink: 0;
}

.extension-card {
  display: flex;
  gap: 16px;
  align-items: flex-start;
}

.extension-card h3 {
  margin: 0 0 8px;
  font-size: 20px;
}

@media (min-width: 1200px) {
  .hero-panel {
    grid-template-columns: minmax(0, 1.35fr) minmax(340px, 0.9fr);
    align-items: center;
  }
}
</style>
