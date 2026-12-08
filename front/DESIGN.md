# Legacy2Modern · Diseño

Guía del lenguaje visual y de interacción del front. Explica qué se decidió y por qué, para que las pantallas nuevas se sientan parte de la misma herramienta.

## Dirección: Monolito

Blanco y negro, esquinas rectas, etiquetas en mono y bordes negros de 1 a 2 px. El color se reserva para estados: éxito, advertencia, error y resaltado de código. La herramienta debe sentirse como un instrumento de ingeniería: sobria y precisa, sin adornos.

Principios:

- **El contenido manda.** El código, los reportes y los números son lo protagonista. La interfaz se aparta.
- **Una sola voz.** Todo en español, con verbos claros y sin jerga técnica hacia el usuario final.
- **Nada sin explicar.** Cada línea migrada se puede rastrear hasta su origen. La interfaz refleja esa trazabilidad.
- **No enseñar con la UI.** Nada de pistas tipo "Ctrl + Enter para migrar". Eso irá en la documentación y en el video tutorial.

## Marca

`mg-brand` (`src/app/shared/brand.ts`): isotipo de tres líneas que pasan de enredadas a ordenadas, más "Legacy2Modern" en IBM Plex Sans 600 de 18 px.

- El isotipo ocupa exactamente la misma posición en landing, login y app: **x = gutter, y = 20 px** (56 px en escritorio, 20 px en móvil). Cualquier barra nueva debe respetarlo: `min-height: var(--mg-bar)` y `padding: 0 var(--mg-gutter)`.
- Por debajo de 560 px, y con el menú contraído, se recorta al isotipo (24 px).
- Tiene `view-transition-name: brand`, así que viaja sin saltos entre pantallas.

### Favicon

`public/favicon.svg` es el estático: círculo negro con las tres líneas. En ejecución, `core/favicon.ts` lo dibuja en un canvas de 64 px y lo anima:

| Estado | Qué se ve |
|---|---|
| `idle` | Las líneas pasan de enredadas a ordenadas en un ciclo de 6 s |
| `busy` | Anillo azul girando mientras corre una migración |
| `done` | Insignia verde |
| `failed` | Insignia roja |

La insignia se borra al volver a la pestaña, o a los 5 s si la pestaña ya está visible.

### Vista previa del enlace y SEO

Los bots de vista previa (WhatsApp, LinkedIn, Slack, Teams) no ejecutan JS, así que todo va fijo en `src/index.html`: `description`, Open Graph (`og:*`, `es_CO`), `twitter:card=summary_large_image`, `canonical` y `apple-touch-icon`.

- **`public/og-image.png`** (1200 × 630): fondo `#0e0e0e`, isotipo y "Legacy2Modern" arriba, el titular del hero ("Código legado, migrado línea por línea.") en Plex Sans 600, una línea de apoyo en `#d6dbe0` y, bajo un divisor `#262c32`, el dominio y los lenguajes en JetBrains Mono `#8b949e`. El isotipo grande va en `#5b636b`.
- **`public/apple-touch-icon.png`** (180 × 180): el isotipo de `mg-brand` en blanco sobre negro, sin círculo (iOS redondea las esquinas).
- **Fuente:** los SVG de `og/` son la fuente; `og/render.sh` los pasa a PNG en Docker (Ubuntu 24.04 con Plex y JetBrains Mono del sistema, `rsvg-convert` y `pngquant`). Si cambian, se editan los SVG y se vuelve a correr el script.
- **Títulos:** las rutas llevan solo el nombre de la página (`title: 'Migrar'`) y `core/page-title.ts` (`TitleStrategy`) arma "Migrar · Legacy2Modern"; la landing queda como "Legacy2Modern". La misma estrategia actualiza el `canonical` con la ruta actual.
- **`public/robots.txt`:** permite todo. No hay sitemap: las únicas páginas públicas son la landing y privacidad, y la landing enlaza a privacidad.

## Color

Definido en `src/styles.scss` sobre el tema M3 de Angular Material.

### Superficie y texto

| Token | Valor | Uso |
|---|---|---|
| `primary` | `#0e0e0e` | Botones sólidos, selección, bordes fuertes |
| `on-primary` | `#ffffff` | Texto sobre negro |
| `background` | `#f5f5f2` | Fondo de la app |
| `surface` | `#ffffff` | Paneles y tablas |
| `on-surface` | `#17191b` | Texto principal |
| `on-surface-variant` | `#5b636b` | Texto secundario y etiquetas |
| `outline-variant` | `#d9dde0` | Divisores suaves |

### Estados

| Token | Valor | Uso |
|---|---|---|
| `--mg-success` | `#2f6b4f` | Completada, conectada |
| `tertiary` | `#8a5a12` | Severidad advertencia de los pendientes por revisar |
| `error` | `#a4332b` | Fallida, sin conexión, severidad error y bloqueante (esta en negrita) |
| Punto de la API | `#3fb37f` / `#d3a64b` / `#e5534b` | En línea / degradada / caída, sobre fondo negro |

### Código (`--mg-code-*`)

El editor siempre es oscuro, también dentro de la app clara.

| Token | Valor |
|---|---|
| `bg` / `line` / `border` | `#14171a` / `#1a1f24` / `#262c32` |
| `text` / `muted` / `accent` | `#d6dbe0` / `#8b949e` / `#6ea8dc` |
| `keyword` / `string` / `number` | `#8db4d9` / `#d3b97e` / `#c9a0dc` |
| `type` / `function` / `invalid` | `#9ccba6` / `#bfd9f0` / `#f28b82` |
| `selection` / `flash` | `#24384c` / `#1e2a36` |

## Tipografía

| Rol | Fuente | Detalle |
|---|---|---|
| Interfaz | IBM Plex Sans 400/500/600 | Toda la UI |
| Mono | JetBrains Mono 400/500 (`--mg-mono`) | Código, ids, etiquetas, cifras técnicas |
| `h1` de página | 600 32px/1.05, tracking −0.035em | Una por pantalla |
| Titular de landing | 600, `clamp(44px, 6.4vw, 84px)`, tracking −0.04em | Solo en el hero |
| `.eyebrow` | Mono 12 px en mayúsculas, color atenuado | Encima de cada título ("Migración", "Registro", "Catálogo · motor X") |

Las fuentes se cargan con `@fontsource` desde `angular.json`. No dependen de Google Fonts.

## Forma, espacio y layout

- **Esquinas:** 0 a 4 px. Los botones y los toggles usan 2 px. El campo de Material usa `corner-extra-small: 0px`; tiene que ir con unidad, porque Material lo usa dentro de un `calc()` y un `0` sin unidad rompe el padding de todos los campos con borde.
- **Bordes:** 1 px negro para enmarcar bloques (tablas, formulario de Migrar, catálogo) y 1 px `outline-variant` para divisores internos.
- **Sombras:** casi ninguna. El modal lleva una sombra desplazada plana (`8px 8px 0`), al estilo de un recorte.
- **`--mg-gutter`:** `clamp(20px, 4vw, 56px)`, el margen lateral de todas las barras.
- **`--mg-bar`:** 64 px, la altura de todas las barras superiores.
- **Contenido de la app:** `padding: 32px clamp(20px, 3vw, 48px) 48px`.

### Breakpoints

| Ancho | Qué pasa |
|---|---|
| ≤ 960 px | El workbench apila entrada y salida |
| ≤ 900 px | El menú lateral pasa a barra superior con solo íconos |
| < 600 px | La navegación baja a una barra inferior de 56 px con ícono y etiqueta; arriba quedan la marca, la ayuda y el botón de cuenta, que abre un menú con nombre, rol, estado de la API y Cerrar sesión |
| ≤ 720 px | La landing oculta los enlaces de sección; queda el logo e Ingresar |
| ≤ 560 px | El logo se recorta al isotipo |

## Movimiento

- **Transiciones de vista** (`withViewTransitions` en `app.config.ts`): solo entre "escenas" (landing ↔ login ↔ app). El panel negro (`view-transition-name: backdrop`) se transforma de hero a panel de login y de ahí a menú lateral, en 650 ms. Entre pantallas internas no hay transición, porque se siente lento al trabajar.
- **Scroll:** suave hacia las anclas de la landing.
- **Menú lateral:** se contrae al instante. Animar el ancho estiraba y aplastaba el contenido.
- **`prefers-reduced-motion`:** apaga las transiciones de vista, el scroll suave, el parpadeo del punto de la API y deja el shader en un cuadro fijo.

### Shader

`mg-shader-backdrop` (`shared/shader-backdrop.ts`): campo de líneas WebGL que pasan de enredadas (izquierda) a ordenadas (derecha). Es la misma idea del isotipo, en grande.

| Dónde | Cuadros | Opacidad |
|---|---|---|
| Landing (hero) y login | ~30 fps (`frameMs` 33) | 100 % |
| Menú lateral | ~12 fps (`frameMs` 80) | 60 % |

- DPR limitado a 1.5.
- Todas las instancias comparten el mismo reloj (`ORIGIN`), así que el patrón no salta al cambiar de pantalla.
- El navegador lo pausa solo en pestañas de fondo.

## Estructura de la app

### Landing (`/`)

- **Hero** a pantalla completa con el shader.
- **Barra fija:** transparente sobre el hero y negra sólida al bajar. Ingresar siempre queda a mano; con sesión activa (la landing consulta `/api/me` sin bloquear el render), Ingresar y el botón principal pasan a "Ir al panel".
- **Secciones:** Cómo funciona (`#como`), Lenguajes (`#lenguajes`), Trazabilidad (`#traza`). Estas anclas son estables porque la documentación futura va a enlazarlas.
- **Trazabilidad en vivo:** `#traza` muestra un workbench de solo lectura (COBOL trazado a la izquierda, Java generado a la derecha; apilados bajo 960 px) con datos fijos de `pages/landing/trace-demo.ts`, sin llamar a la API. Fuente, salida y reporte son la salida real del motor para ese párrafo (seis reglas y un pendiente bloqueante `COBOL-GOTO`, que explica que el flujo sigue de largo sin el salto); si el motor cambia de formato, se regeneran. Las líneas no se editan a mano: el `GO TO` queda como TODO, igual que en una migración real. Los dos editores usan `wrap` para que las líneas largas se lean completas sin scroll horizontal. Cuando el editor entra en pantalla se fija el popover de la línea 10; la cabecera invita a pasar el cursor, o a tocar en pantallas táctiles (`hover: none`). "Ver en el catálogo" lleva a `/reglas?regla=ID`, que pasa por Ingresar con `?volver=` y regresa a la regla.
- **Autor** (`#autor`): bloque negro antes del pie con nombre, perfil y enlaces externos (portafolio, LinkedIn, GitHub). El pie repite el crédito.
- **Anclas:** usan `routerLink="/" fragment="…"` con `anchorScrolling` activado. Un `href="#…"` normal no sirve, porque el router lo toma como navegación y sube al inicio.

### Ingresar (`/ingresar`)

- **Panel izquierdo** negro con el shader y una frase. Es el mismo panel del hero, transformado.
- **A la derecha:** un enlace negro de 400 px, "Entrar con Google", que apunta a `/oauth2/start?rd=<volver>`. El login lo hace oauth2-proxy antes de cargar la SPA; el front no carga scripts de Google.
- **`?volver=`:** devuelve al usuario a donde iba. Solo se acepta si empieza por `/` y no por `//`; si no, va a `/migrar` (un auditor termina en Historial). Con sesión activa, `/ingresar` no se muestra: `guestGuard` lleva a `volver` o al inicio del rol. Va codificado con `encodeURIComponent` en `rd`.
- **Perfiles de desarrollo:** solo en `ng serve`. Debajo del botón aparecen tres perfiles, uno por rol (ver Datos simulados en desarrollo). En producción ese bloque no existe.

### Privacidad (`/privacidad`)

- Pública, sin guard, fuera del shell. Barra negra con el logo e Ingresar, contenido blanco hasta 1040 px y el mismo pie de la landing, que la enlaza.
- **Control** con borde negro de 2 px: estado de la medición en este navegador (etiqueta mono verde si está activa, gris si no) y el interruptor "No medirme", un `checkbox` con `role="switch"` cuadrado, negro al activarse. Si Do Not Track, Global Privacy Control o el build de desarrollo ya apagan la medición, lo dice y deja guardar la preferencia igual.
- **Canales** en la cuadrícula de bordes compartidos de la landing: uso del producto (GoatCounter) y salud técnica (telemetría propia). Debajo, lo que nunca se mide.

### App (shell)

**Menú lateral negro con el shader:**

| Zona | Qué tiene |
|---|---|
| Arriba | Logo y botón de contraer, en la misma columna que el de salir |
| Centro | Navegación: Migrar, Historial, Reglas, Métricas y, para administradores, Usuarios (`manage_accounts`) |
| Abajo | Solo la cuenta: avatar, nombre, rol y salir |

- **Cuenta:** el nombre es `displayName` o, si no viene, el correo. El avatar lleva las iniciales del nombre o, en su defecto, de la parte local del correo (`laura.mendez@…` → LM). El rol va con su etiqueta en español.
- **Salir:** navegación completa a `/oauth2/sign_out?rd=/`.

- **Contraído:** riel de 72 px con todo centrado y tooltips. La preferencia se guarda en `localStorage` (`mg.sidebar.collapsed`).
- **Activo:** el ítem lleva un velo blanco translúcido y una barra blanca a la izquierda. Los velos son translúcidos para que el shader se vea por debajo.
- **Estado de la API:** un punto sobre la esquina del avatar.
  - Verde si está en línea, ámbar si está degradada y rojo si está caída. Ámbar y rojo parpadean.
  - El tooltip dice solo el estado.
  - Al hacer clic se abre **Estado del sistema**: API, base de datos, caché, workers, la hora de la última verificación y el botón "Verificar ahora".
  - Los datos vienen de `core/system-status.ts`, que consulta `/health` cada 15 s.

### Patrón de página interna

```
EYEBROW
Título                                [filtros]  [acción]
┌──────────────────────────────────────────────────────┐
│ bloque con borde negro de 1 px                       │
└──────────────────────────────────────────────────────┘
```

| Pantalla | Composición |
|---|---|
| **Migrar** | Formulario en franja: origen → destino, archivo y, al final a la derecha, el botón **Migrar** (ver Franja de configuración). Debajo el workbench de entrada/salida con barra de estado, y después el reporte con "Descargar reporte" (Markdown) en su cabecera. Un `.zip` soltado en el editor o en cualquier parte de la página no se pega como texto: se lleva a Migrar proyecto con el zip cargado, el mismo origen y destino, y el modal para nombrarlo (ver Nombrar el proyecto). |
| **Historial** | Toggles de estado y tabla con paginador en español (10/20/50). Administrador y Auditor ven además el selector "Mías \| Todas", que pide la lista con `scope=all` y vuelve a la primera página. Si las filas traen `owner`, aparece la columna Dueño después del Id; sin ese campo, la columna no se muestra. La paginación va contra la API (`limit` y `offset`, con el total en `X-Total-Count`); si la API no envía el encabezado, se pagina y ordena en el cliente sobre las últimas 200. Con paginación de servidor las cabeceras de la tabla no ordenan, porque la API solo ordena por recencia, y cambiar el filtro vuelve a la primera página. Fecha compacta ("4 de dic · 23:11"); la caché va en la columna de tiempo ("16 ms · caché"). |
| **Reglas** | Lista y detalle. El índice tiene buscador y mide lo mismo que el detalle; la lista hace scroll por dentro. El detalle muestra descripción, selector de destino y ejemplo en el workbench. Los pendientes posibles van abajo en una cuadrícula. |
| **Nuevo proyecto** (`/migrar/proyecto`) | Selector Archivo \| Proyecto en la cabecera. Franja origen → destino, nombre del proyecto y **Migrar proyecto**, deshabilitado hasta que haya un `.zip` o un ejemplo. Al terminar, la barra de estado ofrece "Descargar zip" junto a "Ver proyecto →". Zona para soltar el `.zip` o un ejemplo del menú (usa `sampleId`), con su árbol y visor de solo lectura. Al soltar o elegir un `.zip` válido se abre el modal para nombrarlo (ver Nombrar el proyecto). El menú separa "Ejemplos propios" de "Repos públicos (fijados por commit)": las entradas con `origen` muestran `repo@commit` corto, licencia y archivos · líneas, y al elegirlas el encabezado enlaza al commit y aclara que es código de terceros. |
| **Proyectos** (`/historial/proyectos`) | El mismo patrón de Historial con selector Archivos \| Proyectos y, para Administrador y Auditor, "Míos \| Todos" con la misma columna Dueño. El id se muestra sin el prefijo de fecha para que la tabla quepa; el id completo queda en el `title`. |
| **Detalle de proyecto** | Cifras en cuadrícula y pestañas Archivos (árbol y visor, con la entrada marcada), Reporte (por archivo y pendientes del proyecto), Dependencias (grafo), Ignorados y Eventos. En la cabecera, "Migrar a" (select nativo con los destinos distintos del actual y un botón negro, dentro de un marco de 1 px) y el botón para descargar el zip. "Migrar a" crea un proyecto nuevo con los mismos archivos (`POST /api/projects/{id}/remigrate`, con `Idempotency-Key` y el `scope` de la vista) y navega a su detalle; solo lo ven Administrador y Migrador. Mientras el proyecto está en cola o en curso, una barra de estado oscura con barra de progreso, igual a la de Migrar proyecto, muestra el estado, los archivos y origen → destino. "Volver" regresa a la pantalla de origen (Migrar proyecto o Proyectos) con el historial del navegador; si se entró directo por la URL, va a `/historial/proyectos`. Si el proyecto trae `owner`, la franja de datos dice "dueño …". |
| **Métricas** | Franja de cifras con bordes compartidos y celdas del mismo alto (una fila por grupo, tres columnas bajo 1100 px y dos bajo 600 px) y paneles de gráficas Plotly. Administrador y Migrador ven además "Servicios en Grafana" (`core/observability.ts`, `GRAFANA_URL`, con `observability.dev.ts` para el Grafana local; si está vacío no aparece), que abre el tablero de la plataforma en otra pestaña. Las fechas de las gráficas van en español sobre un eje de categorías. |
| **Detalle** (`/historial/:id`) | Eyebrow con el id y origen → destino como título. Franja de datos con borde negro (estado, archivo, dueño si viene `owner`, fecha, tiempo, caché, motor, trace). Workbench con fuente trazada a la izquierda y resultado con copiar y descargar; la barra de estado muestra el estado y el tiempo de cada fase. Debajo, el reporte y los eventos en bloques con borde suave. |

### Usuarios (`/admin/usuarios`)

Solo para `admin` (`adminGuard`; los demás vuelven a su inicio). Mismo patrón que Historial:

```
ADMINISTRACIÓN
Usuarios                         [buscar por correo o nombre]  [Recargar]
┌──────────────────────────────────────────────────────────────────────┐
│ 7 USUARIOS                                                           │
│ Usuario                    Rol                 Alta       Último ingreso │
│ Laura Méndez [TÚ]          [Administrador ▾]   6 de oct   5 de dic   │
│ Equipo de plataforma [FIJO][Administrador ▾]   …                     │
│                                        Por página 20   1–7 de 7  ‹ › │
└──────────────────────────────────────────────────────────────────────┘
```

- **Búsqueda:** caja con borde negro de 1 px y 2 px de esquina. Espera 300 ms antes de pedir `q` y vuelve a la primera página.
- **Lista:** `GET /api/users?limit=&offset=&q=`, con el total en `X-Total-Count`. La columna Usuario muestra `displayName` (o el correo) y debajo el correo en mono.
- **Marcas:** etiquetas mono en mayúsculas con borde negro: "tú" en la fila propia y "fijo" en el administrador fijado por configuración (`pinned: true`), cuyo selector queda deshabilitado.
- **Rol:** `select` nativo por fila. El cambio es optimista: la fila muestra el rol nuevo, queda atenuada y deshabilitada mientras se guarda (`PUT /api/users/{email}/role`, con el correo codificado) y vuelve al rol anterior si la API lo rechaza. El error sale arriba de la tabla.

### Franja de configuración

Migrar y Migrar proyecto comparten la franja (`.setup` en `pages/migrate/migrate.scss`): origen → destino → salida de DISPLAY → nombre y, en la última celda a la derecha, la acción principal (`.run-cell`, botón negro sólido). Así la acción queda junto a lo que configura, y la cabecera solo lleva el selector Archivo | Proyecto y Ejemplos. Las celdas no llevan texto debajo: la ayuda de un campo es un botón (i) junto a la etiqueta (`mg-field-help`), con tooltip al pasar o enfocar y un panel que se abre al tocarlo y se cierra con Esc o clic fuera; el texto queda oculto en el DOM para el `aria-describedby` del campo.

- **Deshabilitado sin entrada:** Migrar exige código que no sea solo espacios; Migrar proyecto, un `.zip` o un ejemplo. Mod+Enter sigue enviando desde el editor y, si falta el código, muestra el error de validación.
- **≤ 960 px:** la franja se apila y el botón ocupa todo el ancho al final.

### Nombrar el proyecto

`ProjectNameDialog` (`shared/project-name-dialog.ts`, con `openProjectNameDialog()`) se abre al soltar o elegir un `.zip` válido en Migrar proyecto, y también cuando el zip llega desde Migrar. Usa el mismo marco que Estado del sistema (`mg-dialog`: borde negro y sombra plana desplazada): eyebrow "Nuevo proyecto", título "Nombra el proyecto", el zip con su peso en mono y un campo con borde negro de 1 px.

- **Prellenado** con el nombre del zip sin extensión, saneado igual que el API (`defaultProjectName()` en `core/validation.ts`: espacios y símbolos pasan a guion, máximo 60). Así lo propuesto siempre es válido.
- **Mismas reglas que la franja:** `maxlength` 60 y `validateProjectName()`; si no cumple, el error sale debajo en rojo y "Usar este nombre" se deshabilita. Vacío es válido y equivale al nombre por defecto.
- **Aceptar** fija el nombre en la franja; **Cancelar** (o Escape) deja el zip cargado y el nombre vacío, y el placeholder de la franja muestra el que pondrá el API.
- **El campo de la franja se queda:** sigue siendo la forma de nombrar un ejemplo (que no pasa por el modal) y de corregir el nombre después sin volver a soltar el zip. El modal solo pide el nombre en el momento en que el usuario lo tiene en la cabeza.
- **Desde Migrar:** `PendingZip` (`core/pending-zip.ts`) guarda el zip, el origen y el destino mientras se navega a `/migrar/proyecto`, que los toma una sola vez. Migrar escucha `drop` en fase de captura para que CodeMirror no pegue el zip como texto; reconoce el zip por la extensión o por el tipo MIME. Los demás archivos siguen el comportamiento normal del editor.

### Workbench

Clases globales en `styles.scss`: `.workbench`, `.pane`, `.pane-head`, `.lang`, `.file-name`, `.meta`, `.tools`, `.tool`. Son dos paneles oscuros lado a lado con cabecera mono (lenguaje en `--mg-code-accent`). Se usan en Migrar y en Reglas, y cualquier vista de código nueva debe reutilizarlas.

### Trazabilidad en el código

`shared/trace.ts` arma un índice línea → reglas y pendientes a partir de `report.rulesApplied[].lines` y `report.warnings[].line`, que son líneas del código fuente. `shared/editor-trace.ts` lo lleva a CodeMirror y `mg-code-editor` lo recibe por la entrada `trace`. Se usa en Detalle, Migrar y la demo de la landing.

- **Marca:** las líneas trazadas llevan una barra de 2 px en el número de línea. Azul (`accent`) si solo hay reglas, ámbar o rojo si hay un pendiente de severidad advertencia o error, roja de 4 px si es bloqueante, gris si solo hay una nota informativa. Al pasar el puntero, la línea toma el fondo `flash`.
- **Popover:** al pasar el puntero por el código de una línea trazada aparece anclado bajo su primer carácter. Cabecera mono ("LÍNEA 27 · 1 REGLA"), y por cada regla su id, el conteo (×n) y el título, con "Ver en el catálogo ↗", que abre `/reglas?regla=ID` en otra pestaña. Los pendientes van con su severidad en color ("LÍNEA 14 · 2 REGLAS · 1 PENDIENTE"). Fondo `--mg-code-line`, borde de 1 px, 2 px de esquina, una franja superior del color de la línea y la misma sombra plana desplazada del modal.
- **Fijado:** un clic o toque en la línea, o los botones de línea del reporte, fijan el popover con un botón para cerrarlo (también se cierra con Escape). Desde el reporte, la página se desplaza hasta el editor si no está a la vista, y una región `aria-live` lee el mismo contenido.
- **Movimiento:** entra con una aparición de 120 ms que se apaga con `prefers-reduced-motion`.
- **Solo origen:** el contrato no trae un mapa de líneas de salida, así que el resultado no se marca. Si la API llega a incluirlo, se agrega con el mismo índice.
- **Estado vacío:** la instrucción no va como placeholder dentro del editor (parecía código, se cortaba y desaparecía al escribir). Con la entrada vacía, el panel muestra encima del editor un estado vacío centrado en mono atenuado ("Pega tu programa COBOL o carga un ejemplo.") con dos botones del tema de código: **Pegar**, que lee el portapapeles (si el navegador no deja, avisa y pone el foco en el editor), y **Cargar ejemplo**, que abre el mismo menú de Ejemplos. Fuera de sus botones no intercepta clics, así que se puede hacer clic y escribir directamente.
- **Migrar:** el editor de entrada usa el mismo popover cuando termina la migración, mientras el código sea el que se envió. Al editarlo, las marcas desaparecen porque las líneas ya no corresponden.
- **Catálogo:** Reglas acepta `?regla=ID` para abrir una regla directamente y la deja visible en el índice.

## Componentes compartidos

| Componente | Archivo | Para qué |
|---|---|---|
| `mg-brand` | `shared/brand.ts` | Logo con enlace |
| `mg-shader-backdrop` | `shared/shader-backdrop.ts` | Fondo animado (`frameMs`) |
| `mg-code-editor` | `shared/code-editor.ts` | CodeMirror 6 con tema `--mg-code-*`, resaltado de línea, modo solo lectura, trazabilidad opcional (`trace`) y ajuste de línea opcional (`wrap`, apagado por defecto; Migrar no lo usa) |
| `mg-report-panel` | `shared/report-panel.ts` | Cifras en cuadrícula `dl` y dos pestañas: Reporte (reglas aplicadas con líneas clicables) y Pendientes por revisar. Abre en Pendientes cuando hay alguno |
| `reportMarkdown` | `shared/report-markdown.ts` | Reporte de una migración en Markdown: datos, pendientes (línea, código, severidad, mensaje) y reglas aplicadas |
| `injectProjectDownload` | `shared/project-download.ts` | Descarga del zip de un proyecto con su estado (`downloading`, `error`). La usan Migrar proyecto y Detalle de proyecto |
| `app-plot` | `shared/plot.ts` | Envoltura de Plotly |
| `StatusDialog` | `shell/status-dialog.ts` | Modal de estado del sistema |
| `mg-mode-switch` | `shared/mode-switch.ts` | Selector segmentado con enlaces (Archivo \| Proyecto) |
| `mg-drop-zone` | `shared/drop-zone.ts` | Zona para soltar o elegir un `.zip` |
| `ProjectNameDialog` | `shared/project-name-dialog.ts` | Modal para nombrar el proyecto al cargar un `.zip` |
| `mg-file-tree` / `mg-file-browser` | `shared/file-tree.ts`, `shared/file-browser.ts` | Árbol de carpetas plegable y visor de código con el mismo alto |
| `mg-dependency-graph` | `shared/dependency-graph.ts` | Grafo en SVG propio, sin librerías. Va por columnas: `layoutGraph` calcula niveles y posiciones con funciones puras. La entrada va en negro y `copy` se dibuja punteado. Las aristas que saltan columnas pasan por arriba. |

Material se usa para tabla, paginador, toggles, menú, tooltips, diálogo y pestañas, siempre con los overrides monocromos de `styles.scss`. Para selects simples se prefieren los nativos, porque son más bajos y más sobrios que `mat-select`.

## Lenguaje

- Todo lo que ve el usuario va en español. Los estados de la API se traducen con `statusLabel()` y las fases con `phaseLabel()` (`core/models.ts`):

| API | UI |
|---|---|
| `queued` | En cola |
| `running` | En curso |
| `done` | Completada |
| `failed` | Fallida |
| `warning` | Advertencia |
| `error` | Error |
| `blocking` | Bloqueante |

- **Pendientes por revisar**, no "advertencias": así se llaman los `warnings` del reporte en toda la interfaz (pestaña del reporte, detalle de proyecto, catálogo, popover). Donde no cabe (cabeceras de tabla, cifras y métricas) se usa "Pendientes". Cada pendiente sigue mostrando su severidad (Bloqueante, Error, Advertencia, Info). Los nombres de la API y de los modelos (`warnings`) no cambian.
- **Pendientes bloqueantes:** los que cambian el flujo de control (severidad `blocking`). Van primero en las listas y, si hay alguno, el reporte (`mg-report-panel`, pestañas Reporte y Pendientes), el detalle de proyecto y el Markdown abren con el aviso `.blocking-note` (borde de 2 px y texto en `error`): "La migración tiene N pendientes bloqueantes: el código generado no se comporta igual al original." En Historial y Proyectos, la columna Pendientes agrega "· N bloqueantes" en rojo con esa frase como `title`, y ordena primero las migraciones con bloqueantes. Los reportes guardados antes del motor 3.0.9 no traen `blocking` y se ven como antes.
- Fechas con `es-CO` (`shared/format.ts`): `formatDate` para detalle y `formatShortDate` para tablas.
- El paginador está traducido con `core/paginator-intl.ts`.
- Los mensajes son cortos y concretos: "Listo para migrar", "No se pudo migrar", "Trabajo X · 16 ms · desde caché".
- Los errores de la API pasan por `describeError()` (`core/errors.ts`), que devuelve un mensaje en español y conserva los `details` del servidor. Identidad y roles: `409 last_admin` ("No puedes quitar el último administrador."), `409 admin_pinned` (administrador fijo por configuración), `403` (el rol no tiene permiso), `401` (la sesión terminó) y `404` con un texto propio para usuarios. Un 503 `busy` dice cuántos segundos esperar (`Retry-After`) y no se confunde con "API no disponible". Los rechazos de zip (`zip_*`) tienen cada uno su frase. La idempotencia de la creación (`409 idempotency_in_progress` y `422 idempotency_key_reused`) también tiene su frase; ambos salen como `conflict`.
- **Idempotencia al crear:** `POST /api/migrations` y `POST /api/projects` llevan `Idempotency-Key`. La página genera la llave (`newIdempotencyKey()` en `core/api.ts`, `crypto.randomUUID()` con respaldo a `getRandomValues` en contextos no seguros) una sola vez por envío y se la pasa a `api.create()` / `api.createProject()`. Si el API responde `409 idempotency_in_progress`, `Api` reintenta hasta 3 veces con espera creciente y la misma llave. Un clic nuevo en "Migrar" genera una llave nueva. "Migrar a" del detalle de proyecto hace lo mismo con `api.remigrateProject()`. Un `202` con `Idempotent-Replayed: true` se trata igual que uno normal.

## Accesibilidad

- Enlace "Saltar al contenido" en el shell.
- Foco visible: contorno blanco de 2 px sobre negro y azul `#8db4d9` en la landing.
- Navegación con `aria-current`. Los íconos sin texto llevan `aria-label` y tooltip.
- El estado de la API se anuncia en una región `role="status"` oculta visualmente.
- Movimiento reducido respetado en todas partes (ver Movimiento).

## Autenticación y roles

La autenticación la hace oauth2-proxy (Google) antes de que cargue la SPA. Cualquier cuenta de Google entra; el primer ingreso crea el usuario con el rol `migrador`. Un correo configurado en el backend es administrador fijo.

- **Fuente de verdad:** `GET /api/me` → `{ user, role, authenticated, displayName? }`. `Auth` (`core/auth.ts`) lo pide una vez, lo guarda en un signal y de ahí salen el guard, el perfil del menú y los permisos. No se guarda nada en `sessionStorage` ni hay vencimiento propio: la sesión es la del proxy.
- **Guards** (`core/auth-guard.ts`): `authGuard` exige `authenticated: true`; si no, manda a `/ingresar?volver=<ruta>`. `migrateGuard` saca a los auditores de Migrar. `adminGuard` protege `/admin/usuarios`.
- **401:** `core/session-interceptor.ts` borra la identidad cuando una llamada a la API responde 401 y vuelve a autenticar: en producción con `/oauth2/start?rd=<ruta actual>`, en desarrollo con `/ingresar?volver=<ruta actual>`.
- **Telemetría:** la ruta `/admin/usuarios` se reporta como `usuarios`. En las rutas de API el correo se reemplaza por `:email`.

| Rol | Etiqueta | Puede |
|---|---|---|
| `admin` | Administrador | Todo: migrar, ver todo (`scope=all`), Grafana y Usuarios |
| `migrador` | Migrador | Migrar y ver lo suyo, y Grafana |
| `auditor` | Auditor (solo lectura) | Ver todo (`scope=all`), sin Migrar ni Grafana. La API responde 403 a sus `POST`; ocultar Migrar es solo para la experiencia |

## Métricas y privacidad

Dos canales separados: GoatCounter para el uso del producto (vistas con rutas normalizadas y una lista cerrada de eventos, sin cookies, apagado con Do Not Track, Global Privacy Control, "No medirme" y siempre en desarrollo) y la telemetría propia hacia `/api/telemetry` para tiempos, vitals y errores agrupados por tipo. Eventos, normalización, privacidad y cómo verificar: [`docs/metricas.md`](docs/metricas.md).

## Datos simulados en desarrollo

`src/mock/` tiene un respaldo para los endpoints de proyectos y de identidad. Solo entra en las configuraciones `development` y `mock` de `angular.json`, porque `fileReplacements` cambia `core/dev-interceptors.ts` por `mock/dev-interceptors.ts`. Ese archivo es el único punto de cambio: aporta los interceptores y `devIdentity` (el selector de perfiles del login y cómo olvidarlo al salir). En producción `devIdentity.login` es `null` y no queda nada demo en el bundle; se comprueba buscando "Laura Méndez" y "demo.local" en `dist/`.

- **Proyectos** (`project-mock.ts`): siempre intenta primero la API real y responde por su cuenta solo si la ruta no existe (404 sin `not_found`). Después de la primera respuesta real se apaga por el resto de la sesión.
- **Identidad** (`identity-mock.ts`, `dev-identity.ts`, `dev-profiles.ts`): si `/api/me` no existe, responde `{ user: 'anonymous', role: 'migrador', authenticated: false }`. Cuando la respuesta (real o simulada) viene con `authenticated: false`, se reemplaza por el perfil elegido en el login (Laura Méndez, admin; Andrés Rojas, migrador; Carolina Pardo, auditor), guardado en `sessionStorage` (`mg.dev.identity`). Una sesión real con `authenticated: true` siempre gana.
- **Usuarios:** si `/api/users` no existe (404 o 403), responde con siete usuarios en memoria, entre ellos un administrador fijo. Simula `409 admin_pinned` y `409 last_admin` (al quitar el último administrador que no es fijo), `404` y `400`. Se reinicia al recargar la página.
- **Dueño:** con `scope=all`, a las filas que no traen `owner` les pone `anonymous`, que es el dueño real sin proxy.

## Despliegue

`Dockerfile` construye la SPA y la sirve con `nginx.conf`, que también hace de proxy de `/api` y `/health` hacia el servicio `api`.

- Solo confía en el `X-Forwarded-For` del proxy de entrada (`set_real_ip_from 172.28.20.2`) y le pasa a la API la IP real del cliente.
- Acepta cuerpos de hasta 6 MiB en `/api/`, para los zips de proyecto.
- Reenvía `Remote-User` y `traceparent`.
- Los recursos con hash se cachean un año; `index.html` nunca. `og-image.png` y `apple-touch-icon.png` no llevan hash y se cachean un día.
- Caddy (`deploy/vm/Caddyfile`) sirve sin sesión `robots.txt`, `og-image.png` y `apple-touch-icon.png`, además de la landing y privacidad. Esas páginas y la imagen salen sin `X-Robots-Tag`; el resto conserva `noindex`.

## Código

- Sin comentarios. El código se explica con nombres claros.
- Componentes standalone, `OnPush`, signals y `httpResource`.
- SCSS plano por componente. Lo compartido va en `styles.scss`.
- Sin `<script>`, manejadores ni `<style>` en línea en `index.html`. Una librería que inserte `<style>` recibe el nonce de `CSP_NONCE`; un dominio externo nuevo entra primero a la CSP de `nginx.conf` y de los Caddyfile.
- Nombres cortos y consistentes con lo que ya existe.

## Pendiente

- Trazabilidad desde la salida: necesita que el motor entregue el mapa de líneas generadas a líneas de origen.
- Documentación completa de la solución y enlace "Documentación" en la landing.
- Enlace a `/privacidad` desde el menú de la cuenta en el shell.
