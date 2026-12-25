# Plan de Menta nativa

Menta pasa de aplicación web (React + Tauri) a programa nativo en Rust. Este es el
plan vigente; `plan_nuevo.md` queda como cuaderno de ideas.

**Estado:** pasos 1 y 2 de 7 hechos (2026-12-24), en la rama `nativa`. La terminal
espera el visto bueno antes de seguir.
La última versión web es la etiqueta `v0.7.1`.

## Objetivo

Descubrir música poco conocida gastando lo mínimo, sin ningún navegador dentro.

| | Menta 0.7.1 | Meta | Terminal, medido |
|---|---|---|---|
| RAM | ~470 MB en reposo | < 120 MB sonando (terminal) | 98 MB (Menta 12 + mpv 86) |
| CPU al reproducir | 50-65 % de un núcleo | < 5 % de un núcleo | 2,5 % |

Medición: 25 s de una canción de Audius, compilación optimizada, sin salida de
sonido (`--sin-sonido`). La RAM es la residente (RSS).

## Qué hace y qué no

- Propone canciones completas de catálogos independientes y las reproduce.
- Reproduce también la música local de `~/Música`.
- No reproduce Deezer, SoundCloud ni YouTube. Para una canción comercial concreta,
  abre la búsqueda en el navegador del sistema.
- No tiene cuentas ni servidor: ♥, historial y claves se quedan en el equipo.

## Dónde se usa

| | Escritorio ASCII | Sway |
|---|---|---|
| `menta` (terminal) | Sí | Sí |
| `menta-gtk` (ventana) | No | Sí |

## Servicios

| Servicio | Para qué | Clave | Paso |
|---|---|---|---|
| Audius | Canciones de artistas independientes | No | 1 (hecho) |
| Last.fm | Géneros y artistas afines | Gratuita, del usuario | 3 |
| Internet Archive | Sellos independientes (*netlabels*) | No | 4 |
| Radio Browser | Estaciones en directo | No | 4 |
| Jamendo | Música Creative Commons | Gratuita, uso no comercial | 4 |
| LRCLIB | Letras | No | 6 |

## Arquitectura

```
 Last.fm ──► géneros y artistas afines
                     │
     Audius · Internet Archive · Jamendo
                     │
     filtros ──► puntuación ──► cola ──► mpv
     └──────────── menta-core ─────────────┘
                 │                 │
         menta (terminal)   menta-gtk (ventana)
```

| Pieza | Elección | Motivo |
|---|---|---|
| `crates/menta-core` | Librería: servicios, filtros, cola, datos | Un solo motor para las dos interfaces |
| `crates/menta` | Terminal, con `ratatui` | Escritorio ASCII y Sway |
| `crates/menta-gtk` | Ventana GTK4 (paso 5) | Sway |
| Audio | Un proceso `mpv`, por un socket heredado | Ligero; si Menta se cierra, `mpv` también |
| Red | `ureq` y pocos hilos | Sin motor asíncrono: menos memoria |
| Datos | SQLite (`rusqlite`) | ♥ e historial compartidos |

La terminal usa solo los símbolos de la letra de la consola (Lat15-Fixed16: sin ♥
ni ♪, por eso `<3`) y los 16 colores de la paleta activa. Una prueba lo vigila.

Reglas de consumo: nada de sondeos (los hilos duermen hasta que pasa algo),
redibujar solo con cambios y búfer de `mpv` limitado a 4 MB.

## Filtros

**Se descarta:** menos de 90 s o más de 15 min; IA (marcada por el servicio o
declarada en el nombre del artista); remixes, covers, karaokes, *bootlegs* y
*mashups*; lo que no suena entero; 1 000 reproducciones o más (ajustable).

**Puntúa a favor:** pocas reproducciones, algún ♥ o *repost* y etiqueta del género
pedido. Máximo una canción por artista.

**Aprendido con datos reales:** en Audius abundan canciones con más ♥ que
reproducciones, señal de votos inflados. Esos ♥ no puntúan.

**También se descarta** lo ya escuchado (10 s o más) y lo que tiene ♥.

**Falta:** descartar los artistas conocidos (paso 3), y decidir
qué hacer cuando los ♥ casi igualan a las reproducciones.

## Pasos

- [x] **1. Sonido.** `menta GÉNERO` busca en Audius, filtra y reproduce.
- [x] **2. Terminal.** Búsqueda, Botón del Caos, cola, ♥, historial y música local.
      *Pendiente del visto bueno.*
- [ ] **3. Cerebro.** Last.fm: tus géneros, artistas afines y Cápsula Anónima.
- [ ] **4. Más fuentes.** Internet Archive, Radio Browser y Jamendo.
- [ ] **5. Ventana.** GTK4, midiendo su RAM desde el primer día.
- [ ] **6. Extras.** Letras, temas y el resto de secciones.
- [ ] **7. Limpieza y 1.0.** Borrar la parte web y reescribir el README.

Un paso está terminado cuando sus pruebas pasan, `clippy` no avisa de nada y la
medición de RAM y CPU sigue dentro de la meta.

## Por decidir

- **Condiciones de uso** de cada servicio: revisarlas antes de publicar la 1.0.

## Probarlo

Requisitos: Rust y `mpv`.

```sh
cargo test --workspace
cargo build --release
install -m755 target/release/menta ~/.local/bin/menta
menta                  # o: menta vaporwave
```
