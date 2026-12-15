# Spec 11 — Auditoría de calidad: fixes defensivos (0.3.8)

## Objetivo
Corregir los errores y riesgos detectados al auditar el selector de calidad
de 0.3.7, sin cambiar la UX de presets (`spec/10-calidad.md`).

## Contexto
- La 0.3.7 quedó construida pero **no instalada**: la máquina corría 0.3.6
  (sin selector). Este trabajo sube a 0.3.8 y se instala encima.
- Hallazgos de la auditoría (ver `memory.md` 2026-12-15):
  1. Fallback silencioso de calidad: pedir ≤360p sin formato por debajo
     descarga la mejor calidad sin avisar.
  2. `resolve_ytdlp()` prefería el `yt-dlp` standalone aunque fuera más
     viejo que el módulo pip (causa raíz de 3 incidentes previos).
  3. Un `kind` desconocido caía en la rama de vídeo pero se registraba
     como audio.
  4. Sin preflight de `ffmpeg`/`node`: su ausencia produce errores
     crípticos de yt-dlp a mitad de descarga.
  5. `preview`/`playlist_entries` decodificaban stdout con
     `from_utf8_lossy` en vez de `decode_output` (tildes cp1252 corruptas).
  6. `recent_media_files` aceptaba cualquier extensión no parcial.
  7. Sin timeouts en preview/listado.
  8. Carrera blur→preview→Descargar: el clic puede ganar a la resolución
     del preview y una lista se trata como vídeo suelto.

## Comportamiento
1. Backend (`src-tauri/src/lib.rs`):
   - `parse_kind`: acepta `audio|mp3` y `video|mp4`; otro valor es error
     antes de lanzar yt-dlp. La misma bandera (`is_audio`) gobierna args
     y mensajes de log.
   - `resolve_ytdlp` compara la versión reportada por cada candidato
     (`yt-dlp`, `python -m yt_dlp`, `python3 -m yt_dlp`) y elige la más
     nueva; devuelve la versión elegida y `download` la registra al inicio.
   - Preflight en `download`: sin `ffmpeg` → error claro antes de descargar;
     sin `node` → aviso en el registro (YouTube puede fallar).
   - Aviso post-descarga (`ffprobe`): si se pidió un tope y el archivo
     real supera el tope, el registro avisa que no había formato por
     debajo del tope y se descargó la mejor calidad disponible.
     El fallback de `spec/10` se mantiene (descarga la mejor disponible).
   - `decode_output` también en preview/listado (stdout y stderr).
   - `recent_media_files` solo acepta extensiones multimedia conocidas
     y archivos con tamaño > 0.
   - Timeouts: preview 60 s, listado 120 s, con mensaje claro.
2. Frontend (`frontend/src/App.tsx`): `preview` devuelve el
   `PreviewInfo` (o `null`); se recuerda la URL previsualizada y
   `download` espera al preview cuando la URL actual no coincide,
   usando su resultado para la detección de lista.
3. Versión 0.3.8 en package.json (raíz y frontend), Cargo.toml,
   tauri.conf.json (versión y título) y badge del README. Instalador
   NSIS generado e instalado sobre la 0.3.6.

## Fuera de alcance
- Lista real de formatos por URL y selector de bitrate MP3 (opción B,
  no aprobada en esta ronda).
- Empaquetar yt-dlp/ffmpeg/node dentro de la app.
- Timeout global de `download` (sigue existiendo Cancelar).
