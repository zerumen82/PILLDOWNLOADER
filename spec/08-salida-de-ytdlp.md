# Spec 08 — Lectura de la salida de yt-dlp (rutas y progreso)

## Objetivo
Que la app nunca pierda las rutas que imprime yt-dlp y que la barra de progreso
refleje la descarga real (la lista completa, no un archivo suelto).

## Problema observado
- yt-dlp en Windows imprime las rutas de archivo en la **página de códigos ANSI**
  (`Arcángel` → byte `0xE1`), así que esa línea no es UTF-8 válido.
- El lector usaba `BufReader::lines()`, que devuelve `Err` y **corta el bucle** al
  primer byte inválido: se descartaban todas las rutas capturadas hasta ese
  punto, y la app informaba "no se obtuvo ruta final" o "la lista no tenia
  elementos en el rango pedido" aunque los archivos estuvieran descargados.
- Además `--print` implica `--quiet`, que suprime la barra de progreso: la app
  marcaba 0 % hasta el final y saltaba por archivo en vez de por lista.

## Comportamiento
1. Leer stdout/stderr como bytes (`read_until(b'\n')`, nunca `lines()`).
2. Decodificar con `decode_output`: UTF-8 estricto y, si la línea no es UTF-8
   válido, mapear byte a byte como Windows-1252 (0x80–0x9F con sus caracteres
   reales, resto Latin-1).
3. Pedir progreso explícitamente con `--progress --newline` (necesario junto a
   `--print`).
4. Ignorar las líneas de progreso (`[download]`, `[#`) al recolectar rutas.
5. Emitir progreso global cuando se conoce el número de elementos esperados
   (`seleccionados`, rango `Desde-Hasta`, o 1 para un video suelto):
   `(terminados + % del archivo actual) / total * 100`.
   Si el total es desconocido (rango abierto, p. ej. `5-`), se emite el % del
   archivo actual.
6. Si una pasada no imprime rutas pero hay archivos multimedia nuevos en el
   destino desde el inicio de la ejecución, se devuelven esos archivos (con
   aviso en el registro) en vez de fallar.

## Fuera de alcance
- Cambiar el idioma/codepage de yt-dlp o forzar `PYTHONIOENCODING`.
- Progreso por fragmentos o estimación por tamaño total de la lista.
