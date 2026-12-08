# Encuesta CES

Después de una migración que sale bien, la app pregunta una sola cosa: «¿Qué tan fácil fue migrar tu código?», del 1 («Muy difícil») al 7 («Muy fácil»). Es un CES (*Customer Effort Score*): mide el esfuerzo de la tarea que se acaba de hacer, no la opinión general del producto. Entra en la 1.4.0.

## Cuándo aparece

- Solo cuando termina en `done` una migración propia, de archivo o de proyecto. Las páginas Migrar y Migrar proyecto avisan al servicio `Survey` (`front/src/app/core/survey.ts`) con el id del trabajo o del proyecto; el servicio decide si la ofrece y espera 1,5 s antes de mostrarla.
- Nunca a mitad de una tarea, ni mientras el recorrido guiado está abierto o está la pantalla completa de carga. Si alguno de los dos aparece con la tarjeta abierta, la tarjeta se oculta hasta que se van.
- Nunca con "No medirme", Do Not Track o Global Privacy Control: el front no la muestra y no llama al API.
- Nunca a un `auditor`, que no migra.
- La fatiga la controla el servidor: `/api/me` trae `surveys.ces.due` y es `false` si al usuario se le ofreció en los últimos `migrador.survey.ces.interval-days` días (30 por defecto). Responder o decir «Ahora no» cuentan como oferta. Al mostrarla, el front marca `due = false` en el perfil cargado, sin volver a pedir `/api/me`.
- Quien no terminó el recorrido o lo saltó puede recibirla igual.

## Cómo se ve

- Una tarjeta abajo a la derecha, sobre el contenido, con el mismo lenguaje visual que el popover del recorrido. No es modal: no lleva `aria-modal`, no atrapa ni toma el foco y la página sigue usable detrás. Es un `role="region"` con el título de la pregunta, así que aparece entre los puntos de referencia del lector de pantalla.
- Entra con un fundido corto; con `prefers-reduced-motion` aparece sin animación y con `prefers-reduced-transparency` el fondo es opaco.
- Los puntajes 1 a 7 son un grupo de radio (`role="radiogroup"`) con una sola parada de tabulación: las flechas cambian el puntaje y el foco, Inicio y Fin van a los extremos. Las etiquetas «Muy difícil» y «Muy fácil» se ven debajo de la escala y también se leen en el 1 y el 7.
- Al elegir un puntaje aparece el comentario opcional, «¿Qué lo hizo fácil o difícil?», de hasta 500 caracteres.
- «Enviar» se activa con un puntaje. «Ahora no» la cierra; Esc hace lo mismo, pero solo si el foco está dentro de la tarjeta.
- Tras enviar muestra «Gracias por contarnos.» durante 2 s, anunciado en una región `aria-live`, y se va.
- Si el API responde `409 survey_not_due` (otra pestaña ya la contestó), se trata como hecho y no se muestra error. Si el envío falla por otra causa, la tarjeta sigue abierta con el mensaje y se puede reintentar. Si falla el registro de «Ahora no», la tarjeta ya se cerró y no se avisa.

En Storybook está en *Componentes/Encuesta CES*. Con `ng serve --configuration mock` el simulador responde `/api/me` con `surveys.ces`, acepta respuestas y arma el resumen; arranca con 4 respuestas para que se vea el caso de pocas respuestas, y la quinta muestra las cifras.

## Qué se guarda

| Dónde | Tiene correo | Qué |
| --- | --- | --- |
| `user_journey` con `kind = 'survey'`, `journey_key = 'ces'` | Sí | Solo cuándo se ofreció y si se respondió (`answered`) o no (`dismissed`), para no repetirla |
| `survey_response` | No | Puntaje, comentario, par de lenguajes, archivo o proyecto, si vino de caché, rango de duración, versión del motor y el día, sin hora |

`survey_response` no guarda correo, `public_id` ni el id del trabajo o del proyecto: el servidor comprueba con ese id que la migración es del usuario y terminó en `done`, deriva el contexto y lo descarta. «Ahora no» solo actualiza `user_journey`. Endpoints, errores y límites en [Contrato](contrato.md); riesgos en [Seguridad](seguridad.md) y la métrica en [Observabilidad](observabilidad.md). El texto para el público está en `/privacidad`, sección "Encuesta de facilidad".

## Qué ve un administrador

En Usuarios, un desplegable «Encuesta CES» junto al del recorrido: puntaje medio, porcentaje de respuestas fáciles (5 a 7), respuestas, cuántas personas dijeron «Ahora no» la última vez que se les ofreció, la distribución de 1 a 7, el puntaje por par de lenguajes y los últimos 20 comentarios con el día y el puntaje, sin nada que identifique a quien escribió.

Con menos de 5 respuestas solo se ven los contadores y el texto «Aún no hay suficientes respuestas (n de 5)». Un par de lenguajes aparece solo con 5 o más respuestas en ese par. Las respuestas nunca se muestran por usuario.

## Analítica

GoatCounter cuenta `encuesta/ces/answered` y `encuesta/ces/dismissed`, en la lista cerrada de eventos, sin puntaje ni comentario. Como la encuesta no se muestra con "No medirme", DNT o GPC, esos eventos tampoco salen en ese caso.

## Fuera de esta versión

NPS y PMF siguen apagadas hasta que haya usuarios con antigüedad suficiente para responderlas, y no hay cierre de ciclo por correo con quien comentó.
