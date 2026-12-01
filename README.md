# 🎬 PillDownloader

<p align="center">
  <img src="docs/cover.svg" alt="PillDownloader cover" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/zerumen82/PILLDOWNLOADER"><img alt="repo" src="https://img.shields.io/badge/github-zerumen82%2FPILLDOWNLOADER-7c5cff?logo=github" /></a>
  <img alt="version" src="https://img.shields.io/badge/version-0.3.6-f59e0b" />
  <img alt="tauri" src="https://img.shields.io/badge/Tauri-v2-3dd6f5" />
  <img alt="react" src="https://img.shields.io/badge/React-18-61dafb?logo=react" />
  <img alt="rust" src="https://img.shields.io/badge/Rust-stable-dea584?logo=rust" />
  <img alt="license" src="https://img.shields.io/badge/license-MIT-22c55e" />
</p>

> Aplicación de escritorio para descargar **audio (MP3)** y **video (MP4)** de YouTube y más de 100 plataformas de streaming, con preview, listas de reproducción, reintentos y cancelación.

---

## ✨ Características

- 🎵 **Audio y video** — MP3 (`-x --audio-format mp3`) y MP4 (H.264+AAC, reproducible en el webview).
- 🖼️ **Preview automático** — miniatura y título al pegar/blur de la URL.
- 📋 **Listas de reproducción** — detecta playlists, muestra títulos, duración y miniatura; rango **Desde / Hasta**.
- 🔁 **Reintentos** — reintento automático de elementos fallidos; botón **Reintentar fallidos (N)**.
- ⏹️ **Cancelación** — aborta la descarga en curso y limpia parciales.
- 🧹 **Limpiar** — vacía URL, preview, lista, logs, progreso y reproductor (conserva destino).
- 📊 **Progreso real** — barra global por lista, no por archivo suelto.
- 🪟 **Sin ventanas CMD** — procesos hijos con `CREATE_NO_WINDOW` en Windows.
- 📝 **Registro yt-dlp** — panel colapsable con las últimas 200 líneas.

---

## 🏗️ Arquitectura

```mermaid
flowchart LR
  U[Usuario] --> UI[Frontend React/TS]
  UI -->|invoke| T[Tauri v2 Runtime]
  T --> R[Rust backend lib.rs]
  R -->|spawn| Y[yt-dlp]
  R -->|spawn| F[ffmpeg]
  Y -->|stdout/stderr bytes| R
  R -->|events log/progress| UI
  R -->|filepath| FS[(Archivo final)]
  UI -->|convertFileSrc| P[Reproductor]
  FS --> P
```

### Stack

| Capa | Tecnología |
|---|---|
| Frontend | React 18 + TypeScript + Vite |
| Shell de escritorio | Tauri v2 (Rust) |
| Descargas | yt-dlp (subprocess) + ffmpeg (merge) |
| Empaquetado | NSIS (Windows) |

---

## 📁 Estructura del proyecto

```
PILLDOWNLOADRER/
├── frontend/            # React + Vite + TS
│   ├── src/App.tsx      # UI principal
│   ├── src/styles.css
│   └── public/icon.svg
├── src-tauri/           # Backend Rust
│   ├── src/lib.rs       # comandos Tauri
│   ├── tauri.conf.json
│   └── Cargo.toml
├── spec/                # Especificaciones SDD (01..09)
├── docs/                # Portada / landing
├── memory.md            # Bitácora del proyecto
├── AGENTS.md
└── package.json
```

---

## 🚀 Instalación y desarrollo

### Requisitos

- Node.js 18+
- Rust (stable) + cargo
- Tauri CLI v2 (`@tauri-apps/cli`)
- `yt-dlp` (o `python -m yt_dlp`) y `ffmpeg` en el `PATH`
- Node runtime para el solver EJS de YouTube (`--js-runtimes node`)

### Desarrollo

```bash
# Frontend solo
npm run frontend:dev

# App completa (Tauri)
npm run dev
```

### Build

```bash
npm run frontend:build   # genera src-tauri/dist
npm run build            # bundle NSIS en src-tauri/target/release/bundle/nsis
```

### Checks

```bash
cd frontend && npx tsc --noEmit
cd src-tauri && cargo check
```

---

## 🎮 Uso

1. Pega una URL de video o lista de reproducción.
2. Elige **MP3** o **MP4**.
3. (Opcional) elige carpeta de destino.
4. El preview muestra miniatura y título; si es lista, marca **Descargar toda la lista** y ajusta **Desde / Hasta**.
5. Pulsa **Descargar**. La barra muestra el progreso global.
6. Reproduce el archivo resultante en el reproductor integrado.
7. **Reintentar fallidos (N)** relanza solo los elementos que fallaron.
8. **Limpiar** vacía todo y cancela descargas activas.

---

## 🧪 Verificación (Definition of Ready)

- `tsc --noEmit` ✅
- `vite build` ✅
- `cargo check` ✅
- `tauri build` ✅ (instalador NSIS)

---

## 📜 Licencia

MIT — ver `Cargo.toml`.

---

<p align="center">
  Hecho con ❤️ · <a href="https://github.com/zerumen82/PILLDOWNLOADER">zerumen82/PILLDOWNLOADER</a>
</p>
" filePath="D:\PROJECTS\PILLDOWNLOADRER\README.md"