# Recorrido guiado y medición de impacto

La primera vez que alguien entra a la app, un recorrido corto le señala dónde está cada cosa. El mismo módulo mide si el recorrido sirve: cuántos lo terminan, dónde lo dejan y si quienes lo vieron llegan a una migración exitosa más que quienes no.

## Cómo se comporta

El recorrido no debe estorbar a quien ya sabe usar la app, pero mientras está abierto es lo principal de la pantalla.

- Aparece una sola vez por usuario. Se cierra con Esc o con "Saltar" en cualquier paso.
- Un velo translúcido desenfoca la página y deja nítido solo el elemento del paso, con un margen de 12 px; en la bienvenida, que no tiene ancla, desenfoca todo. El hueco sigue al elemento al hacer scroll o cambiar el tamaño de la ventana. Los clics sobre el velo no hacen nada: no saltan el recorrido ni llegan a la página.
- El popover también es translúcido, con su propio desenfoque y borde, y el texto conserva contraste AA. Con `prefers-reduced-transparency` o en navegadores sin `backdrop-filter`, el velo pasa a un tinte sólido semitransparente y el popover a fondo opaco.
- Es un diálogo modal: `role="dialog"` con `aria-modal="true"`, el foco queda atrapado en el popover mientras está abierto y vuelve a donde estaba al cerrarlo. Respeta `prefers-reduced-motion`.
- No arranca solo mientras el usuario escribe en un campo; abierto a mano desde el botón de ayuda, toma el foco.
- Arranca solo si el usuario está en su pantalla de inicio (Migrar, o Historial para el auditor), nunca lo empezó (o lo vio en una versión anterior), no hay una migración en curso ni un diálogo abierto, y pasaron unos 600 ms desde que la página quedó lista.
- En pantallas de 900 px o menos no arranca solo.
- Se repite desde el botón de ayuda del pie del sidebar ("Ver recorrido").

Pasos de la versión 1, anclados con `data-tour` a los elementos reales. Con la barra lateral colapsada, los textos nombran el icono ("el icono de Historial").

| Rol | Pasos |
| --- | --- |
| `migrador`, `admin` | Bienvenida, archivo o proyecto, Ejemplos, origen y destino, Migrar, Historial, botón de ayuda |
| `auditor` | Bienvenida, Historial, Reglas, Métricas, botón de ayuda |

El paso de Ejemplos ofrece "Cargar un ejemplo" cuando hay ejemplos publicados; carga el primero disponible para que el usuario llegue a una migración exitosa sin traer su propio código. El de Migrar avisa que el botón se activa cuando hay código y que también sirve Ctrl/⌘+Enter.

## Qué se guarda

Dos capas separadas, en tablas de la misma base ([V11](#compatibilidad-con-producción)):

| Capa | Tabla | Tiene correo | Para qué |
| --- | --- | --- | --- |
| Estado | `user_journey` | Sí | Saber si a este usuario ya se le mostró, para no repetirlo: estado (`started`, `completed`, `skipped`), paso más alto, versión y fechas |
| Eventos | `journey_event` | No | El embudo: paso, acción, rol, versión y hora |

Con "No medirme", Do Not Track o Global Privacy Control el front manda solo los eventos que cambian el estado y con `measure: false`: el API actualiza `user_journey` pero no escribe en `journey_event` ni suma a la métrica. El estado sigue haciendo falta para no repetir el recorrido; el conteo por paso es medición y se apaga.

La hora de `journey_event` se guarda truncada a la hora, sin minutos: así no se puede cruzar un evento con el `updated_at` de un usuario para saber de quién es. Por lo mismo, `/privacidad` dice que los pasos se cuentan "sin tu correo", nunca que son anónimos.

`kind`, `status` y `action` no tienen `CHECK` en la base: los valida el API con enums. Así una encuesta podrá añadir estados propios sin tocar restricciones.

El estado llega al front dentro de `/api/me` (`journeys.tour`), sin otra llamada. Al terminar o saltar, el front lo actualiza en memoria para que el recorrido no vuelva a arrancar al navegar. Si el envío de eventos falla, guarda `mg.tour.principal.<hash corto del usuario>` = `<versión>:<estado>` en `localStorage` para no repetirlo; la clave no lleva el correo, se borra cuando el servidor confirma y al cerrar sesión.

Los eventos se acumulan y se mandan en lote a `POST /api/journeys/tour/principal/events` al terminar o cada pocos segundos; al cerrar la pestaña salen con el mismo `sendBeacon`/`keepalive` de la telemetría. Si el envío falla no se reintenta en bucle. Un `replayed` (el usuario lo abrió desde el botón de ayuda) cuenta en el embudo pero no cambia su estado. El detalle de cada acción está en el [contrato](contrato.md#recorrido-guiado).

No depende de GoatCounter ni de ningún tercero.

## Embudo

`GET /api/journeys/tour/principal/summary`, solo para `admin`, devuelve para la versión más alta:

- cuántos lo tienen a medias, lo completaron o lo saltaron;
- por cada paso, cuántos llegaron al menos hasta ahí (`steps[].reached`).

Una caída fuerte entre dos pasos señala el paso que sobra o que se entiende mal. Si muchos saltan en el paso 0, el recorrido sale en mal momento.

## Activación por grupo

La pregunta de fondo es si el recorrido ayuda a usar el producto. `activation` agrupa a los usuarios por estado del recorrido (`completed`, `skipped`, `started` y `none`, los que nunca lo empezaron) y cuenta cuántos de cada grupo tienen al menos una migración o un proyecto en `done`.

El cálculo es un `JOIN` dentro de la base entre `app_user`, `user_journey` y los `owner` de `migration_job` y `project_job`. Sale solo como cifras agregadas: ningún correo ni id deja la base por este camino.

Cómo leerlo:

- No es un experimento controlado. Quien completa el recorrido ya tiene más ganas de usar la app, así que la diferencia entre grupos sobreestima el efecto.
- Con pocos usuarios por grupo, un porcentaje se mueve mucho con una persona. Mirar también `users`.
- `none` incluye a los usuarios anteriores al recorrido, que ya conocían la app.

Un usuario que solo vio una versión anterior del recorrido cuenta en `none`. `users` es la suma de los cuatro grupos.

La página Usuarios muestra este resumen encima de la tabla, siempre con el número junto al porcentaje ("5 de 6") y sin lenguaje causal.

## Qué ve un administrador

En la lista de usuarios, por fila: actividad (migraciones, proyectos, fallos y fecha de la última) y estado del recorrido. El correo sale ofuscado; solo un admin de `ADMIN_EMAILS` puede revelarlo, hasta 20 veces por hora, y cada revelado queda auditado. En el historial con `scope=all` el dueño de cada migración también sale ofuscado, junto a su nombre. Riesgo y mitigaciones en [Seguridad](seguridad.md#r15-correos-a-la-vista-de-los-administradores). El texto para el público está en `/privacidad`, secciones "Recorrido guiado" y "Qué ve un administrador".

## Dónde vive

En un módulo aislado dentro del API, no en una función serverless. La identidad ya llega con la sesión de oauth2-proxy, la activación necesita `JOIN` con `app_user` y los jobs en la misma base, y el estado viaja en `/api/me`. Así reutiliza el despliegue firmado, el rollback con Flyway y la observabilidad existentes. Se separaría si los eventos llegaran a miles por minuto o si otros productos usaran el mismo motor.

## Compatibilidad con producción

`V11__journeys.sql` solo agrega: `app_user.public_id` (NULL, con relleno e índice único) y las tablas `user_journey`, `journey_event` y `email_reveal` ([modelo de datos](contrato.md#modelo-de-datos)). No borra, renombra ni cambia columnas existentes ni la clave primaria, así que cumple la regla de [expandir y después contraer](despliegue-continuo.md#reversión-con-migraciones-de-flyway): si el CD revierte a la 1.2.x, esa versión sigue insertando usuarios sin `public_id` y la nueva se lo asigna al encontrarlo vacío. Durante esta versión `PUT /api/users/{id}/role` también acepta el correo, para pestañas que sigan abiertas con el front anterior.

## Métricas

| Métrica | Etiquetas |
| --- | --- |
| `migrador_journey_events_total` | `kind`, `key`, `action` |
| `migrador_users_revealed_total` | |

## Después

`user_journey` ya admite `kind = survey`. Primero va una encuesta CES corta; NPS y PMF están diseñadas pero apagadas hasta que haya usuarios con antigüedad suficiente para responderlas. Sus respuestas nunca se mostrarán por usuario, solo agregadas.
