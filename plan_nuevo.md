# Plan nuevo: Menta nativa en Rust

> Documento de ideas. Todavía no se ha cambiado ni borrado nada del código actual.
> Última actualización: 2026-12-24

## Objetivo

Descubrir música poco conocida con los algoritmos de Menta, gastando lo mínimo:
**todo en Rust y ningún navegador dentro** (ni Tauri, ni WebKit, ni iframes).

| | Menta 0.7.1 | Meta |
|---|---|---|
| RAM | ~470 MB en reposo | menos de 120 MB sonando (terminal); la ventana, por medir |
| CPU al reproducir | 50-65 % de un núcleo | menos del 5 % de un núcleo |

La meta es realista: `mpv` sin vídeo, reproduciendo una canción de Audius en este
equipo, usó **84 MB de RAM y alrededor del 4 % de un núcleo** (medido durante 25 s,
arranque incluido y sin salida de sonido). Quedan unos 35 MB para Menta.

## Servicios

| Servicio | Para qué | Clave | Estado |
|---|---|---|---|
| **Last.fm** | Artistas similares y géneros (el «cerebro») | Gratuita | Ya se usa |
| **Audius** | Canciones completas de artistas independientes | No la pidió | Búsqueda y audio probados |
| **Internet Archive** | Sellos independientes (*netlabels*) | No la pidió | Búsqueda y lista de MP3 probadas |
| **Radio Browser** | Estaciones en directo | No la pidió | Búsqueda probada |
| **Jamendo** | Música Creative Commons | Gratuita, uso no comercial | Sin probar |
| **LRCLIB** | Letras | No | Ya se usa |

- **Fuera:** Deezer, SoundCloud y el reproductor de YouTube.
- **Canción comercial concreta:** botón que abre la búsqueda en YouTube o Bandcamp
  en el navegador del sistema. Menta no reproduce nada de ahí.
- Sin Deezer, la carátula, el álbum y la duración los da el servicio que tenga la canción.

## El cambio de idea

- **Antes:** Last.fm propone una canción → se busca en YouTube.
- **Ahora:** Last.fm da géneros y artistas afines → se buscan en catálogos
  independientes → se filtra → suena lo menos escuchado.

```
tus artistas ──► Last.fm ──► géneros y artistas afines
                                      │
              ┌───────────────┬───────┴───────┐
              ▼               ▼               ▼
           Audius      Internet Archive    Jamendo
              └───────────────┼───────────────┘
                              ▼
              filtros ──► puntuación ──► cola ──► mpv
```

## Filtros de calidad

Es la parte más importante: en las pruebas de Audius aparecieron buenas rarezas,
pero también remixes no oficiales y música de fondo para bares.

**Descartar:**
- canciones ya escuchadas o con ♥, y artistas que ya conoces;
- duración menor de 90 s o mayor de 15 min (las mezclas largas van aparte);
- `is_ai_generated` o `is_ai_labeled` (Audius trae esos campos);
- remixes, karaokes y covers;
- lo que no se puede reproducir entero (`is_streamable`, `is_stream_gated`).

**Puntuar a favor:**
- pocas reproducciones, pero con algún ♥ o *repost*: señal de que gustó a alguien;
- varias etiquetas en común con tus géneros;
- artista que también aparece entre los similares de Last.fm.

**Variedad:** máximo una canción por artista en cada lista.

Las reproducciones de cada servicio no son comparables: hay que ordenar dentro de
cada uno y después intercalar.

## Secciones

| Sección | Versión nueva |
|---|---|
| Cápsula Anónima | Lo menos reproducido de tus géneros. **La principal** |
| Botón del Caos | Una Cápsula nueva que suena al instante |
| Frecuencia de Afinidad | Artistas similares de Last.fm que existan en los catálogos |
| Onda Estática | Novedades de tus 3 géneros |
| VHS y CyberMint | Etiquetas: *vaporwave*, *future funk*, *nu disco*, *italo disco* |
| Mix de Ánimo | Los mismos ánimos, buscados como etiquetas |
| NTS Channels | Radios en directo de Radio Browser |

## Arquitectura

| Pieza | Propuesta | Sustituye a |
|---|---|---|
| Motor común | Una librería de Rust: servicios, filtros, cola y ♥ | `src/lib/` |
| Interfaz de terminal | `ratatui`, para el escritorio ASCII | React, Tailwind y WebKit |
| Interfaz de ventana | GTK4, para Sway | React, Tailwind y WebKit |
| Audio | `mpv --no-video`, un solo proceso controlado por socket | iframe de YouTube |
| Red | `ureq` con pocos hilos | `fetch` y JSONP |
| Datos | SQLite (`rusqlite`) | `localStorage` y su límite de ~5 MB |
| Teclas multimedia | `mpv-mpris`, para que funcione `playerctl` | — |

Para gastar poco:
- redibujar solo cuando algo cambia, no de forma continua;
- limitar el búfer de `mpv` (`--demuxer-max-bytes`);
- borrar la caché caducada al arrancar;
- no descargar carátulas al principio;
- compilar con `lto`, `codegen-units = 1`, `strip` y `panic = "abort"`.

### Dos interfaces, un solo motor

```
              ┌─► menta      (terminal, escritorio ASCII)
menta-core ───┤
              └─► menta-gtk  (ventana, Sway)
```

Son dos programas separados: el de terminal no carga nada de GTK. Comparten
los ♥, el historial y la caché, así que da igual cuál se abra.

### ¿Incrustar Amberol?

Es de código abierto y está hecho en Rust con GTK4, pero no conviene como base:

- **Memoria:** en este equipo usa ~340 MB mientras suena, casi el triple de la meta.
- **Solo reproduce archivos locales:** `src/audio/song.rs` exige una ruta en disco
  (`Unable to find file`). Habría que cambiar canciones, carátulas y forma de onda.
- **Licencia:** es GPL-3. Si Menta copia su código, el conjunto tendría que
  publicarse como GPL-3 en vez de MIT.

`mpv` ya reproduce archivos locales y direcciones web por igual. De Amberol se
toman ideas de diseño, sin copiar código.

## Qué se queda y qué sobra

**Se queda:**
- `LICENSE`, `README.md` (habrá que reescribirlo), `ESTADO.md`, `.gitignore`
- `ascii/*.txt` y los `ascii-*.txt` de `src/components/`
- `icon-source.svg`

**Se traduce a Rust y después se borra:**
- `src/lib/`: `recommendations.js`, `lastfm.js`, `lyrics.js`, `queue.js`,
  `taste.js`, `storage.js` y los colores de `themes.js`

**Sobra:**
- `src/lib/youtube.js`, `deezer.js` y `usage.js`
- `src/components/` (salvo el arte ASCII), `src/hooks/`, `src/data/`,
  `src/App.jsx`, `src/main.jsx` y `src/index.css`
- `src-tauri/`, `public/`, `index.html`, `package*.json`, `vite.config.js`,
  `.oxlintrc.json`, `.env.example`
- `ascii/calaveras.html`, `ascii/calaveras.mjs` y `docs/capturas/`

Antes de borrar: etiquetar la versión actual como `v0.7.1` para poder volver a ella.

## Pasos

1. **Sonido:** un programa que busca un género en Audius y lo reproduce con `mpv`.
2. **Cerebro:** géneros desde Last.fm, filtros y Cápsula Anónima.
3. **Terminal:** listas, cola, pausa, siguiente, ♥ y música local de `~/Música`.
4. **Más fuentes:** Internet Archive, Radio Browser y Jamendo.
5. **Ventana GTK4:** la misma Menta para Sway, midiendo su RAM desde el principio.
6. **Extras:** letras, temas y el resto de secciones.
7. **Limpieza:** borrar la parte web, reescribir el README y publicar la 1.0.

En cada paso: pruebas automáticas de los filtros y medición de RAM y CPU.

## Por decidir

- [x] ¿Terminal o ventana? Las dos: terminal para el escritorio ASCII y ventana para Sway.
- [ ] ¿Este repositorio (rama `nativa`) o uno nuevo? Propuesta: este, en una rama.
- [x] ¿Reproducir también la música local de `~/Música`? Sí.
- [ ] ¿Qué límite de reproducciones es «poco conocido» en Audius? Empezar con 1 000 y ajustar.
- [ ] Revisar las condiciones de uso de cada servicio antes de publicar.

## Ideas

_(Añade aquí lo que se te ocurra.)_
