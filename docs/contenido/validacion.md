# Validación con usuarios reales

Antes de cerrar la versión 1.2.0 se hizo una ronda de pruebas externas: personas ajenas al desarrollo usaron el migrador y entregaron informes. El corpus y las pruebas de equivalencia miden el motor contra código que ya conocemos; esta ronda buscaba lo contrario, qué ve alguien que llega sin contexto.

Los participantes aparecen solo por su perfil. Nadie figura con nombre ni con empresa.

## Quién probó y qué probó

| Perfil | Qué hizo |
| --- | --- |
| Programador con experiencia en migraciones | Auditó el código generado: COBOL → Java, Node, Python y Go. Entregó un informe general, uno por lenguaje (Python y Go) y una reevaluación con el mismo protocolo en los cuatro destinos. También migró un proyecto de varios archivos a Node |
| Desarrollador | Revisó la muestra de la landing |
| Diseñador UI/UX | Revisó el flujo de la pantalla Migrar, el panel de resultados y la versión móvil |

A esos tres informes se sumó una observación propia: la vista previa del enlace compartido.

## Cómo se trataron los informes

Un informe externo mezcla brechas reales con lecturas que no aplican al lenguaje original. Por eso ningún hallazgo se aceptó tal cual:

1. Se contrastó con el código y con el comportamiento del programa original en GnuCOBOL.
2. Se clasificó como real, falso positivo o discutible.
3. Solo los reales abrieron issue.

La decisión quedó registrada en [`progreso.json`](progreso/progreso.json) el 7 de diciembre de 2026. Las correcciones entraron a `develop` por PR con CI y salieron en la [1.2.0](https://github.com/Juferoga/l2m/releases/tag/v1.2.0).

## Hallazgo, veredicto e issue

Veredictos: **corregido** (era una brecha real y se arregló), **falso positivo** (el programa original se comporta igual) y **discutible** (decisión de diseño, sin cambio). Ningún hallazgo real queda pendiente.

### Código generado (programador)

| Hallazgo | Veredicto | Issue y PR |
| --- | --- | --- |
| E/S `LINE SEQUENTIAL` (`OPEN`, `READ`, `CLOSE`) no soportada; el bucle de lectura queda vacío | Corregido | [#133](https://github.com/Juferoga/l2m/issues/133), [PR #157](https://github.com/Juferoga/l2m/pull/157) |
| `NUMVAL` pasa por `double`; `TEST-NUMVAL` no soportado. Incluye el caso en que el valor no es numérico: `NUMVAL` de GnuCOBOL toma los dígitos válidos, no devuelve 0 | Corregido | [#134](https://github.com/Juferoga/l2m/issues/134), [PR #154](https://github.com/Juferoga/l2m/pull/154) |
| Un `IF` sin traducir que contiene `EXIT` o `GO TO` no se marca como bloqueante, y el reporte parece válido | Corregido | [#135](https://github.com/Juferoga/l2m/issues/135), [PR #151](https://github.com/Juferoga/l2m/pull/151) |
| El ZIP no incluye los archivos de datos de `ASSIGN TO` ni las fuentes originales | Corregido | [#136](https://github.com/Juferoga/l2m/issues/136), [PR #149](https://github.com/Juferoga/l2m/pull/149) |
| Proyecto sin `>>SOURCE FORMAT FREE` reconocido: el parser trata todo el archivo como `PROCEDURE` y el reporte sale en ceros (nueve síntomas, una sola causa) | Corregido | [#141](https://github.com/Juferoga/l2m/issues/141), [PR #142](https://github.com/Juferoga/l2m/pull/142) |
| Nivel 88 con subíndice sobre un `OCCURS` queda como `TODO` (apareció al arreglar el anterior) | Corregido | [#145](https://github.com/Juferoga/l2m/issues/145), [PR #147](https://github.com/Juferoga/l2m/pull/147) |
| Migrar un proyecto a otro lenguaje sin volver a subir el ZIP; descargarlo al terminar; el botón Volver del detalle siempre lleva al historial | Corregido | [#139](https://github.com/Juferoga/l2m/issues/139), [PR #152](https://github.com/Juferoga/l2m/pull/152) |
| `fitPic` o `fit_pic` con módulo oculta el desbordamiento | Falso positivo | COBOL trunca así sin `ON SIZE ERROR`; con `ON SIZE ERROR` se valida el rango |
| `System.exit(0)`, `sys.exit(0)` u `os.Exit(0)` en la rama de error aparenta éxito | Falso positivo | `STOP RUN` también termina con código 0 |
| Límite fijo en el desbordamiento y acumulados sin protección | Falso positivo | El límite sale del `PIC` del `COMPUTE` con `ON SIZE ERROR`; los `ADD` originales no tienen esa cláusula |
| La separación por `;` no valida el número de columnas | Falso positivo | El `UNSTRING` original tampoco lo valida |
| `fmtPic` recorta dígitos | Falso positivo | El valor ya cabe en el `PIC`; al editar, COBOL recorta igual |
| Estado global a nivel de módulo o variables globales | Discutible | Refleja la `WORKING-STORAGE`; es una decisión para conservar la trazabilidad |
| Faltan pruebas de límites en `format_pic`, o pruebas automatizadas en el proyecto migrado | Discutible | Recomendación, no defecto: la lógica es correcta |

Del informe de Python, 5 de 11 hallazgos eran reales (todos ya cubiertos por los issues de arriba), 4 falsos positivos y 2 discutibles. Del de Go, 5 reales, 5 falsos positivos y 1 discutible. Un hallazgo de Go sobre `atof` (devuelve 0 si falla) tuvo el veredicto corregido a mitad de camino: al comparar con GnuCOBOL resultó real.

### Interfaz y landing

| Hallazgo | Veredicto | Issue y PR |
| --- | --- | --- |
| La muestra de la landing deja el `GO TO` como un `TODO` vacío, sin explicar el impacto | Corregido | [#137](https://github.com/Juferoga/l2m/issues/137), [PR #144](https://github.com/Juferoga/l2m/pull/144) |
| La línea 6 del Java de la muestra se corta | Corregido | [#137](https://github.com/Juferoga/l2m/issues/137), [PR #144](https://github.com/Juferoga/l2m/pull/144) |
| Migrar se habilita con el editor vacío | Corregido | [#138](https://github.com/Juferoga/l2m/issues/138), [PR #143](https://github.com/Juferoga/l2m/pull/143) |
| Mostrar primero las advertencias y luego el reporte; renombrarlas a "Pendientes por revisar" con la severidad visible | Corregido | [#138](https://github.com/Juferoga/l2m/issues/138), [PR #143](https://github.com/Juferoga/l2m/pull/143) |
| Reporte descargable en archivo suelto (en proyectos el ZIP ya lo traía) | Corregido | [#138](https://github.com/Juferoga/l2m/issues/138), [PR #143](https://github.com/Juferoga/l2m/pull/143) |
| Modal para nombrar el proyecto al soltar el ZIP | Corregido | [#138](https://github.com/Juferoga/l2m/issues/138), [PR #152](https://github.com/Juferoga/l2m/pull/152) |
| Sacar la instrucción "Pega aquí tu programa…" del editor y mover Migrar a la franja de configuración | Corregido | [#138](https://github.com/Juferoga/l2m/issues/138) |
| La vista móvil es densa | Discutible | El caso de uso es en escritorio |
| La vista previa del enlace compartido no tiene descripción ni imagen (observación propia) | Corregido | [#140](https://github.com/Juferoga/l2m/issues/140), [PR #146](https://github.com/Juferoga/l2m/pull/146) |

## Lo que dejó la ronda

- **El fallo más grave era silencioso.** Un `TODO` que cambia el flujo de control (un `IF` de guarda con `EXIT` o `GO TO`) dejaba un reporte en verde. Desde la 1.2.0 se marca como pendiente bloqueante, en el reporte y en la interfaz.
- **Una causa raíz puede parecer nueve fallos.** El informe del proyecto sin archivos listaba nueve síntomas y todos salían de una directiva sin reconocer. Conviene agrupar antes de abrir issues.
- **Un arreglo destapa el siguiente.** Al corregir la directiva apareció el nivel 88 sobre `OCCURS`, que antes quedaba tapado.
- **Comparar contra el compilador evita falsos positivos.** El truncamiento por módulo y el código de salida 0 de `STOP RUN` parecen defectos hasta que se ejecuta el original. Por eso cada veredicto se apoya en GnuCOBOL y no en la lectura del código.
- **También se corrige el veredicto.** El del `atof` de Go se cambió después de comparar con GnuCOBOL. Dejar el razonamiento por escrito en el issue permite revisarlo.
- **Los informes más útiles traen su oráculo.** El caso con seis indicadores esperados quedó como criterio de aceptación de [#133](https://github.com/Juferoga/l2m/issues/133).
- **La interfaz necesita ojos nuevos.** La mayoría de los cambios de pantalla (Migrar deshabilitado sin código, pendientes primero, reporte descargable) eran obvios para quien nunca había visto el flujo y invisibles para quien lo construyó.
- **Los PR que tocan lo mismo se fusionan en orden.** Que GitHub no marque conflicto no quiere decir que no lo haya: el segundo PR se actualiza contra `develop` para que el CI lo valide junto con el primero.

Las cifras de equivalencia y corpus posteriores a las correcciones están en [Pruebas y calidad](pruebas/index.md#cifras) y en [Corpus real](corpus.md).
