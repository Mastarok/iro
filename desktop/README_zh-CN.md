# Iro Desktop

Iro 归档工具的现代化跨平台桌面界面，基于 Tauri v2 和 React 构建。

## 技术栈

- **核心**: Tauri v2 (Rust)
- **前端**: React 19
- **语言**: TypeScript
- **样式**: Tailwind CSS v4
- **图标**: Lucide React

## 功能特性

- **现代 UI**: 简洁、响应式的侧边栏布局。
- **主题支持**: 完美支持明亮、暗黑及跟随系统主题。
- **拖拽支持**: 支持直接拖拽文件到窗口进行添加。
- **安全**: 使用 ChaCha20Poly1305 加密保护文件。
- **高性能**: 基于 Rust 构建，提供接近原生的运行速度。

## 开发环境设置

1. **安装依赖**:
   ```bash
   npm install
   ```

2. **启动开发模式**:
   这将启动 Vite 开发服务器和 Tauri 窗口。
   ```bash
   npm run tauri dev
   ```

## 构建发布版

创建独立安装程序 (例如 Windows 上的 `setup.exe`):

```bash
npm run tauri build
```

输出文件将位于 `src-tauri/target/release/bundle/` 目录下。

## 配置信息

- **Tauri 配置**: `src-tauri/tauri.conf.json`
- **前端入口**: `src/main.tsx`
- **主组件**: `src/App.tsx`
