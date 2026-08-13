<script setup>
import { computed } from "vue";
import { useRoute } from "vue-router";
import { APP_DESCRIPTION, APP_TAGS, APP_TITLE } from "@/constants/app";
import { navigationMenus } from "@/constants/navigation";

const route = useRoute();

const activeMenu = computed(() => route.meta?.activeMenu || route.path);
</script>

<template>
  <el-container class="app-shell">
    <el-aside class="shell-aside" width="280px">
      <aside class="sidebar-panel">
        <section class="brand-card">
          <el-tag effect="dark" round type="primary">Open Source Starter</el-tag>
          <h1>{{ APP_TITLE }}</h1>
          <p>{{ APP_DESCRIPTION }}</p>
        </section>

        <nav aria-label="主导航" class="menu-nav">
          <el-menu :default-active="activeMenu" class="menu-panel" router>
            <el-menu-item
              v-for="item in navigationMenus"
              :key="item.index"
              :index="item.index"
            >
              <el-icon>
                <component :is="item.icon" />
              </el-icon>
              <span>{{ item.title }}</span>
            </el-menu-item>
          </el-menu>
        </nav>
      </aside>
    </el-aside>

    <el-container class="shell-main">
      <el-header class="shell-header" height="auto">
        <header class="header-panel">
          <div>
            <p class="header-panel__eyebrow">基础框架</p>
            <h2>{{ route.meta?.title || APP_TITLE }}</h2>
          </div>

          <el-space wrap>
            <el-tag
              v-for="tag in APP_TAGS"
              :key="tag"
              effect="plain"
              round
              size="large"
            >
              {{ tag }}
            </el-tag>
          </el-space>
        </header>
      </el-header>

      <el-main class="shell-content">
        <main>
          <router-view />
        </main>
      </el-main>
    </el-container>
  </el-container>
</template>

<style scoped>
.app-shell {
  min-height: 100vh;
}

.shell-aside {
  position: sticky;
  top: 0;
  align-self: flex-start;
  min-height: 100vh;
  padding: 20px 0 20px 20px;
  background: transparent;
}

.sidebar-panel {
  display: flex;
  flex-direction: column;
  gap: 20px;
  height: calc(100vh - 40px);
  padding: 24px;
  border: 1px solid var(--app-border-color);
  border-radius: var(--app-radius-xl);
  background: var(--app-surface-color);
  box-shadow: var(--app-shadow);
  backdrop-filter: blur(22px);
}

.brand-card {
  display: grid;
  gap: 12px;
}

.brand-card h1 {
  margin: 0;
  font-size: 28px;
  line-height: 1.2;
}

.brand-card p {
  margin: 0;
  color: var(--app-text-secondary);
  line-height: 1.7;
}

.menu-nav {
  flex: 1;
}

.menu-panel {
  border-right: none;
  background: transparent;
}

.shell-main {
  min-width: 0;
}

.shell-header {
  padding: 20px 20px 0 0;
  background: transparent;
}

.header-panel {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 24px 28px;
  border: 1px solid var(--app-border-color);
  border-radius: var(--app-radius-xl);
  background: var(--app-surface-color-strong);
  box-shadow: var(--app-shadow);
}

.header-panel__eyebrow {
  margin: 0 0 8px;
  color: var(--app-text-tertiary);
  font-size: 13px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.header-panel h2 {
  margin: 0;
  font-size: clamp(24px, 4vw, 32px);
}

.shell-content {
  padding: 20px 20px 20px 0;
}

@media (max-width: 1024px) {
  .app-shell {
    display: block;
  }

  .shell-aside {
    position: static;
    min-height: auto;
    padding: 20px 20px 0;
  }

  .sidebar-panel {
    height: auto;
  }

  .shell-header {
    padding: 20px 20px 0;
  }

  .shell-content {
    padding: 20px;
  }
}

@media (max-width: 768px) {
  .sidebar-panel,
  .header-panel {
    padding: 20px;
    border-radius: var(--app-radius-lg);
  }

  .header-panel {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>
