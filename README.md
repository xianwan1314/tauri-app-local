# Tauri Vue Starter

一个面向开源项目的 `Tauri 2 + Vue 3 + Vite 6` 基础框架，默认完成以下初始化：

- `Vue Router`
- `Pinia`
- `Element Plus`
- `@` 路径别名
- 全局样式与设计变量
- 基础布局、示例页面、404 页面

## 快速开始

```bash
yarn
yarn dev
```

如果需要启动桌面应用：

```bash
yarn tauri dev
```

## 默认目录

```text
src
├─ constants
├─ layouts
├─ plugins
├─ router
├─ stores
├─ styles
└─ views
```

## 路由说明

- 当前默认使用 `Hash` 路由模式。
- 原因是该模板优先兼容 `Tauri` 桌面环境，本地加载时更稳妥。
- 如果你明确要部署为纯 Web 项目，可以将 `src/router/index.js` 切换为 `createWebHistory`。

## 推荐扩展顺序

1. 在 `src/router/routes.js` 中继续补业务页面。
2. 在 `src/stores` 中按模块拆分状态。
3. 在 `src/services` 中统一封装请求层。
4. 在 `src/router/index.js` 中补充权限守卫。
5. 在 `src/styles` 中继续沉淀主题 Token。

## 推荐 IDE

- [VS Code](https://code.visualstudio.com/)
- [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar)
- [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
