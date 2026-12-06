# docs

Sitio de documentación con MkDocs Material, publicado en https://docs.l2m.juferoga.pro/.

| Ruta | Qué es |
| --- | --- |
| `mkdocs.yml` | Navegación, tema y extensiones |
| `contenido/` | Páginas, diagramas, assets y `progreso/progreso.json` |
| `hooks/` | Hook que genera el grafo de enlaces |
| `overrides/` | Plantillas propias de Material |

```bash
make docs-serve
make docs-build
```

El build queda en `site/`, en la raíz. Documentación: [sitio de documentación](https://docs.l2m.juferoga.pro/sitio-docs/).
