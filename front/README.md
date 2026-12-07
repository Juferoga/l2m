# Legacy2Modern · front

Interfaz web de Legacy2Modern: migra programas COBOL y Delphi a Java, Node, Python, Go o Rust y muestra, línea por línea, qué regla produjo cada parte del resultado.

Diseño y desarrollo: [Juan Felipe Rodríguez Galindo](https://juferoga.pro/?view=visual).

Angular 22 (standalone, zoneless, signals, `httpResource`), Angular Material 3 y CodeMirror 6. El sistema visual está en [DESIGN.md](DESIGN.md) y la medición de uso en [docs/metricas.md](docs/metricas.md).

En producción corre en https://l2m.juferoga.pro. Cómo encaja con el API y el motor: [arquitectura](https://docs.l2m.juferoga.pro/arquitectura/) y [contrato](https://docs.l2m.juferoga.pro/contrato/).

## Scripts

Primero `npm ci`.

| Comando | Qué hace |
| --- | --- |
| `npm start` | Servidor de desarrollo en http://localhost:4200; `/api` y `/health` van a http://localhost:8080 (`proxy.conf.json`) |
| `npm test` | Pruebas unitarias con Vitest; no necesita backend |
| `npm run build` | Build de producción en `dist/front` |
| `npm run storybook` | Catálogo de componentes y fundamentos visuales |

En desarrollo, `/ingresar` ofrece perfiles de demostración (administrador, migrador, auditor) además del login con Google, y si el API todavía no expone identidad, usuarios o proyectos, `src/mock/` los simula en el navegador. Todo eso entra por `fileReplacements` de la configuración `development`, así que no llega al build de producción.

## Estructura

```
src/
  app/
    core/      cliente del API, autenticación y roles, errores, sondeo, telemetría, analítica
    shared/    editor de código, trazabilidad, reporte, grafo de dependencias, formato
    shell/     marco de la aplicación autenticada y diálogo de estado del sistema
    pages/     una carpeta por pantalla (landing, login, migrate, history, rules, metrics, users…)
  mock/        identidad y proyectos simulados para desarrollo
  stories/     fundamentos visuales para Storybook
  styles.scss  tema Material y tokens globales
docs/          documentación del front
```

## Rutas

| Ruta | Pantalla | Acceso |
| --- | --- | --- |
| `/` | Presentación del producto | Público |
| `/ingresar` | Login | Público |
| `/privacidad` | Qué se mide y cómo desactivarlo | Público |
| `/migrar` | Migración de un archivo con reporte y trazabilidad | Admin, migrador |
| `/migrar/proyecto` | Migración de un proyecto .zip | Admin, migrador |
| `/historial`, `/historial/:id` | Migraciones y su detalle | Autenticado |
| `/historial/proyectos`, `/historial/proyectos/:id` | Proyectos y su detalle | Autenticado |
| `/reglas` | Catálogo de reglas del motor | Autenticado |
| `/metricas` | Resumen de uso y rendimiento | Autenticado |
| `/admin/usuarios` | Roles de los usuarios | Admin |

En producción Caddy sirve sin sesión las tres rutas públicas y los archivos que cargan (bundles con hash, fuentes y favicons); cualquier otra ruta pasa antes por el login de Google ([Autenticación](../docs/contenido/autenticacion.md)).
