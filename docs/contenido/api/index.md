---
hide:
  - toc
---

# API (Swagger)

<p class="l2m-eyebrow">OpenAPI 3.1 · solo lectura</p>

Esta es la especificación que genera el propio API de Quarkus (`quarkus-smallrye-openapi`) a partir de sus rutas y anotaciones. Aquí se puede leer, pero los botones para enviar peticiones están apagados: el sitio es estático y no tiene un API detrás. La forma de cada JSON, los límites y los errores están explicados con más calma en el [contrato](../contrato.md).

!!! note "Para probarla en vivo"
    La app trae su propio Swagger UI en [l2m.juferoga.pro/api/docs](https://l2m.juferoga.pro/api/docs), detrás del mismo inicio de sesión que la interfaz. Allí "Try it out" envía peticiones reales con tu sesión y tu rol: un `auditor` puede leer todo, pero no crear migraciones.

[Descargar openapi.yaml](openapi.yaml){ .md-button }

<div class="l2m-swagger" data-spec="openapi.yaml">
<p>Swagger UI necesita JavaScript. Sin él, la especificación completa está en <a href="openapi.yaml">openapi.yaml</a>.</p>
</div>

## Cómo se regenera

El build del API escribe la especificación en `api/target/openapi/` (`quarkus.smallrye-openapi.store-schema-directory`). Después de cambiar una ruta o una anotación:

```bash
cd api && ./mvnw -q package -DskipTests
cp target/openapi/openapi.yaml ../docs/contenido/api/openapi.yaml
```
