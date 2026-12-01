# Spec 01 — Descarga real de audio/video de streaming

## Objetivo
Reemplazar la descarga HTTP directa por extracción real de streams (YouTube y
similares) usando yt-dlp, obteniendo archivos MP3 (audio) o MP4 (video)
reproducibles en la app.

## Alcance
- Backend (Rust): comando `download(url, kind)` invoca yt-dlp como subprocess.
- Frontend: muestra progreso y reproduce el archivo resultante.
- Sin cambios de dependencias Rust (usa `tokio::process` ya disponible).

## Comportamiento
1. Validar URL no vacía.
2. Crear directorio temporal `pilldownloader`.
3. Resolver ejecutable yt-dlp: `yt-dlp` → `python -m yt_dlp` → `python3 -m yt_dlp`.
4. Ejecutar con template de salida y `--print after_move:filepath`.
   - audio: `-x --audio-format mp3 --audio-quality 0`
   - video: `-f bv*+ba/b --merge-output-format mp4`
   - común: `--no-playlist --js-runtimes node`
5. Emitir eventos `log` (líneas) y `progress` (0–100). Lectura de la salida y
   cálculo del progreso: ver `spec/08-salida-de-ytdlp.md`.
6. Devolver la ruta final impresa por yt-dlp.
7. Error claro si yt-dlp no está disponible o falla.

## Fuera de alcance
- Empaquetado de binarios yt-dlp/ffmpeg en el instalador.
- Descargas paralelas o cola.
- Historial persistente.
