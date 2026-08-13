export const APP_TITLE = "Tauri Vue Starter";

export const APP_DESCRIPTION = "面向开源项目的 Tauri + Vue 3 基础框架";

export const APP_TAGS = ["Vue 3", "Vite 6", "Tauri 2", "Element Plus", "Pinia"];

export const APP_FEATURES = [
  {
    title: "基础能力开箱即用",
    description: "已完成路由、状态管理、UI 组件库和路径别名的初始化。",
    icon: "CircleCheckFilled",
  },
  {
    title: "目录职责清晰",
    description: "按 router、stores、layouts、views、styles 分层，便于持续扩展。",
    icon: "Files",
  },
  {
    title: "适合桌面与管理台场景",
    description: "默认使用更稳妥的 Hash 路由模式，兼容 Tauri 桌面应用。",
    icon: "Monitor",
  },
  {
    title: "保留二次封装空间",
    description: "后续可自然接入权限、请求层、国际化和多主题能力。",
    icon: "SetUp",
  },
];

export const EXTENSION_POINTS = [
  {
    title: "请求层",
    description: "建议在 src/services 下统一封装 HTTP Client 和 API 模块。",
    icon: "Connection",
  },
  {
    title: "权限体系",
    description: "可在 router 中追加 beforeEach 守卫，并用 meta 管理菜单与角色。",
    icon: "Lock",
  },
  {
    title: "主题系统",
    description: "当前样式已抽成设计变量，后续可扩展为亮暗主题或品牌主题。",
    icon: "Brush",
  },
];

export const PROJECT_STRUCTURE = [
  "src/main.js",
  "src/router/index.js",
  "src/router/routes.js",
  "src/stores/index.js",
  "src/plugins/element-plus.js",
  "src/layouts/app-layout.vue",
  "src/views/dashboard/index.vue",
  "src/views/examples/index.vue",
  "src/views/not-found/index.vue",
  "src/styles/index.css",
];

export const INSTALLED_DEPENDENCIES = [
  "vue-router",
  "pinia",
  "element-plus",
  "@element-plus/icons-vue",
];

export const STARTER_STEPS = [
  "在 src/router/routes.js 中继续追加业务页面路由。",
  "在 src/stores 下按模块拆分状态，例如 user、app、settings。",
  "在 src/constants 中统一沉淀菜单、枚举和页面配置项。",
  "在 src/styles 中维护全局 Token，避免业务组件散落魔法值。",
];
