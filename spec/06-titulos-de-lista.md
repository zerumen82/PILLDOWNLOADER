# Spec 06 — Títulos de la lista antes de descargar

## Objetivo
Mostrar en la UI los títulos que componen la lista de reproducción antes de
iniciar la descarga, numerados para poder elegir un rango.

## Alcance
- Backend: comando `playlist_entries(url)` que invoca
  `yt-dlp -J --flat-playlist --playlist-items 1-500` y devuelve
  `[{ index, title, id, duration, thumbnail }]` (duración en segundos, miniatura
  hq). Si la URL no es lista o no hay entradas, devuelve `[]`. El `id` permite
  marcar los elementos fallidos tras la descarga.
- Frontend: al detectar lista en el preview se piden las entradas y se muestran
  en una lista con scroll (máximo 500; se avisa si se recorta) con su número.

## Comportamiento
1. La extracción es plana (rápida, sin descargar medios).
2. Los títulos se muestran numerados igual que el rango "Desde/Hasta", con
   miniatura (48×27) y duración en formato `m:ss` / `h:mm:ss`.
3. Un fallo al listar no bloquea la descarga: se muestra el error y se sigue
   pudiendo descargar la lista completa.

## Fuera de alcance
- Selección individual (checkboxes) de elementos.
- Paginación de listas de más de 500 elementos.
