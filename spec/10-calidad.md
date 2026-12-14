# Spec 10 — Selector de calidad (tope de resolución)

## Objetivo
Poder elegir la calidad de vídeo al descargar en MP4, con un valor
predefinido que conserva el comportamiento actual.

## Contexto
- Bug XHamster `xh6oMpi: No video formats found!`: causa raíz fuera de la
  app — XHamster cambió su cifrado y el arreglo de yt-dlp (#18213) exige
  yt-dlp >= 2026.12.12 (la máquina tenía 2026.11.23). Ver `memory.md`.
- Selector por presets (no lista real de formatos): funciona igual en
  vídeo suelto y en listas, y no añade llamadas de extracción.

## Comportamiento
1. Frontend (`frontend/src/App.tsx`): selector "Calidad" visible solo en
   modo MP4, con `Mejor (predefinido)` por defecto. Opciones:
   `best`, `2160` (4K), `1080`, `720`, `480`, `360`. La elección se
   conserva al pulsar Limpiar (como la carpeta destino).
2. Backend (`src-tauri/src/lib.rs`): `download` acepta `quality:
   Option<String>` y lo traduce con `video_format_selector`:
   - `None` / vacío / `best` → selector actual sin cambios:
     `bv*[vcodec^=avc1][ext=mp4]+ba[acodec^=mp4a][ext=m4a]/bv*+ba/b`
   - `2160|1080|720|480|360` → misma cadena con `[height<=N]` en las
     ramas acotadas, y la cadena `best` como último recurso si no
     hubiera ningún formato por debajo del tope.
   - Otro valor → error `Calidad invalida: ...` antes de lanzar yt-dlp.
3. En modo MP3 la calidad se ignora (no se aplica -f de vídeo).
4. El registro de inicio indica la calidad pedida cuando hay tope.

## Fuera de alcance
- Lista real de formatos por URL (format_id/resolución/peso exactos).
- Elegir códec o solo-audio a una tasa concreta.
- Empaquetar/actualizar yt-dlp desde la app (sigue siendo del sistema).
