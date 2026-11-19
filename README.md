<p align="center">
  <img src="src-tauri/icons/128x128.png" alt="Icono de Menta" width="96" height="96">
</p>

# Menta: reproductor de música para descubrir artistas nuevos

**Menta** es un cliente de música de escritorio pensado para **descubrir música
nueva**, no para repetir la que ya escuchas. Las plataformas comerciales tienden
a recomendar lo popular o lo que ya conoces; Menta parte de unos pocos artistas
que eliges (o de tu historial público de Last.fm) y construye listas que
**excluyen a propósito** tus artistas favoritos y las canciones que ya
reprodujiste o guardaste. No necesita ninguna cuenta de pago: solo dos claves
de API gratuitas.

El proyecto está hecho con **React 19 + Vite + Tailwind CSS 4** para la
interfaz, y **Tauri 2 (Rust)** para empaquetarla como app nativa de Linux
(instalador `.deb`), que se ejecuta sobre `webkit2gtk`. Los datos vienen de
cuatro servicios públicos: **Last.fm** decide qué recomendar, **Deezer** aporta
metadatos y carátulas, **YouTube** reproduce el audio completo y **LRCLIB**
proporciona las letras. Todo el estado del usuario y la caché viven en el
propio equipo (`localStorage`): no hay servidor propio ni base de datos remota.

<p align="center">
  <img src="docs/capturas/inicio-letras.png" alt="Inicio de Menta con el reproductor de YouTube y la letra sincronizada" width="900">
</p>

| NTS Channels: mezclas de horas encadenadas | TERMINAL SUDO CYBERMINT |
|---|---|
| ![Estaciones de NTS Channels con Mint Lights sonando](docs/capturas/nts-channels.png) | ![Panel CyberMint con el reproductor de vídeo](docs/capturas/cybermint.png) |

*Capturas de la app de escritorio en Linux Mint, tomadas mientras reproducía.*

---

## Índice

1. [Arquitectura del sistema](#arquitectura-del-sistema)
2. [Decisiones de ingeniería y optimización](#decisiones-de-ingeniería-y-optimización)
3. [Algoritmos de descubrimiento musical](#algoritmos-de-descubrimiento-musical)
4. [Otras funciones](#otras-funciones)
5. [Instalación y compilación](#instalación-y-compilación)
6. [Estructura del repositorio](#estructura-del-repositorio)
7. [Limitaciones conocidas](#limitaciones-conocidas)
8. [Autoría y metodología de desarrollo](#autoría-y-metodología-de-desarrollo)

---

## Arquitectura del sistema

```
┌───────────────────────────────────────────────────────────────────────────┐
│  Contenedor nativo: Tauri 2 (Rust) · webkit2gtk en Linux                  │
│  src-tauri/src/lib.rs — ventana sin bordes y transparente; en la versión  │
│  compilada sirve la interfaz desde http://localhost:41237                 │
│                                                                           │
│  ┌─────────────────────────────────────────────────────────────────────┐  │
│  │  Interfaz: React 19 + Tailwind 4   (src/components, src/hooks)      │  │
│  │   Inicio · Buscar · Biblioteca · Letras · Reproductor · Ajustes     │  │
│  └───────────────┬───────────────────────────────────┬─────────────────┘  │
│                  │                                   │                    │
│  ┌───────────────▼───────────────────┐   ┌───────────▼────────────────┐   │
│  │  Lógica de dominio (src/lib)      │   │  Persistencia local        │   │
│  │  recommendations.js  algoritmos   │◄─►│  storage.js → localStorage │   │
│  │  lastfm.js deezer.js youtube.js   │   │  · caché con caducidad     │   │
│  │  lyrics.js  queue.js (límites)    │   │  · gustos, historial, ♥    │   │
│  │  apiKeys.js (claves del usuario)  │   │  · claves de API, tema     │   │
│  └──┬──────────┬──────────┬───────┬──┘   └────────────────────────────┘   │
└─────┼──────────┼──────────┼───────┼───────────────────────────────────────┘
      │ HTTPS    │ JSONP    │ HTTPS │ HTTPS + iframe
      ▼          ▼          ▼       ▼
 ┌─────────┐ ┌─────────┐ ┌────────┐ ┌──────────────────────────────┐
 │ Last.fm │ │ Deezer  │ │ LRCLIB │ │ YouTube                      │
 │ sugiere │ │ datos y │ │ letras │ │ Data API v3: buscar el vídeo │
 │ música  │ │carátulas│ │        │ │ IFrame Player: reproducir    │
 └─────────┘ └─────────┘ └────────┘ └──────────────────────────────┘
```

**Flujo de una recomendación:**

1. [`recommendations.js`](src/lib/recommendations.js) construye un **perfil de
   gustos** con tus artistas y, si lo indicas, tu usuario de Last.fm (artistas
   más escuchados y reproducciones recientes).
2. Con Last.fm genera **candidatos** `{título, artista}` según el algoritmo de
   cada sección.
3. Cada candidato se localiza en **Deezer** para obtener la carátula, el álbum
   y un identificador estable. Se descartan las canciones repetidas, las que ya
   conoces y las versiones karaoke. Deezer no envía cabeceras CORS, así que se
   consulta mediante JSONP.
4. Al pulsar *play*, [`youtube.js`](src/lib/youtube.js) busca el vídeo oficial
   y el reproductor insertado de YouTube lo hace sonar completo.
5. Cada paso pasa por [`storage.js`](src/lib/storage.js), que guarda la
   respuesta con su caducidad propia.

---

## Decisiones de ingeniería y optimización

### 1. Gestión de cuotas y latencia: caché con caducidad diferenciada

La YouTube Data API concede **10 000 unidades al día** y cada búsqueda cuesta
**100**, es decir, unas **100 búsquedas diarias**. Last.fm pide no superar unas
5 peticiones por segundo, y Deezer permite 50 cada 5 segundos. Sin caché, una
sola carga de la pantalla de inicio podría agotar la cuota de YouTube en pocos
días de uso.

La solución es la función `cached(key, ttl, fn)` de
[`src/lib/storage.js`](src/lib/storage.js). Guarda cada respuesta en
`localStorage` junto con su fecha de caducidad, y si varias partes de la
interfaz piden lo mismo a la vez, **comparten una sola petición**. La caducidad
depende de lo rápido que cambia cada dato:

| Dato | Clave de caché | Caducidad | Motivo |
|---|---|---|---|
| ID de vídeo de YouTube por canción | `yt:*` | **90 días** | Es lo más caro (100 unidades). El vídeo oficial casi nunca cambia. |
| Mezclas largas de NTS Channels | `yt:mix:*` | 7 días | Se renuevan cada semana sin gastar cuota a diario. |
| Búsqueda de una canción en Deezer | `dz:find:*` | **30 días** | Las carátulas y los IDs de Deezer son estables. |
| Álbum de Deezer | `dz:album:*` | 7 días | — |
| Letras de LRCLIB | `lyrics:*` | 30 días | — |
| Artistas similares, éxitos, oyentes y etiquetas (Last.fm) | `lfm:*` | **7 días** | Cambian despacio. |
| Canciones más escuchadas de una etiqueta (Last.fm) | `lfm:tag:*` | 2 días | Varía más: se refresca antes. |
| Perfil de gustos y listas de Inicio | `profile`, `section:*` | **6 horas** | Así hay selecciones nuevas varias veces al día. |

Otras medidas para controlar la cuota y la latencia:

- **No se guardan los resultados vacíos** (el parámetro `shouldStore`). Un
  fallo puntual no se queda en caché durante 90 días.
- **Colas con límite de velocidad** ([`src/lib/queue.js`](src/lib/queue.js)):
  Last.fm admite 4 peticiones a la vez con 220 ms entre ellas, y Deezer 4 a la
  vez con 120 ms. Si Last.fm responde con el código de límite superado (29),
  espera y reintenta hasta 2 veces.
- **Tiempos de espera máximos**: 15 s para Last.fm y 10 s para Deezer, para
  que las listas no se queden "cargando" para siempre.
- **Contador de cuota visible**
  ([`src/lib/usage.js`](src/lib/usage.js),
  [`UsageMeter.jsx`](src/components/home/UsageMeter.jsx)): registra cuántas
  unidades consume la app (100 por búsqueda y 1 por consulta de detalles) y
  sabe que la cuota se reinicia a medianoche, hora del Pacífico.
- El **botón Refrescar** solo borra `section:*` y `profile`: vuelve a elegir al
  azar, pero reutiliza las respuestas de Last.fm y Deezer ya guardadas.

### 2. Tolerancia a fallos

Toda la reproducción depende de YouTube. **Deezer nunca reproduce audio**: solo
aporta metadatos y carátulas. Esto es lo que ocurre ante cada fallo:

**Reproducción** ([`src/hooks/usePlayback.js`](src/hooks/usePlayback.js)):

1. Si la canción ya tiene un ID de vídeo guardado, se reproduce sin gastar
   cuota.
2. Si no, se buscan hasta 6 vídeos y se ordenan por puntuación: primero el
   canal oficial "Artista - Topic", después "official audio", y se penalizan
   los directos, covers, remixes, karaokes y similares.
3. Si un vídeo no se puede insertar, se prueba el **siguiente candidato** de la
   lista.
4. Si la canción no está en YouTube, avisa y **salta a la siguiente**. Después
   de 5 saltos seguidos se detiene, para no recorrer la cola entera en vano.
5. Si **falta la clave o se agotó la cuota**, se detiene de inmediato con un
   aviso claro (error *fatal*). Seguir intentándolo solo produciría más
   errores.

**Recomendaciones:**

- **Sin clave de Last.fm** → la app arranca en **modo demostración**, con datos
  de ejemplo de [`src/data/mockRecommendations.js`](src/data/mockRecommendations.js).
- **Una canción que no está en Deezer** → en las secciones underground (Cápsula
  Anónima, CyberMint y NTS Channels) se conserva como canción "solo YouTube",
  sin carátula. En el resto de secciones se descarta.
- **NTS Channels sin clave de YouTube** (o si no encuentra al menos 3 mezclas)
  → la estación pasa a una **radio de canciones por etiquetas de Last.fm**.
- **Cápsula Anónima con pocos resultados** → si hay menos de 6 artistas por
  debajo de 250 000 oyentes, el umbral sube a 1 000 000.
- **Mix de Ánimo sin historial** → elige el ánimo según la hora del día.
- **Cualquier error de una sección** solo afecta a esa fila: cada sección se
  genera y se guarda en caché por separado.

**Interfaz:**

- **Sin carátula** → se muestra un degradado con una nota musical
  ([`CoverArt.jsx`](src/components/ui/CoverArt.jsx)).
- **Letras** ([`LyricsPanel.jsx`](src/components/lyrics/LyricsPanel.jsx)):
  se prefiere la versión sincronizada, que resalta la línea actual y permite
  saltar a ella con un clic. Si no existe, se muestra el texto completo sin
  sincronizar; si la pista es instrumental, se indica; y si no hay letra, un
  mensaje lo explica.

### 3. Optimización gráfica en Linux

- **Sin `backdrop-filter`.** El efecto de cristal esmerilado obliga a la GPU a
  recomponer todo lo que hay detrás del panel en cada fotograma de
  desplazamiento o animación. En una GPU integrada con `webkit2gtk` eso se nota.
  Los paneles (clase `.glass` en [`src/index.css`](src/index.css)) usan **solo
  opacidad**, con un coste prácticamente nulo. Además, Linux no permite
  desenfocar el escritorio que hay detrás de una ventana transparente.
- **Interfaz servida desde `http://localhost:41237` y no desde `tauri://`.** El
  reproductor insertado de YouTube exige un origen HTTP con cabecera `Referer`
  y rechaza los esquemas personalizados (error 153). Por eso
  [`src-tauri/src/lib.rs`](src-tauri/src/lib.rs) usa `tauri-plugin-localhost`
  **solo en la versión compilada**, y
  [`capabilities/default.json`](src-tauri/capabilities/default.json) concede
  permisos a ese origen.
- **Un único iframe de YouTube** para toda la sesión: cambiar de canción no
  crea otro reproductor, y el script de YouTube se descarga la primera vez que
  suena algo.
- **Carátulas responsivas**: con `srcset`, la imagen de 500 px solo se descarga
  en pantallas de alta densidad.
- **Binario optimizado**: `lto = true` y `codegen-units = 1` en
  [`Cargo.toml`](src-tauri/Cargo.toml).

### 4. Claves de API fuera del código y del instalador

[`src/lib/apiKeys.js`](src/lib/apiKeys.js) lee las claves del panel **Claves de
API**, que las guarda en el `localStorage` de cada usuario. El archivo
`.env.local` solo se usa en desarrollo: la rama que lo lee depende de
`import.meta.env.DEV`, y **Vite la elimina al compilar**. Así ninguna clave
termina en el repositorio, en `dist/` ni en el `.deb`.

---

## Algoritmos de descubrimiento musical

Todos están en [`src/lib/recommendations.js`](src/lib/recommendations.js). Tienen
en común que:

- los candidatos se **barajan** y se **intercalan** entre fuentes, para que dos
  cargas no den la misma lista;
- se excluyen los artistas del perfil y las canciones que ya reprodujiste o
  marcaste con ♥;
- se filtra el ruido: se descartan las etiquetas que no son géneros (*seen
  live*, *favorites*, nacionalidades, décadas…) y las versiones karaoke.

**Perfil de gustos:** los 3 primeros artistas son los *favoritos*. Los
**géneros** son las 3 etiquetas de Last.fm más frecuentes entre tus 6 primeros
artistas, ponderadas por el orden de cada artista y el peso de cada etiqueta.

| Sección (id interno) | Algoritmo |
|---|---|
| **Frecuencia de Afinidad** (`affinity`) | `artist.getSimilar` de tus 3 favoritos, quitando los que ya conoces. Toma los más parecidos de cada uno, los intercala y elige una canción al azar entre los 5 éxitos de cada artista. |
| **Onda Estática**, descubrimientos por género (`genre`) | `tag.getTopTracks` de tus 3 géneros, desde una página al azar entre la 1 y la 3, excluyendo a tus artistas. |
| **Cápsula Anónima**, joyas ocultas (`hidden`) | Toma los similares **desde la posición 9** (los menos obvios), consulta sus oyentes en Last.fm y se queda con los de **menos de 250 000**, de menor a mayor. Si salen menos de 6, sube el umbral a 1 000 000. |
| **Mix de Ánimo Dinámico** (`mood`) | Puntúa 6 ánimos (enérgico, alegre, chill, melancólico, soñador y romántico) según las etiquetas de lo último que escuchaste. Sin historial, usa la hora: de 22 a 7 h *chill*, de 7 a 12 h *alegre*, de 12 a 19 h *enérgico* y de 19 a 22 h *soñador*. Después recorre páginas al azar entre la 2 y la 6 de la etiqueta de ese ánimo, evitando la primera, que es la más comercial. |
| **VCR Chronos // VHS Vintage** (`vhs`) | City pop y vaporwave a partir de **artistas canónicos** y sus similares, porque esas etiquetas de Last.fm están mezcladas con K-pop. Se completa con las etiquetas *retrowave*, *outrun*, *future funk* e *italo disco*. |
| **TERMINAL SUDO CYBERMINT** (`cybermint`, botón *Salir de la rutina*) | Synth-disco, nu-disco y french touch: artistas semilla (Daft Punk, Giorgio Moroder, Todd Terje…) y sus similares, más las etiquetas *nu disco*, *space disco*, *filter house* y *cosmic disco*. |
| **Botón del Caos** | Genera al instante una tanda nueva de **Cápsula Anónima** (el mismo algoritmo de menos de 250 000 oyentes), sin caché, y la reproduce. |
| **NTS Channels** (4 estaciones) | Busca en YouTube mezclas de 2 a 5 horas (comprobando la duración con la API) y las encadena: al terminar un vídeo, carga el siguiente en el mismo iframe. Si no hay clave o no encuentra mezclas, usa la radio por etiquetas (`tagRadio`). |

Las secciones de Inicio se guardan 6 horas. **Ver más** genera una tanda nueva
sin caché que excluye las canciones que ya están en pantalla.

---

## Otras funciones

- **Buscar**: resultados mientras escribes (canciones y álbumes de Deezer).
- **Biblioteca**: las canciones con ♥ se guardan en `localStorage` (unos 300
  bytes cada una) y se pueden filtrar y ordenar.
- **Personalizar**: temas *Claro Menta*, *Oscuro Premium* y *Neón Medio*; el
  botón *Sorpresa* genera una paleta aleatoria que respeta el tipo de tema; y
  un interruptor de transparencia.
- **Mini-reproductor de YouTube** de 208×200 px, porque las condiciones de
  YouTube exigen que sea visible y mida al menos 200×200. El botón del ojo lo
  oculta, pero eso va contra esas condiciones y queda bajo tu responsabilidad.
- **Arte ASCII**: los diseños de `ascii/*.txt` y de `src/components/*/ascii-*.txt`
  como texto plano. `node ascii/calaveras.mjs` los imprime en la terminal en
  color.

---

## Instalación y compilación

### Requisitos

- Node.js 20.19 o superior (o 22.12 o superior) y npm.
- Una **clave de Last.fm** gratuita: <https://www.last.fm/api/account/create>
  (el nombre y la descripción pueden ser cualquiera, y el callback puede quedar
  vacío).
- Una **clave de la YouTube Data API v3** gratuita: en
  <https://console.cloud.google.com> crea un proyecto, activa *YouTube Data API
  v3* y crea una *Clave de API* en *Credenciales*. Se recomienda restringirla a
  la YouTube Data API v3 y a los sitios `http://127.0.0.1:5173/*` y
  `http://localhost:41237/*`.

### Versión web (desarrollo)

```bash
npm install
npm run dev          # http://127.0.0.1:5173
```

Pega las claves en **Claves de API** (abajo, en la barra lateral) y elige al
menos 3 artistas. Sin la clave de Last.fm, la app arranca en modo demostración.

**Atajo para desarrollo:** copia [`.env.example`](.env.example) a `.env.local`
y rellena `VITE_LASTFM_API_KEY` y `VITE_YOUTUBE_API_KEY`. Ese archivo solo se
lee con `npm run dev`, está en `.gitignore` y no se incluye al compilar.

Otros comandos: `npm run build` (compila la interfaz en `dist/`) y
`npm run lint` (análisis estático con oxlint).

### App de escritorio (Tauri) en Linux Mint / Ubuntu

Dependencias del sistema (se instalan una sola vez):

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev
```

Además necesitas Rust 1.90 o superior (con `rustup`). Después:

```bash
npm run tauri dev     # app de escritorio con recarga en caliente
npm run tauri build   # genera el instalador en src-tauri/target/release/bundle/
```

El `.deb` está probado: se instala con `sudo apt install ./Menta_*.deb`.
`tauri.conf.json` también pide un `.AppImage`, pero ese formato todavía no se
ha generado ni probado.

La ventana no tiene decoraciones del sistema: se mueve arrastrando la barra
superior (doble clic para maximizar) y se redimensiona desde los bordes. En la
app instalada, las claves se pegan una vez en **Claves de API**.

**Iconos:** todos salen de [`icon-source.svg`](icon-source.svg) con
`npx tauri icon icon-source.svg`. La calavera es *Amud skull* de **liftarn**,
publicada en [Openclipart](https://openclipart.org) en dominio público y calcada
de [una ilustración de José-Manuel Benito](https://commons.wikimedia.org/wiki/File:Amud_skull.png),
también en dominio público.

---

## Estructura del repositorio

```
menta/
├── src/
│   ├── App.jsx, main.jsx, index.css
│   ├── components/
│   │   ├── home/      Inicio, filas, NTS Channels, CyberMint, onboarding
│   │   ├── player/    PlayerBar, VideoDock (iframe de YouTube)
│   │   ├── lyrics/    LyricsPanel
│   │   ├── search/    SearchView
│   │   ├── library/   LibraryView
│   │   ├── album/     AlbumPanel, AlbumCard
│   │   ├── layout/    Sidebar, TitleBar, ApiKeysPanel, AppearancePanel
│   │   ├── ui/        CoverArt, TrackRow, Icons…
│   │   └── ascii/     AsciiArt, Fastfetch
│   ├── hooks/         usePlayback, useRecommendations, useTaste…
│   ├── lib/           recommendations, lastfm, deezer, youtube, lyrics,
│   │                  storage, queue, usage, apiKeys, themes…
│   └── data/          mockRecommendations (modo demostración)
├── src-tauri/
│   ├── src/lib.rs     ventana y servidor localhost:41237
│   ├── capabilities/  permisos de la ventana
│   ├── icons/
│   └── tauri.conf.json, Cargo.toml
├── ascii/             arte ASCII y script para la terminal
├── icon-source.svg    fuente vectorial del icono (calavera de Openclipart)
└── .env.example
```

---

## Limitaciones conocidas

- **No hay pruebas automáticas.** La validación se hace a mano en Linux Mint
  (web y `.deb`).
- **Sin respaldo de audio cuando falla YouTube**: si falta la clave o se agota
  la cuota, la reproducción se detiene hasta el día siguiente (o hasta que
  pongas otra clave).
- La cuota de YouTube es por clave: cada usuario debe usar la suya.
- Todos los datos viven en el `localStorage` de cada equipo: no se sincronizan
  entre dispositivos.
- No se ha generado ni probado el `.AppImage`; solo el `.deb`.
- **Consumo al reproducir**: mientras suena música, el proceso de WebKit usa en
  torno al 50-65 % de un núcleo (medido en un portátil con 4 núcleos y GPU
  integrada). Ocultar el vídeo con el botón del ojo no lo reduce, porque el
  reproductor de YouTube sigue funcionando por dentro. En reposo, la app usa
  menos del 1 % de CPU y unos 470 MB de RAM.
- Solo se ha probado en Linux. Tauri también compila para Windows y macOS,
  pero no está verificado.

---

## Autoría y metodología de desarrollo

**Autor:** Adrian Alvarez Hermoza. Código publicado bajo la [licencia MIT](LICENSE).

El **diseño de producto** (qué problema resuelve y qué secciones tiene), la
**arquitectura de integración** de las cuatro APIs, las **reglas de caché**,
los **criterios de los algoritmos de filtrado** (umbrales de oyentes,
exclusiones y fuentes de cada sección) y las **pruebas en Linux Mint** fueron
dirigidos y validados por el autor.

Para acelerar la implementación de componentes se usaron **herramientas de
asistencia por IA**, siempre bajo supervisión técnica: cada cambio se revisó,
se probó en la app y se ajustó según el comportamiento observado.
