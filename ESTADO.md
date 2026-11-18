# Estado del proyecto

> **Para la IA:** leer al inicio de cada sesión de este proyecto y actualizar al final.
> **Última actualización:** 2026-11-18

## Dónde estamos

- Versión: **0.7.1** (cliente de música con React + Vite + Tauri)
- Último cambio: movido a `apps/menta` desde `~/Documentos/VisualStudio/MusicApp`.
  Las claves de API se pegan en la app (panel *Claves de API*) y ya no van
  dentro del instalador. Preparado como repositorio git para subir a GitHub.
  Icono nuevo original (`icon-source.svg`) en lugar de la foto de Pinterest.
  README reescrito como documentación de portafolio, contrastado con el código.
- ¿Funciona? Sí: `npm run lint` y `npm run build` pasan.

## Próxima acción

1. Crear el repositorio vacío en GitHub y hacer el primer `git push`.
2. Recompilar el instalador (`npm run tauri build`): el `.deb` de `instalador/`
   es antiguo, **lleva las claves dentro** (no publicarlo nunca) y aún trae el
   icono viejo en la ventana. Los iconos del escritorio y la barra ya se
   instalaron en `~/.local/share/icons` (reiniciar Cinnamon para verlos).
3. (Opcional) Mover `~/.rustup` y `~/.cargo` (1,7 GB) a `toolchains/` para liberar el home.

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
