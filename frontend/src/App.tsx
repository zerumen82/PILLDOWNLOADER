import { useCallback, useEffect, useRef, useState } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type Kind = "audio" | "video";

type Quality = "best" | "2160" | "1080" | "720" | "480" | "360";

const QUALITY_OPTIONS: { value: Quality; label: string }[] = [
  { value: "best", label: "Mejor (predefinido)" },
  { value: "2160", label: "2160p (4K)" },
  { value: "1080", label: "1080p" },
  { value: "720", label: "720p" },
  { value: "480", label: "480p" },
  { value: "360", label: "360p" },
];

interface PlaylistEntry {
  index: number;
  title: string;
  id: string;
  duration: number | null;
  thumbnail: string;
}

interface PreviewInfo {
  title: string;
  thumbnail: string;
  playlist: boolean;
  playlist_count: number | null;
}

function formatDuration(total: number | null): string {
  if (total === null || !Number.isFinite(total) || total <= 0) return "";
  const s = Math.round(total);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const two = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${two(m)}:${two(sec)}` : `${m}:${two(sec)}`;
}

function parseIndex(value: string): number | null {
  const n = Number.parseInt(value, 10);
  return Number.isFinite(n) && n > 0 ? n : null;
}

interface State {
  url: string;
  kind: Kind;
  quality: Quality;
  status: "idle" | "downloading" | "done" | "error";
  message: string;
  filePath: string | null;
  progress: number | null;
  destFolder: string | null;
  previewTitle: string | null;
  previewThumbnail: string | null;
  previewPlaylist: boolean;
  previewPlaylistCount: number | null;
  downloadPlaylist: boolean;
  playlistEntries: PlaylistEntry[];
  entriesLoading: boolean;
  entriesError: string | null;
  failedIds: string[];
  logs: string[];
  rangeStart: string;
  rangeEnd: string;
  retries: string;
  previewLoading: boolean;
  previewError: string | null;
}

const initialState: State = {
  url: "",
  kind: "audio",
  quality: "best",
  status: "idle",
  message: "",
  filePath: null,
  progress: null,
  destFolder: null,
  previewTitle: null,
  previewThumbnail: null,
  previewPlaylist: false,
  previewPlaylistCount: null,
  downloadPlaylist: false,
  playlistEntries: [],
  entriesLoading: false,
  entriesError: null,
  failedIds: [],
  logs: [],
  rangeStart: "",
  rangeEnd: "",
  retries: "2",
  previewLoading: false,
  previewError: null,
};

export default function App() {
  const [state, setState] = useState<State>(initialState);
  const previewSeq = useRef(0);
  const previewedUrl = useRef("");

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    listen<string>("log", (event) => {
      setState((prev) => ({
        ...prev,
        message: event.payload,
        logs: [...prev.logs, event.payload].slice(-200),
      }));
    }).then((fn) => {
      unlisten = fn;
    });

    let unlistenProgress: (() => void) | undefined;
    listen<number>("progress", (event) => {
      setState((prev) => ({ ...prev, progress: event.payload }));
    }).then((fn) => {
      unlistenProgress = fn;
    });

    return () => {
      unlisten?.();
      unlistenProgress?.();
    };
  }, []);

  const preview = useCallback(async (value?: string): Promise<PreviewInfo | null> => {
    const url = (value ?? state.url).trim();
    const seq = ++previewSeq.current;
    if (!url) {
      previewedUrl.current = "";
      setState((prev) => ({
        ...prev,
        previewTitle: null,
        previewThumbnail: null,
        previewPlaylist: false,
        previewPlaylistCount: null,
        downloadPlaylist: false,
        playlistEntries: [],
        entriesLoading: false,
        entriesError: null,
        failedIds: [],
        rangeStart: "",
        rangeEnd: "",
        previewError: null,
        previewLoading: false,
      }));
      return null;
    }
    setState((prev) => ({
      ...prev,
      previewLoading: true,
      previewError: null,
      playlistEntries: [],
      entriesError: null,
      entriesLoading: false,
      failedIds: [],
      rangeStart: "",
      rangeEnd: "",
    }));
    try {
      const info = await invoke<PreviewInfo>("preview", { url });
      if (seq !== previewSeq.current) return null;
      previewedUrl.current = url;
      setState((prev) => ({
        ...prev,
        previewTitle: info.title,
        previewThumbnail: info.thumbnail,
        previewPlaylist: info.playlist,
        previewPlaylistCount: info.playlist_count,
        downloadPlaylist: info.playlist,
        entriesLoading: info.playlist,
        previewLoading: false,
      }));
      if (!info.playlist) return info;
      try {
        const entries = await invoke<PlaylistEntry[]>("playlist_entries", { url });
        if (seq !== previewSeq.current) return null;
        setState((prev) => ({ ...prev, playlistEntries: entries, entriesLoading: false }));
      } catch (error) {
        if (seq !== previewSeq.current) return null;
        setState((prev) => ({ ...prev, playlistEntries: [], entriesLoading: false, entriesError: String(error) }));
      }
      return info;
    } catch (error) {
      if (seq !== previewSeq.current) return null;
      setState((prev) => ({
        ...prev,
        previewTitle: null,
        previewThumbnail: null,
        previewPlaylist: false,
        previewPlaylistCount: null,
        downloadPlaylist: false,
        playlistEntries: [],
        entriesLoading: false,
        entriesError: null,
        failedIds: [],
        previewLoading: false,
        previewError: String(error),
      }));
    }
    return null;
  }, [state.url]);

  const download = useCallback(async (onlyItems?: number[]) => {
    const url = state.url.trim();
    if (!url) {
      setState((prev) => ({ ...prev, message: "Pega una URL de video primero." }));
      return;
    }

    const items = onlyItems && onlyItems.length > 0 ? onlyItems : null;

    // If this URL was never previewed (paste + immediate click beats the
    // blur preview), wait for the preview so playlist detection below uses
    // fresh data instead of stale state.
    let pvPlaylist = state.previewPlaylist;
    let pvCount = state.previewPlaylistCount;
    const freshPreview = previewedUrl.current !== url;
    if (freshPreview && !items) {
      const info = await preview(url);
      if (info) {
        pvPlaylist = info.playlist;
        pvCount = info.playlist_count;
      }
    }
    const wholeList =
      items !== null || (pvPlaylist && (freshPreview || state.downloadPlaylist));
    const start = wholeList && !items ? parseIndex(state.rangeStart) : null;
    let end = wholeList && !items ? parseIndex(state.rangeEnd) : null;
    if (start !== null && end !== null && end < start) {
      setState((prev) => ({
        ...prev,
        status: "error",
        message: "Rango inválido: 'Hasta' debe ser mayor o igual que 'Desde'.",
        progress: null,
      }));
      return;
    }

    // A range outside the list makes yt-dlp exit cleanly without downloading
    // anything, so reject it here with the real item count instead.
    const listCount = state.playlistEntries.length || pvCount || 0;
    if (wholeList && !items && listCount > 0) {
      const from = start ?? 1;
      if (from > listCount) {
        setState((prev) => ({
          ...prev,
          status: "error",
          message: `La lista tiene ${listCount} elemento(s): 'Desde' (${from}) queda fuera.`,
          progress: null,
        }));
        return;
      }
      if (end !== null && end > listCount) end = listCount;
    }

    const retries = Math.max(0, Math.min(10, Number.parseInt(state.retries, 10) || 0));

    setState((prev) => ({
      ...prev,
      status: "downloading",
      message: items
        ? `Reintentando ${items.length} elemento(s)...`
        : wholeList
          ? "Descargando la lista..."
          : "Descargando...",
      progress: 0,
      failedIds: [],
    }));

    try {
      const result = await invoke<{ files: string[]; failed: number; failed_ids: string[] }>("download", {
        url,
        kind: state.kind,
        quality: state.kind === "video" ? state.quality : null,
        dest: state.destFolder,
        playlist: wholeList,
        start,
        end,
        retries,
        items,
      });
      const files = result.files ?? [];
      const failed = result.failed ?? 0;
      const failedIds = result.failed_ids ?? [];
      const message = items
        ? `${files.length} de ${items.length} recuperado(s)${failed > 0 ? `, ${failed} sigue(n) fallando` : ""}`
        : wholeList
          ? `${files.length} archivo(s) descargados${failed > 0 ? `, ${failed} sin completar tras reintentar` : ""}${state.destFolder ? ` en ${state.destFolder}` : ""}`
          : `Descargado: ${files[0] ?? ""}`;
      setState((prev) => ({
        ...prev,
        status: "done",
        message,
        filePath: files[0] ?? null,
        failedIds,
        progress: 100,
      }));
    } catch (error) {
      const text = String(error);
      if (text.includes("cancelada")) {
        setState((prev) => ({ ...prev, status: "idle", message: "Descarga cancelada", progress: null }));
        return;
      }
      setState((prev) => ({ ...prev, status: "error", message: text, progress: null }));
    }
  }, [state.url, state.kind, state.quality, state.destFolder, state.previewPlaylist, state.downloadPlaylist, state.playlistEntries, state.previewPlaylistCount, state.rangeStart, state.rangeEnd, state.retries, preview]);

  const cancel = useCallback(async () => {
    try {
      await invoke("cancel_download");
      setState((prev) => ({ ...prev, message: "Cancelando descarga..." }));
    } catch (error) {
      setState((prev) => ({ ...prev, message: String(error) }));
    }
  }, []);

  const chooseFolder = useCallback(async () => {
    try {
      const folder = await invoke<string | null>("pick_folder");
      if (folder) {
        setState((prev) => ({ ...prev, destFolder: folder, message: `Destino: ${folder}` }));
      }
    } catch (error) {
      setState((prev) => ({ ...prev, message: String(error) }));
    }
  }, []);

  const clear = useCallback(async () => {
    if (state.status === "downloading") {
      try {
        await invoke("cancel_download");
      } catch {
        // ignore
      }
    }
    previewSeq.current += 1;
    previewedUrl.current = "";
    setState((prev) => ({ ...initialState, destFolder: prev.destFolder, quality: prev.quality }));
  }, [state.status]);

  const src = state.filePath ? convertFileSrc(state.filePath) : null;
  const failedIndices = state.playlistEntries
    .filter((entry) => entry.id !== "" && state.failedIds.includes(entry.id))
    .map((entry) => entry.index);

  return (
    <div className="app">
      <header>
        <img className="brand-icon" src="/icon.svg" alt="PillDownloader" />
        <h1>PillDownloader</h1>
        <p>Audio y video de streaming</p>
      </header>

      <section className="panel">
        <input
          value={state.url}
          onChange={(event) => setState((prev) => ({ ...prev, url: event.target.value }))}
          placeholder="https://www.youtube.com/watch?v=..."
          spellCheck={false}
          onBlur={(event) => preview(event.target.value)}
        />
        <div className="choices">
          <button
            className={state.kind === "audio" ? "active" : ""}
            onClick={() => setState((prev) => ({ ...prev, kind: "audio" }))}
          >
            MP3
          </button>
          <button
            className={state.kind === "video" ? "active" : ""}
            onClick={() => setState((prev) => ({ ...prev, kind: "video" }))}
          >
            MP4
          </button>
        </div>
        {state.kind === "video" ? (
          <div className="range-row">
            <label>
              Calidad
              <select
                value={state.quality}
                disabled={state.status === "downloading"}
                onChange={(event) =>
                  setState((prev) => ({ ...prev, quality: event.target.value as Quality }))
                }
              >
                {QUALITY_OPTIONS.map((option) => (
                  <option key={option.value} value={option.value}>
                    {option.label}
                  </option>
                ))}
              </select>
            </label>
          </div>
        ) : null}
        <div className="choices">
          <button onClick={chooseFolder} disabled={state.status === "downloading"}>
            Elegir carpeta de destino
          </button>
        </div>
        {state.destFolder ? <p className="status">Destino: {state.destFolder}</p> : null}
        <div className="preview">
          {state.previewLoading ? <p className="status">Cargando preview...</p> : null}
          {state.previewError ? <p className="status">{state.previewError}</p> : null}
          {state.previewThumbnail ? <img className="preview-thumb" src={state.previewThumbnail} alt={state.previewTitle ?? "preview"} /> : null}
          {state.previewTitle ? <p className="preview-title">{state.previewTitle}</p> : null}
        </div>
        {state.previewPlaylist ? (
          <div className="playlist">
            <label className="check">
              <input
                type="checkbox"
                checked={state.downloadPlaylist}
                disabled={state.status === "downloading"}
                onChange={(event) => setState((prev) => ({ ...prev, downloadPlaylist: event.target.checked }))}
              />
              <span>
                Es una lista de reproducción: descargar todos los archivos
                {state.previewPlaylistCount ? ` (${state.previewPlaylistCount})` : ""}
              </span>
            </label>
            <div className="range-row">
              <label>
                Desde
                <input
                  type="number"
                  min={1}
                  max={state.previewPlaylistCount ?? undefined}
                  placeholder="1"
                  value={state.rangeStart}
                  disabled={!state.downloadPlaylist || state.status === "downloading"}
                  onChange={(event) => setState((prev) => ({ ...prev, rangeStart: event.target.value }))}
                />
              </label>
              <label>
                Hasta
                <input
                  type="number"
                  min={1}
                  max={state.previewPlaylistCount ?? undefined}
                  placeholder={state.previewPlaylistCount ? String(state.previewPlaylistCount) : "final"}
                  value={state.rangeEnd}
                  disabled={!state.downloadPlaylist || state.status === "downloading"}
                  onChange={(event) => setState((prev) => ({ ...prev, rangeEnd: event.target.value }))}
                />
              </label>
            </div>
            <div className="range-row">
              <label>
                Reintentos
                <select
                  value={state.retries}
                  disabled={!state.downloadPlaylist || state.status === "downloading"}
                  onChange={(event) => setState((prev) => ({ ...prev, retries: event.target.value }))}
                >
                  {["0", "1", "2", "3", "5"].map((n) => (
                    <option key={n} value={n}>
                      {n}
                    </option>
                  ))}
                </select>
              </label>
            </div>
            {state.entriesLoading ? <p className="status">Cargando títulos de la lista...</p> : null}
            {state.entriesError ? <p className="status">{state.entriesError}</p> : null}
            {state.playlistEntries.length > 0 ? (
              <div className="tracklist">
                {state.playlistEntries.map((entry) => {
                  const failed = entry.id !== "" && state.failedIds.includes(entry.id);
                  const duration = formatDuration(entry.duration);
                  return (
                    <div className={failed ? "track failed" : "track"} key={`${entry.index}-${entry.id}-${entry.title}`}>
                      <span className="track-thumb">
                        {entry.thumbnail ? <img src={entry.thumbnail} alt="" loading="lazy" /> : null}
                      </span>
                      <span className="track-index">{entry.index}</span>
                      <span className="track-title">{entry.title}</span>
                      <span className="track-meta">
                        {duration ? <span className="track-duration">{duration}</span> : null}
                        {failed ? <span className="track-flag">falló</span> : null}
                      </span>
                    </div>
                  );
                })}
              </div>
            ) : null}
          </div>
        ) : null}
        <div className="actions">
          <button className="primary" onClick={() => download()} disabled={state.status === "downloading"}>
            {state.status === "downloading" ? "Descargando..." : "Descargar"}
          </button>
          {state.status === "downloading" ? (
            <button className="danger" onClick={cancel}>
              Cancelar
            </button>
          ) : null}
          {state.status !== "downloading" && failedIndices.length > 0 ? (
            <button className="warn" onClick={() => download(failedIndices)}>
              Reintentar fallidos ({failedIndices.length})
            </button>
          ) : null}
          <button className="secondary" onClick={clear}>
            Limpiar
          </button>
        </div>
        <p className="status">{state.status} · {state.message}</p>
        {state.status === "downloading" && state.progress !== null ? (
          <div className="progress">
            <div className="progress-bar" style={{ width: `${state.progress}%` }} />
          </div>
        ) : null}
        <details className="logbox">
          <summary>Registro de yt-dlp ({state.logs.length})</summary>
          <pre>{state.logs.length > 0 ? state.logs.join("\n") : "Sin actividad todavía."}</pre>
        </details>
      </section>

      {src ? (
        <section className="player">
          {state.kind === "video" ? <video controls src={src} /> : <audio controls src={src} />}
        </section>
      ) : null}

      <footer>PILLDOWNLOADER · escritorio oscuro</footer>
    </div>
  );
}
