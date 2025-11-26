# Iro Desktop

A modern, cross-platform desktop interface for Iro Archiver, built with Tauri v2 and React.

## Tech Stack

- **Core**: Tauri v2 (Rust)
- **Frontend**: React 19
- **Language**: TypeScript
- **Styling**: Tailwind CSS v4
- **Icons**: Lucide React

## Features

- **Modern UI**: Clean, responsive interface with a sidebar layout.
- **Theme Support**: Fully supports Light, Dark, and System-preferred themes.
- **Drag & Drop**: Easily add files by dragging them into the window.
- **Secure**: Password protection using ChaCha20Poly1305 encryption.
- **Native Performance**: Powered by Rust for near-native speed.

## Development Setup

1. **Install Dependencies**:
   ```bash
   npm install
   ```

2. **Run in Development Mode**:
   This will start the Vite dev server and the Tauri window.
   ```bash
   npm run tauri dev
   ```

## Building for Production

To create a standalone installer (e.g., `setup.exe` on Windows):

```bash
npm run tauri build
```

The output will be located in `src-tauri/target/release/bundle/`.

## Configuration

- **Tauri Config**: `src-tauri/tauri.conf.json`
- **Frontend Entry**: `src/main.tsx`
- **Main Component**: `src/App.tsx`
