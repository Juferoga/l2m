# Sitio de documentación

MkDocs con Material, desde `docs/`: la configuración en `docs/mkdocs.yml` y las páginas en `docs/contenido/`. Corre en Docker con `squidfunk/mkdocs-material`; no hace falta Python local.

```bash
make docs-serve   # contenedor l2m-docs en http://127.0.0.1:8000, recarga al guardar
make docs-build   # genera site/ con --strict
make docs-stop
```

`site/` está en `.gitignore`. Con `strict: true` cualquier enlace o ancla rota detiene la compilación.

## Piezas

| Pieza | Dónde |
| --- | --- |
| Navegación, tema, extensiones | `docs/mkdocs.yml` |
| Estilos, fuentes (IBM Plex Sans, JetBrains Mono, servidas localmente) y marca | `docs/contenido/assets/` |
| Portada y plantillas propias | `docs/contenido/index.md`, `docs/overrides/` |

## Diagramas

Los diagramas son draw.io: cada `.drawio` vive en `docs/contenido/diagramas/` (salvo `arquitectura-aws.drawio` y `arquitectura-gcp-gestionado.drawio`, en `docs/contenido/`) junto a su SVG exportado. Los flujos principales usan `flowAnimation=1`. Se insertan como imagen Markdown, así MkDocs valida la ruta y la animación CSS corre dentro de `<img>`. Cada SVG respeta `prefers-reduced-motion`. La excepción es el diagrama de secuencia de [Despliegue continuo](despliegue-continuo.md), un bloque `mermaid` que Material dibuja en el navegador.

Para regenerar uno:

```bash
/Applications/draw.io.app/Contents/MacOS/draw.io -x -f svg -e -b 10 \
  -o docs/contenido/diagramas/arquitectura-logica.svg docs/contenido/diagramas/arquitectura-logica.drawio
```

Después hay que volver a poner en el `<svg>` el `role="img"`, el `aria-label` y, en `<defs>`, `<style>@media (prefers-reduced-motion: reduce) {path {animation: none !important}}</style>`. El `width` y el `height` deben quedar en px, iguales al `viewBox`: con `100%` el visor no puede calcular el ajuste.

## Portada, visor y Swagger

| Pieza | Dónde | Qué hace |
| --- | --- | --- |
| Hook del grafo | `docs/hooks/grafo.py` (`hooks:` en `docs/mkdocs.yml`) | En cada build recorre las páginas, saca los enlaces internos del HTML ya renderizado y escribe `assets/graph.json` (nodos con sección y grado, aristas sin dirección). También marca cada `<img>` SVG que tenga un `.drawio` con el mismo nombre al lado: le agrega `data-drawio` (ruta relativa) y `data-drawio-publico` (URL en `site_url`) |
| Portada | `docs/contenido/index.md` con `template: home.html`, `docs/overrides/home.html`, `docs/contenido/assets/javascripts/landing.js` | Hero negro como el de la landing del front: el texto y los botones salen del Markdown (MkDocs valida sus enlaces) y detrás corre el mismo shader de líneas enredadas que se ordenan, en WebGL a ~30 fps, pausado fuera de pantalla y en un cuadro fijo con `prefers-reduced-motion`. Sin WebGL quedan líneas fijas en CSS. Debajo, una tarjeta por sección del `nav`. El grafo no se carga en la portada; `docs/hooks/grafo.py` sigue generando `assets/graph.json` |
| Comportamiento | `docs/contenido/assets/javascripts/l2m.js` | Se engancha a `document$` de Material, así funciona con la navegación instantánea. Carga `force-graph` solo si la página tiene un `.l2m-universo` (hoy ninguna) y Swagger UI solo en `api/` |
| Visor de diagramas | `l2m.js` y `l2m.css` | Clic en un diagrama abre un `<dialog>` a pantalla completa con el SVG en línea, así la animación sigue corriendo. Zoom con rueda, pellizco o `+`/`-`, arrastre para moverse, `0` o doble clic para ajustar. Botones para descargar el `.drawio` y abrirlo en `https://app.diagrams.net/?url=` con la URL publicada en Pages |
| Galería | `docs/contenido/diagramas/index.md` | Los tres diagramas en una página |
| Swagger | `docs/contenido/api/index.md`, `docs/contenido/api/openapi.yaml` | Swagger UI de solo lectura (`supportedSubmitMethods: []`) sobre la especificación que genera el API |

Claro y oscuro en los diagramas: los SVG de draw.io usan `light-dark()` con `color-scheme: light dark`. En el visor el SVG está en línea y el script le pone `color-scheme` según el selector del sitio. En la página, `l2m.css` le pone `color-scheme` al `<img>`; Chrome lo respeta, pero otros navegadores pueden seguir el tema del sistema dentro de un `<img>`.

Con `prefers-reduced-motion` el grafo se calcula antes de pintarse y aparece quieto, sin arrastre de nodos, y los SVG apagan su animación.

## Librerías locales

Todo se sirve desde `docs/contenido/assets/vendor/`, sin CDN. Se descargaron como tarball de npm con `curl` a un directorio temporal y se copiaron los archivos de distribución con su licencia; no se ejecutó ningún script del paquete.

| Librería | Versión | Origen | Archivos |
| --- | --- | --- | --- |
| force-graph (MIT) | 1.52.1 | `https://registry.npmjs.org/force-graph/-/force-graph-1.52.1.tgz` | `force-graph/force-graph.min.js`, `LICENSE` |
| swagger-ui-dist (Apache-2.0) | 5.36.0 | `https://registry.npmjs.org/swagger-ui-dist/-/swagger-ui-dist-5.36.0.tgz` | `swagger-ui/swagger-ui-bundle.js`, `swagger-ui.css`, `LICENSE`, `NOTICE`, `swagger-ui-bundle.js.LICENSE.txt` |

Para cambiar una versión se repite la descarga con el nuevo número y se actualiza esta tabla.

## Capturas

Las capturas de la portada, el visor y Swagger en claro y oscuro se toman con Chrome sin ventana manejado por el protocolo de DevTools desde un script de Node (`WebSocket` y `fetch` nativos, sin dependencias): abre cada página, cambia el tema con el selector de Material, abre el visor y guarda `Page.captureScreenshot`.
