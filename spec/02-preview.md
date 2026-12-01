# Spec 02 — Preview de enlace (miniatura y título)

## Objetivo
Mostrar, al pegar/blur de una URL, la miniatura y el título del recurso a
descargar, antes de iniciar la descarga.

## Alcance
- Backend (Rust): comando `preview(url)` que invoca yt-dlp en modo info
  (`--print title --print thumbnail`) y devuelve `{ title, thumbnail }`.
- Frontend: disparo automático en `blur` del input; muestra miniatura y
  título debajo del botón "Descargar".

## Comportamiento
1. Validar URL no vacía.
2. Resolver yt-dlp igual que en `download`.
3. Ejecutar `yt-dlp --no-playlist --js-runtimes node --print title --print thumbnail <url>`.
4. Parsear stdout: primera línea no vacía = título, segunda = URL de miniatura.
5. Devolver struct serializable `{ title, thumbnail }`. Si falta dato, error claro.
6. Frontend: en blur del input, si URL no vacía, llamar `preview`; mostrar
   spinner/estado y luego miniatura + título. Manejar error sin romper UI.
7. No bloquear descarga si preview falla.

## Fuera de alcance
- Cache de previews.
- Descarga de la miniatura a disco.
- Soporte de playlist.
"<rfl:parameter name="instructions">
Spec SDD para preview de enlace