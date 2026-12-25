# Estado del proyecto

> **Para la IA:** leer al inicio de cada sesión de este proyecto y actualizar al final.
> **Última actualización:** 2026-12-25

## Dónde estamos

- **Rama `nativa`:** reescritura en Rust según `PLAN.md`. Hechos el sonido,
  la terminal (aprobada) y la ventana «Hierbabuena» con la estética de la 0.7.1
  repasada con su código (instalada, pendiente del visto bueno), y la isla con
  letras. El silencio inicial de cada archivo se mide y retrasa la letra;
  después sigue Last.fm.
  La rama y la etiqueta `v0.7.1` están solo en local, sin subir.

Lo que sigue describe la versión web (rama `main`):

- Versión: **0.7.1**, publicada en <https://github.com/adrianalvarezhermoza-mint/menta-reproductor-musica> (público).
- Último cambio: claves de API desde la app (botón de llave junto a
  Personalizar), icono de calavera de Openclipart (dominio público), README de
  portafolio con capturas, barra lateral que cabe en ventanas bajas.
- ¿Funciona? Sí: lint y build pasan; reproducción, letras, CyberMint, VHS y
  NTS Channels comprobados en la app; panel de claves comprobado en la web.

## Próxima acción

1. Instalar el `.deb` nuevo de `instalador/` y pegar las claves en el panel de la llave.
2. Para publicar cambios: `git add -A && git commit -m "…" && git push`.
3. (Opcional) Probar si la ventana sin transparencia consume menos al reproducir
   (Xorg sube a ~32 % mientras suena).
4. (Opcional) Mover `~/.rustup` y `~/.cargo` (1,7 GB) a `toolchains/`.

## Decisiones tomadas

- Claves de API en `localStorage` de cada usuario; `.env.local` solo se lee en
  `npm run dev` (Vite elimina esa rama al compilar).
- `instalador/`, `*.deb` y `*.AppImage` fuera de git.

## Bugs conocidos

- [ ] Sin tests automáticos.
- [ ] La opción `rare` (umbral de 150 000 oyentes) de `tagRadio` no la usa
      ninguna sección: es código sin uso, decidir si se activa o se borra.

## No tocar

- `src/lib/apiKeys.js`: la condición `import.meta.env.DEV` es lo que evita que
  las claves acaben en el build.
