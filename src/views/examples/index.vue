<script setup>
import {
  INSTALLED_DEPENDENCIES,
  PROJECT_STRUCTURE,
  STARTER_STEPS,
} from "@/constants/app";

const routeExample = `{
  path: "/users",
  name: "users",
  component: () => import("@/views/users/index.vue"),
  meta: {
    title: "用户管理",
  },
}`;
</script>

<template>
  <section class="page-grid">
    <section>
      <h2 class="section-title">初始化内容</h2>
      <p class="section-description">
        当前模板已经把最常用的基础设施接好，适合作为开源仓库的起点，也方便团队继续往上叠业务能力。
      </p>
    </section>

    <section class="card-grid card-grid--2">
      <el-card class="section-card" shadow="never">
        <template #header>已安装依赖</template>
        <el-space wrap>
          <el-tag
            v-for="item in INSTALLED_DEPENDENCIES"
            :key="item"
            effect="plain"
            round
            size="large"
          >
            {{ item }}
          </el-tag>
        </el-space>
      </el-card>

      <el-card class="section-card" shadow="never">
        <template #header>下一步建议</template>
        <ol class="ordered-list">
          <li v-for="item in STARTER_STEPS" :key="item">{{ item }}</li>
        </ol>
      </el-card>
    </section>

    <section class="card-grid card-grid--2">
      <el-card class="section-card" shadow="never">
        <template #header>推荐目录</template>
        <ul class="plain-list">
          <li v-for="item in PROJECT_STRUCTURE" :key="item">
            <code>{{ item }}</code>
          </li>
        </ul>
      </el-card>

      <el-card class="section-card" shadow="never">
        <template #header>新增页面示例</template>
        <pre class="code-block"><code>{{ routeExample }}</code></pre>
      </el-card>
    </section>

    <el-alert
      :closable="false"
      show-icon
      title="为什么默认使用 Hash 路由"
      type="info"
    >
      <p class="alert-copy">
        这个模板主要面向 Tauri 桌面应用。Hash 模式在本地文件加载和桌面环境下更稳妥，后续如果你明确要部署成纯
        Web 管理台，再切换到 History 模式会更合适。
      </p>
    </el-alert>
  </section>
</template>

<style scoped>
.ordered-list,
.plain-list {
  display: grid;
  gap: 12px;
  margin: 0;
  padding-left: 20px;
  color: var(--app-text-secondary);
  line-height: 1.7;
}

.plain-list code {
  font-size: 14px;
}

.alert-copy {
  margin: 8px 0 0;
  line-height: 1.7;
}
</style>
