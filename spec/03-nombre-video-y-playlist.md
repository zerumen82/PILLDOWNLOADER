# Spec 03 — Nombre del archivo = título del video y descarga de listas

## Objetivo
1. El archivo descargado debe llamarse exactamente como el vídeo (sin sufijos
   añadidos tipo `[id]`).
2. Si la URL es una lista de reproducción, el preview debe indicarlo y el
   usuario debe poder elegir entre descargar solo ese vídeo o **todos** los
   archivos de la lista.

## Alcance
- Backend (Rust)
  - `preview(url)` pasa a invocar `yt-dlp -J --flat-playlist --playlist-items 1`
    y devuelve `{ title, thumbnail, playlist, playlist_count }`.
  - `download(url, kind, dest, playlist)` acepta `playlist: Option<bool>`:
    - `playlist = false` (o ausente) → `--no-playlist` (una sola pieza).
    - `playlist = true` → sin `--no-playlist`, con `--ignore-errors` para que un
      elemento roto no aborte el resto.
  - Plantilla de salida `%(title).180s.%(ext)s`: el nombre del archivo es el
    título del vídeo (truncado solo si excede 180 caracteres).
  - Devuelve `{ files: [..] }` con todas las rutas finales obtenidas.
- Frontend
  - Preview muestra la lista si lo es y un check "Descargar toda la lista
    (N archivos)" (marcado por defecto al detectar lista).
  - Al terminar, informa cuántos archivos se descargaron; el reproductor
    muestra el primero.

## Comportamiento
1. Preview: parsear JSON; `_type == "playlist"` → `playlist = true`,
   `playlist_count` desde `playlist_count` o `len(entries)` en modo plano.
2. Descarga: construir args según `playlist`; recoger todas las líneas
   `after_move:filepath` de stdout (una por archivo).
3. Progreso: se emite por elemento (porcentaje del elemento en curso) y 100 % al
   final de todo el lote.
4. Si no se obtuvo ninguna ruta → error claro.

## Fuera de alcance
- Listado/picker de elementos individuales de la lista.
- Rangos de playlist (`--playlist-items N-M`).
- Reanudar descargas interrumpidas más allá del comportamiento de yt-dlp.
