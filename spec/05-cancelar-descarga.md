# Spec 05 — Cancelar descarga en curso

## Objetivo
Poder abortar la descarga en curso (vídeo suelto o lista completa) desde la UI.

## Alcance
- Backend
  - Estado compartido `DownloadControl { pid, cancelled }` registrado con
    `.manage(...)`.
  - `download` guarda el PID del proceso yt-dlp al lanzarlo, limpia el estado al
    terminar y, si se pidió cancelación, devuelve error `"Descarga cancelada"`.
  - `cancel_download()` marca el flag y mata el árbol de procesos del PID
    (`taskkill /PID <pid> /T /F` en Windows, `kill -TERM` en Unix) para que
    también muera el ffmpeg hijo.
  - Cada descarga usa una carpeta scratch propia
    (`<temp>/pilldownloader/parts/<timestamp>`): se lanza yt-dlp con `-P <destino>`
    + `-P temp:<scratch>` y plantilla relativa `%(title).180s.%(ext)s`, de modo
    que descargas parciales y fragmentos no se escriben junto al destino. Al
    terminar (bien, mal o cancelada) se borra la carpeta scratch.
- Frontend: botón "Cancelar" mientras se descarga; el resultado de cancelación
  vuelve a estado inactivo con mensaje "Descarga cancelada".

## Comportamiento
1. Si no hay descarga activa, `cancel_download` no hace nada (Ok).
2. No quedan archivos parciales en la carpeta destino: al cancelar se elimina
   la carpeta scratch de esa descarga.
3. El botón "Descargar" se deshabilita durante la descarga; "Cancelar" se
   deshabilita fuera de ella.

## Fuera de alcance
- Cancelar solo un elemento concreto de la lista.
- Limpieza automática de `.part`.
