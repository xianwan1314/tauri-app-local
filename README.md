# Boot 修补工作台

一个基于 `Tauri 2 + Vue 3 + Element Plus` 的本地桌面工具，用于对 `boot.img` 或 `init_boot.img` 执行离线修补。

工具当前主要面向 Windows 使用场景，所有修补行为都在本地完成，不上传镜像文件。

## 主要功能

- 支持选择本地 `boot.img` 或 `init_boot.img`
- 支持选择修补后的输出文件位置
- 支持多套 Root 方案切换
- 支持查看实时执行日志与最终输出路径
- 修补完成后提示安装对应方案 APK

## 当前支持的方案

### `KernelSU` 系列

- `KernelSU`
- `KernelSU Next`
- `SukiSU`
- `ReSukiSU`

可配置项：

- `KMI`
- `cmdline`
- `allow shell`
- `enable adbd`

### `APatch / FolkPatch`

- `APatch`
- `FolkPatch`

可配置项：

- `SuperKey`
- `kptools` 透传参数

### `Magisk` 系列

- `Magisk`
- `Magisk Alpha`

可配置项：

- `keep verity`
- `keep force encrypt`
- `patch vbmeta`
- `recovery mode`
- `legacy SAR`

说明：

- `Magisk` 与 `Magisk Alpha` 共用同一个桌面修补器，差异在于配套 APK 不同。
- `Magisk` 方案中未在页面展示的高级参数会使用修补器默认行为处理。

## 使用流程

1. 选择修补方案
2. 选择 `boot.img` 或 `init_boot.img`
3. 选择输出文件
4. 按当前方案填写可见参数
5. 开始本地修补
6. 修补完成后刷入镜像，并安装对应方案 APK

## 环境要求

### Windows 本地开发

- `Node.js LTS`
- `Yarn`
- `Rust`，建议默认使用 `stable-msvc`
- `Microsoft C++ Build Tools`
- `Microsoft Edge WebView2`

### 安装依赖

```bash
yarn install
```

## 本地开发

### Web 开发模式

```bash
yarn tauri dev
```

## 本地打包

```bash
yarn build:clean
```

## 代码质量命令

```bash
yarn lint
yarn lint:fix
yarn format
yarn format:check
```

## GitHub 发布流水线

项目已配置 GitHub Actions 发布流程：

- 推送 `tag` 时触发
- 在 `Windows` 环境执行 Tauri 构建
- 自动创建 GitHub Release
- 自动上传构建产物到 Release Assets

当前配置为推送任意 `tag` 即触发，推荐使用语义化版本命名，例如：

```bash
git tag v0.1.0
git push origin v0.1.0
```

## 注意事项

- 修补前请先备份原始镜像文件
- 不同方案对镜像结构和设备启动链要求不同，请自行确认兼容性
- 本工具只负责调用本地修补器，不保证第三方修补器本身的适配结果
- `legacy SAR` 属于高风险开关，仅建议在明确知道目标设备需要时再开启
