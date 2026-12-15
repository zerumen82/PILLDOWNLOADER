## 2026-12-15 (0.3.8: auditoria de calidad + instalada sobre 0.3.6)
- Pedido del usuario: descargar MP4 o MP3 eligiendo calidad si esta
  disponible, revisar posibles errores y comprobar si la version
  instalada era la ultima.
- Version instalada NO era la ultima: registro/exe en 0.3.6 (29/11);
  la 0.3.7 (selector de calidad) estaba construida sin instalar. yt-dlp
  2026.12.12 = ultima en PyPI (consultado en vivo); ffmpeg 9.0.2 y node
  v26.2.0 presentes.
- Spec nueva `spec/11-auditoria-calidad.md`. Fixes aprobados por el
  usuario (opcion recomendada del plan): `parse_kind` valida
  audio/mp3/video/mp4; `resolve_ytdlp` elige el candidato de mayor
  version (comparacion numerica) y `download` registra la elegida;
  preflight ffmpeg (error claro) y node (aviso en el registro); aviso
  post-descarga con ffprobe si el archivo real supera el tope pedido
  (el fallback de spec/10 antes descargaba la mejor calidad sin
  avisar); `decode_output` tambien en preview/listado; timeouts de
  60/120 s; `recent_media_files` solo extensiones multimedia y
  tamano > 0. Frontend: `preview` devuelve `PreviewInfo`, se recuerda
  la URL previsualizada y `download` espera al preview si la URL
  difiere (cierra la carrera blur->clic con listas de reproduccion).
- Verificacion real: `cargo test` PASS (9 tests, 3 nuevos), `tsc
  --noEmit` PASS, `vite build` PASS, `npx tauri build` PASS.
  Selector con `--simulate` sobre aqz-KE-bpKQ: best -> 1080, tope
  720 -> 720, tope 360 -> 360. Descarga real de 8 s: MP4 640x360
  (ffprobe height=360, 8,03 s) y MP3 (8,0 s, sin pista de video).
  Instalador 0.3.8 en silencio: registro DisplayVersion 0.3.8, exe
  FileVersion 0.3.8, arranque OK (titulo "PillDownloader v0.3.8",
  proceso cerrado tras la prueba).
- No verificado: la UI en pantalla (selector visible al elegir MP4)
  ni el aviso de fallback con un video real sin formato bajo el tope
  (el parseo ffprobe va cubierto por test unitario).
- Version 0.3.8 en package.json, frontend/package.json, Cargo.toml,
  tauri.conf.json (version y titulo), badge del README (specs 01..11).
  Instalador: `src-tauri/target/release/bundle/nsis/PillDownloader_0.3.8_x64-setup.exe`.
  Cambios sin commitear.

## 2026-12-14 (XHamster `No video formats found` + selector de calidad)
- Reporte del usuario: `ERROR: [XHamster] xh6oMpi: No video formats found!`
  (codigo 1). Pidio ademas poder elegir la calidad, con un valor
  predefinido pero con opcion de cambio.
- Causa raiz probada: no era la app. XHamster cambio su cifrado
  (yt-dlp#18209: todos los formatos "invalid ciphertext") y el arreglo
  (#18213, fusionado 2026-12-09) solo llego en la estable 2026.12.12.
  La maquina tenia yt-dlp 2026.11.23. Reproducido fuera de la app con
  `-F` sobre `xh6oMpi` y otro video: mismo error antes del arreglo.
- Arreglo (con aprobacion expresa): `python -m pip install -U
  "yt-dlp[default]"` -> yt-dlp 2026.12.12 + yt-dlp-ejs 0.9.0. Despues,
  `-F` sobre `xh6oMpi` lista formatos hasta 1080p. OJO: este solo
  arreglo ya desbloquea XHamster en el ejecutable 0.3.6 instalado.
- Spec nueva `spec/10-calidad.md`. Backend (`lib.rs`): `download` acepta
  `quality` y `video_format_selector` traduce el preset: `best`/vacio =
  selector historico exacto (`BEST_VIDEO_SELECTOR`); `2160|1080|720|480|360`
  = mismo selector con `[height<=N]` y el `best` como ultimo recurso;
  otro valor -> error antes de lanzar yt-dlp. En MP3 se ignora.
- Frontend (`App.tsx`): selector Calidad solo en modo MP4, por defecto
  "Mejor (predefinido)"; se conserva al pulsar Limpiar.
- Verificacion real: `--simulate` sobre `xh6oMpi` elige 1080p con `best`,
  720 con tope 720 y 240 con tope 360. Descarga real con los argumentos
  del backend y tope 720: MP4 h264 de 720p, 154,6 s, 25,7 MB (ffprobe).
  `cargo test` PASS (6 tests, 3 nuevos de calidad), `cargo check` PASS,
  `tsc --noEmit` PASS, `vite build` PASS.
- No verificado: la UI en pantalla (el exe release arranca y sigue vivo).
- Version 0.3.7 en package.json, frontend/package.json, Cargo.toml,
  tauri.conf.json (version y titulo), badge del README y portada docs.
  Instalador: `src-tauri/target/release/bundle/nsis/PillDownloader_0.3.7_x64-setup.exe`
  (3,12 MB), `npx tauri build` PASS.

## 2026-11-28 (0.3.6: botón Limpiar + versión)
- Versión subida a 0.3.6 en package.json, frontend/package.json, Cargo.toml, tauri.conf.json y título de ventana.
- Instalador: `src-tauri/target/release/bundle/nsis/PillDownloader_0.3.6_x64-setup.exe`.
- Checks: build PASS, tsc PASS, frontend build PASS.
- Trabajo solicitado: botón que limpia lista de enlaces, preview y libera recursos.
- Spec: `spec/09-limpiar.md`.
- Frontend: `clear()` resetea estado a `initialState` (conserva `destFolder`), invalida previews en vuelo y cancela descarga activa; botón "Limpiar" en `.actions`.
- Checks: `tsc --noEmit` PASS, `npm run frontend:build` PASS.


## 2026-11-23

- Trabajo solicitado: implementar descarga real de YouTube/streaming (sustituir GET directo).
- Se verificó entorno: yt-dlp disponible vía `python -m yt_dlp` (2026.10.26), ffmpeg presente, node presente.
- Pruebas manuales de yt-dlp: audio MP3 y video MP4 descargados correctamente con `--print after_move:filepath`.
- Se creó `spec/01-descarga-streaming.md` (SDD) con el diseño.
- Se reescribirá `src-tauri/src/lib.rs` para invocar yt-dlp como subprocess, emitir progreso y devolver ruta final.
- Se actualizará `frontend/src/App.tsx` para escuchar progreso.
- Implementación completada:
  - `src-tauri/src/lib.rs`: comando `download` invoca yt-dlp (resuelve `yt-dlp` o `python -m yt_dlp`), emite `log` y `progress`, devuelve ruta final. Video usa H.264+AAC para compatibilidad de reproducción en webview.
  - `frontend/src/App.tsx`: escucha `progress`, barra de progreso, estado.
- Verificación: `cargo check` PASS, `tsc --noEmit` PASS, `vite build` PASS, `tauri dev` compila y arranca.
- Verificación end-to-end vía CDP (UI real): descarga audio OK -> archivo MP3; descarga video OK -> MP4 H.264+AAC; asset protocol fetch 200 (audio/mpeg, video/mp4), reproducción viable.

## 2026-11-23 (preview)
- Trabajo solicitado: preview automático (miniatura + título) al blur del enlace.
- Spec: `spec/02-preview.md`.
- Backend: comando `preview(url)` invoca yt-dlp `--print title --print thumbnail`, devuelve `{title, thumbnail}`.
- Frontend: estado preview, disparo en blur, render debajo del botón Descargar con estilos.
- Verificación: `cargo check` PASS, `tsc --noEmit` PASS, `vite build` PASS.

## 2026-11-23 (versión 0.2.0)
- Se incrementó versión a 0.2.0 en Cargo.toml, tauri.conf.json, package.json (raíz y frontend).
- Recompilación completa: `npm run build` PASS; instalador NSIS generado en `src-tauri/target/release/bundle/nsis/PillDownloader_0.2.0_x64-setup.exe`.

## 2026-11-28 (0.3.1: sin ventanas CMD + error MP3 pendiente)
- Reporte del usuario: al descargar en MP3 sale un error y "se abren CMDs" al
  pulsar cosas.
- Causa de las ventanas CMD: los hijos (`python -m yt_dlp`, `taskkill`) se
  lanzaban sin `CREATE_NO_WINDOW`; en release (sin consola propia) Windows crea
  una ventana por proceso. Arreglado con `base_command()` / `async_command()`
  (0x08000000) usando `tokio::process::Command::from(std_cmd)` en `run_ytdlp`,
  `preview`, `playlist_entries`, `resolve_ytdlp` y `kill_process_tree`.
- Versión 0.3.1 e instalador regenerado:
  `src-tauri/target/release/bundle/nsis/PillDownloader_0.3.1_x64-setup.exe`.
- Reproducción del flujo audio con los mismos argumentos del backend (vídeo,
  music.youtube.com, plantilla + `-P` + archive + `--js-runtimes node`):
  descarga y convierte a MP3 correctamente (exit 0) vía `python -m yt_dlp`.
  `ffmpeg` disponible en `~/scoop/shims`. No se reproduce fuera de la app.
- Para conseguirlo: 0.3.2 añade un panel "Registro de yt-dlp (N)" en la UI
  (`<details>` con las últimas 200 líneas del evento `log`, incluidos los
  `ERROR:` y el comando ejecutado). Solo frontend; `tsc` PASS y build OK.
  Instalador: `PillDownloader_0.3.2_x64-setup.exe`.

## 2026-11-28 (0.3.3: causa real del fallo MP3 resuelta)
- El registro de 0.3.2 dio la causa: `n challenge solving failed` con
  `TypeError: a.addOnDisposeCallback is not a function`. No es un fallo de la
  app: es el bug del solver EJS de yt-dlp con los players nuevos de YouTube
  (yt-dlp/yt-dlp#18123), **corregido en la estable 2026.11.23**. La instalación
  tenía `2026.10.26`, así que YouTube dejaba formatos fuera y, al no haber
  archivo final, la app mostraba "no se obtuvo ruta final".
- Arreglo aplicado en la máquina: `python -m pip install -U "yt-dlp[default]"`
  -> yt-dlp 2026.11.23 + yt-dlp-ejs 0.8.0.
- Verificación real con los argumentos exactos del backend (`-P`, `temp:`,
  `--download-archive`, `--js-runtimes node`, `-x --audio-format mp3
  --audio-quality 0`) sobre `EjxupIXynpY`: sin aviso de EJS, exit 0 y MP3 final
  de 2,6 MB. `--extractor-args youtube:player_client=…` se descartó (tv_simply,
  ios y mweb no ofrecen formato para ese vídeo).
- Mejora defensiva en `run_ytdlp`: si yt-dlp sale con éxito sin descargar nada,
  el mensaje de error incluye ahora el último `WARNING:` en vez de quedarse en
  "no se obtuvo ruta final (ningun archivo descargado)".
- Versión 0.3.3 en `package.json`, `frontend/package.json`,
  `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` y título de ventana.
  Instalador: `PillDownloader_0.3.3_x64-setup.exe` (3,19 MB).
- Checks: `cargo check` PASS, `tsc --noEmit` PASS, `npx tauri build` PASS, exe
  release arranca y sigue vivo sin stderr. UI no vista en pantalla.

## 2026-11-28 (version 0.3.0 + instalador NSIS)
- Versión subida a 0.3.0 en `package.json`, `frontend/package.json`,
  `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` y título de ventana.
- Instalador generado con `npx tauri build` (target nsis ya configurado):
  `src-tauri/target/release/bundle/nsis/PillDownloader_0.3.0_x64-setup.exe`
  y exe suelto en `src-tauri/target/release/pilldownloader.exe`.
- Avisos del bundler (no bloqueantes): `__TAURI_BUNDLE_TYPE variable not found
  in binary` (afecta solo al updater, no se usa) y `STATIC_VCRUNTIME`
  deprecado.

## 2026-11-28 (miniaturas, duración y reintentar fallidos)
- Trabajo solicitado: miniatura y duración por título de la lista; botón para
  reintentar solo los fallidos marcados en rojo.
- Specs actualizadas: `06` (entries con `duration` y `thumbnail`) y `07`
  (parámetro `items` y botón de reintento de fallidos).
- Backend: `playlist_entries` devuelve duración (segundos) y miniatura (via
  `pick_thumbnail`); `download` acepta `items: Option<Vec<u64>>` y lo traduce a
  `--playlist-items 3,7,9` (tope 500 índices), ignorando el rango Desde/Hasta
  en ese caso.
- Frontend: fila con miniatura 48×27, número, título, duración (`m:ss` /
  `h:mm:ss`) y etiqueta "falló"; botón "Reintentar fallidos (N)" que relanza la
  descarga solo con esos índices y actualiza `failedIds` con los que sigan
  fallando.
- Verificación real: `--playlist-items "1,3"` descargó exactamente los elementos
  1 y 3 del playlist de prueba; entradas planas traen `duration` (235, 650) y 4
  miniaturas (`hqdefault`).
- Checks: `cargo check` PASS, `tsc --noEmit` PASS, `npm run frontend:build` PASS.
- No verificado: aspecto visual (miniaturas/colores) en la app real.

## 2026-11-28 (fallidos en rojo + reintentos elegibles)
- Trabajo solicitado: marcar en rojo los títulos que fallaron y elegir el
  número de reintentos desde la UI.
- Specs actualizadas: `06` (entries con `id`) y `07` (`retries`, `failed_ids`).
- Backend: `playlist_entries` devuelve `id`; `download` acepta `retries`
  (0-10, por defecto 2); `parse_error_item_id` extrae el id de
  `ERROR: [youtube] <id>: ...`; `DownloadOutcome.failed_ids` lleva los ids que
  siguen fallando tras el último intento (el anterior que luego acertó ya no
  aparece).
- Frontend: selector de reintentos en el bloque de lista; los títulos cuyo id
  está en `failedIds` se pintan en rojo con la etiqueta "falló"; se limpia al
  iniciar otra descarga o cambiar de URL.
- Verificación: parser probado con `rustc` y asserts sobre las 5 formas reales
  (incluida una con espacios que debe descartarse) → PARSE_OK; entradas reales
  del playlist traen id (fOT0BUpITw8, NFvDHYMzj9U, ...).
- Checks: `cargo check` PASS, `tsc --noEmit` PASS, `npm run frontend:build` PASS.
- Limitación: extractores que no exponen id por entrada no marcan fallidos.

## 2026-11-28 (reintento de elementos fallidos)
- Trabajo solicitado: reintentar automáticamente los elementos de una lista que
  fallaron.
- Spec: `spec/07-reintentos-de-lista.md`.
- Hallazgo verificado: con `--ignore-errors` yt-dlp sale con código 0 aunque
  falle un elemento, así que el fallo se detecta por líneas `ERROR:` de stderr
  (formato: `ERROR: [youtube] <id>: This video is unavailable`).
- Hallazgo verificado: yt-dlp **redescarga por defecto**; para que el reintento
  no vuelva a bajar lo ya completado se usa `--download-archive`
  (`<scratch>/archive.txt`, borrado al terminar). Los elementos fallidos no se
  registran en el archivo, así que el reintento sí los vuelve a intentar.
- Backend: helper `run_ytdlp` (una pasada → files/errors/cancelled/success); en
  modo lista hasta 3 intentos con 2 s entre ellos; entre intentos se borra solo
  `work/` (intermedios) y se conserva el archive. `DownloadOutcome` añade
  `failed`.
- Frontend: mensaje "N archivo(s) descargados, M sin completar tras reintentar".
- Checks: `cargo check` PASS, `tsc --noEmit` PASS.
- No verificado: lista real con elementos mixtos ok/fallidos (no se reprodujo un
  fallo parcial real); el resto de piezas (detección de ERROR:, saltado por
  archive, no registro de fallidos) sí se comprobó con yt-dlp real.

## 2026-11-28 (limpieza al cancelar)
- Trabajo solicitado: cerrar la limitación de archivos parciales al cancelar.
- Intento 1 FALLIDO: `-P temp:<dir>` junto a un `-o` absoluto **no** redirige los
  intermedios (quedaban en el destino). Verificado con descarga real.
- Solución válida (verificada): plantilla relativa `%(title).180s.%(ext)s` +
  `-P <destino>` (home) + `-P temp:<scratch>`; el scratch es
  `<temp>/pilldownloader/parts/<timestamp>` y se borra al terminar la descarga
  (también al cancelar). `--print after_move:filepath` sigue devolviendo la ruta
  final absoluta.
- Verificación real: cancelando a los 4 s el destino quedó vacío y los
  intermedios estaban en el scratch; descarga completa movió el MP3 al destino y
  dejó el scratch vacío.
- Checks: `cargo check` PASS.

## 2026-11-28 (rango, cancelación y títulos de lista)
- Trabajo solicitado: selector de rango (del vídeo 5 al 20), cancelar descarga en
  curso y mostrar los títulos de la lista antes de descargar.
- Specs: `spec/04-rango-de-lista.md`, `spec/05-cancelar-descarga.md`,
  `spec/06-titulos-de-lista.md`.
- Backend: `download` acepta `start`/`end` (`--playlist-items a-b`, `a-`, `1-b`;
  error si fin < inicio); estado `DownloadControl { pid, cancelled }` con
  `.manage(...)`; comando `cancel_download` (taskkill /T /F en Windows, kill
  -TERM en Unix); comando `playlist_entries` (`-J --flat-playlist
  --playlist-items 1-500`) que devuelve `[{index, title}]`.
- Permisos: `allow-playlist-entries` y `allow-cancel-download` en capabilities y
  build.rs.
- Frontend: campos numéricos Desde/Hasta (se deshabilitan si el check de lista
  está desmarcado), lista de títulos numerada con scroll, botón Cancelar durante
  la descarga; el botón Descargar pasa debajo del preview para que la lista se
  vea antes de descargar.
- Verificación real: `--playlist-items 5-6` seleccionó solo los índices 5 y 6;
  `-J --flat-playlist --playlist-items 1-500` devolvió las 182 entradas (sin
  `playlist_index` en modo plano, se usa el orden como fallback); `taskkill
  /PID <pid> /T /F` terminó una descarga en curso sin dejar archivo.
- Checks: `cargo check` PASS, `tsc --noEmit` PASS, `npm run frontend:build` PASS.
- No verificado: la UI real (check, inputs, lista) no se abrió en pantalla.

## 2026-11-28 (nombre del vídeo y listas)
- Trabajo solicitado: el archivo debe llamarse como el vídeo; si la URL es una
  lista de reproducción, poder elegir descargar todos los archivos.
- Spec: `spec/03-nombre-video-y-playlist.md`.
- Causa de nombres raros: plantilla `%(title).150s [%(id)s].%(ext)s` añadía el
  id entre corchetes.
- Cambios backend (`src-tauri/src/lib.rs`): plantilla `%(title).180s.%(ext)s`;
  `download` acepta `playlist: Option<bool>` (sin `--no-playlist` y con
  `--ignore-errors` en modo lista) y devuelve `{ files: [...] }`;
  `preview` usa `-J --flat-playlist --playlist-items 1` y devuelve
  `{ title, thumbnail, playlist, playlist_count }`.
- Limpieza: se eliminaron restos de depuración (descarga automática del vídeo de
  prueba al arrancar y escritura de `stdout_debug.txt` en ruta hardcodeada).
- Cambios frontend: check "Es una lista de reproducción: descargar todos los
  archivos (N)" (marcado por defecto al detectar lista), mensaje con el número de
  archivos descargados, reproductor con el primer archivo.
- Verificación real con yt-dlp: `--print filename` con la nueva plantilla genera
  `Rick Astley - Never Gonna Give You Up (Official Video) (4K Remaster).webm`;
  descarga real de 2 elementos de una lista generó 2 MP3 con el título de cada
  vídeo y 2 líneas `after_move:filepath` (capturadas todas).
- Checks: `cargo check` PASS, `tsc --noEmit` PASS, `npm run frontend:build` PASS.

## 2026-11-27 (fix runtime)
- Problemas reportados: preview no funcionaba, no se guardaba nombre de descarga, error JS al primer clic, icono de escritorio negro.
- Causa raíz: comandos de app (download/preview/...) no tenían permisos ACL (build.rs no registraba comandos) y faltaba `dialog:default`; CSP bloqueaba miniaturas externas.
- Cambios: build.rs registra comandos; capabilities añade allow-* y dialog:default y core:default; CSP permite img/media https; template de salida usa título original; iconos regenerados.
- Verificación: cargo check PASS, tsc PASS, vite build PASS.

## 2026-11-28 (0.3.4: error al descargar una lista)
- Sintoma: `error · no se obtuvo ruta final (ningun archivo descargado)` al
  descargar una lista.
- Reproducido fuera de la app con los argumentos del backend: `--ignore-errors
  --playlist-items 900-905` sobre una lista mas corta hace que yt-dlp salga con
  codigo 0 sin imprimir ninguna ruta (`after_move:filepath` nunca se ejecuta),
  asi que el backend se quedaba sin archivos y sin error que mostrar.
- Se descarto que fuera el motor: MP3 y MP4, y repetir sobre un archivo ya
  existente, devuelven la ruta final correctamente con yt-dlp 2026.11.23
  (probado con `python -m yt_dlp` y con `yt-dlp.exe`).
- Frontend (`App.tsx`): antes de lanzar, si `Desde` supera el numero de
  elementos conocidos (lista cargada o `playlist_count`) se rechaza con
  "La lista tiene N elemento(s): 'Desde' (M) queda fuera"; si `Hasta` se pasa,
  se recorta al total. `max` tambien en el campo Desde.
- Backend (`lib.rs`): si no hay archivos y no hay error, en modo lista el
  mensaje pasa a "la lista no tenia elementos en el rango pedido (revisa
  Desde/Hasta)" en vez del generico "no se obtuvo ruta final".
- Spec `04-rango-de-lista.md` actualizada (validacion del rango contra el total).
- Checks: `cargo check` PASS, `tsc --noEmit` PASS, `npx tauri build` PASS.
- Instalador: `src-tauri/target/release/bundle/nsis/PillDownloader_0.3.4_x64-setup.exe`.
- No verificado: la validacion en la UI real no se ha visto en pantalla.

## 2026-11-28 (0.3.5: causa real del "no se descargo nada" + barra de progreso)
- Sintoma nuevo tras 0.3.4: `error · la lista no tenia elementos en el rango
  pedido (revisa Desde/Hasta)` con un rango valido.
- Causa raiz demostrada: yt-dlp en Windows imprime la ruta en la pagina de
  codigos ANSI. Reproducido con `--print after_move:filepath` sobre la lista
  `PLFgquLnL59alCl_2TQvOiD5Vgm1hCaGSI`: la linea
  `C:\...\Arc\xE1ngel - FN8 ( Video Lyric ).mp3` es UTF-8 invalido (byte 0xE1);
  decodificada como cp1252 da `Arcángel - FN8 ...` y el archivo existe
  (`os.path.exists` -> True). El backend usaba `BufReader::lines()`, que
  devuelve `Err` y corta el bucle al primer byte invalido: se perdian TODAS las
  rutas capturadas y parecia que no se habia descargado nada.
- Backend: lectura de stdout/stderr con `read_until(b'\n')` + `decode_output`
  (UTF-8 estricto, si falla mapeo cp1252/Latin-1) en vez de `lines()`.
- Backend: si una pasada no imprime rutas pero hay archivos multimedia nuevos
  en el destino (`recent_media_files`, ventana de 5 s), se devuelven esos
  archivos y se avisa en el registro.
- Backend: si no hay archivos ni error pero yt-dlp dijo algo, el mensaje incluye
  su ultima linea (`stderr_tail`) en lugar de adivinar.
- Barra de progreso: `--print` implica `--quiet` y suprimia el progreso; se
  añaden `--progress --newline`, se filtran las lineas `[download]`/`[#` y se
  emite progreso global `(terminados + % archivo) / total` con
  `expected_items` (seleccionados, rango Desde-Hasta, o 1 para video suelto).
- Spec nueva `spec/08-salida-de-ytdlp.md`; `spec/01` enlaza a ella.
- Verificacion real: `cargo test` (3 tests nuevos: decode cp1252, decode UTF-8,
  progreso global) PASS; `tsc --noEmit` PASS; `npx tauri build` PASS.
- Instalador: `src-tauri/target/release/bundle/nsis/PillDownloader_0.3.5_x64-setup.exe`.
- No verificado en pantalla: la barra de progreso en la GUI real.
