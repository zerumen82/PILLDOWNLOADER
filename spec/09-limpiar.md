# Spec 09 — Botón Limpiar

## Objetivo
Botón "Limpiar" que vacía la URL, el preview, la lista de enlaces, los logs, el
progreso y el reproductor, y libera recursos (cancela descarga en curso).

## Alcance
- Frontend (`App.tsx`):
  - `clear()` resetea el estado a `initialState` preservando `destFolder`; incrementa
    `previewSeq` para invalidar previews en vuelo; si `status === "downloading"` invoca
    `cancel_download` antes de resetear.
  - Botón "Limpiar" en `.actions` (habilitado siempre; si descarga activa, cancela primero).
- Backend: reutiliza `cancel_download` existente; sin comandos nuevos.

## Comportamiento
1. Cancela la descarga activa si la hay (libera proceso/scratch).
2. Vacía URL, preview, lista, logs, progreso, archivo reproducido, fallidos, rango.
3. Conserva la carpeta destino elegida.
4. No borra archivos del usuario.

## Fuera de alcance
- Borrado de la carpeta destino o de archivos descargados.
- Limpieza de scratch huérfano (ya cubierta por cancelación).
