# Spec 04 — Rango de la lista de reproducción

## Objetivo
Al descargar una lista completa, poder limitar qué elementos se descargan
(p. ej. del vídeo 5 al 20).

## Alcance
- Backend: `download(url, kind, dest, playlist, start, end)` con `start`/`end`
  opcionales (`Option<u64>`, 1-based). En modo lista:
  - `start` y `end` → `--playlist-items start-end`
  - solo `start` → `--playlist-items start-`
  - solo `end` → `--playlist-items 1-end`
  - ninguno → lista completa
  - `end < start` o valores `0` → error / ignorados (0 no es válido).
- Frontend: junto al check de lista, dos campos numéricos "Desde" y "Hasta"
  (vacíos = sin límite). Se deshabilitan si el check está desmarcado o hay una
  descarga en curso. Rango inválido (fin < inicio) se rechaza antes de lanzar.

## Comportamiento
1. Los campos se limpian al detectar una nueva URL (nuevo preview).
2. `Hasta` acepta como máximo el `playlist_count` cuando se conoce.
3. El mensaje final sigue informando cuántos archivos se descargaron.

4. Si `Desde` supera el número de elementos de la lista, la descarga se
   rechaza antes de lanzar yt-dlp con un mensaje que indica el total real
   (yt-dlp sale con código 0 sin descargar nada en ese caso).
5. Si `Hasta` supera el total, se recorta al último elemento de la lista.

## Fuera de alcance
- Selección de elementos individuales por título.
