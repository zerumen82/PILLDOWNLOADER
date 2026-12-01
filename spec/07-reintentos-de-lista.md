# Spec 07 — Reintento automático de elementos fallidos

## Objetivo
Cuando una descarga de lista tiene elementos que fallan, reintentarlos
automáticamente sin volver a descargar los que ya se completaron.

## Alcance
- Backend
  - `run_ytdlp(...)` ejecuta una pasada y devuelve `{ files, errors, cancelled,
    success, exit_code, last_stderr }`; se consideran fallos las líneas de
    stderr que empiezan por `ERROR:`.
  - En modo lista el número de reintentos lo elige el usuario (`retries`, 0-10,
    por defecto 2 → hasta 3 intentos) con 2 s entre ellos; en vídeo suelto, 1
    (yt-dlp ya reintenta la red).
  - `--download-archive <scratch>/archive.txt` dentro del scratch de la
    descarga: los elementos ya completados no se vuelven a bajar en el reintento
    y se borra al terminar.
  - Entre intentos se limpia solo la carpeta de trabajo (`work/`), no el
    archivo de descargas.
  - `DownloadOutcome` incluye `failed` (elementos que siguen fallando tras el
    último intento) y `failed_ids`: ids extraídos de las líneas
    `ERROR: [extractor] <id>: ...` del último intento.
  - `playlist_entries` devuelve también `id` por elemento para poder marcar los
    fallidos en la lista.
- Frontend: mensaje "N archivo(s) descargados, M sin completar tras reintentar";
  selector de reintentos en el bloque de lista; los títulos cuyo id está en
  `failed_ids` se muestran en rojo con la etiqueta "falló".
- Botón "Reintentar fallidos (N)": llama a `download` con `items` = índices de
  los elementos fallidos, que el backend traduce a `--playlist-items 3,7,9`
  (sin rango Desde/Hasta). Sustituye `failed_ids` por los que sigan fallando.

## Comportamiento
1. `--ignore-errors` hace que yt-dlp salga con código 0 aunque falle algún
   elemento; por eso el reintento se dispara por líneas `ERROR:`, no por código
   de salida.
2. Si el proceso sale con código distinto de 0, también se reintenta (hasta el
   último intento) y el último error se reporta.
3. Cancelar corta los reintentos inmediatamente.
4. Si tras todos los intentos no hay ningún archivo, se devuelve error con el
   último mensaje.

## Fuera de alcance
- Reintentos con backoff exponencial o configurables por el usuario.
- Reintentar vídeos sueltos (solo listas).
