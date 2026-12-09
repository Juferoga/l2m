# Diagramas

<p class="l2m-eyebrow">draw.io · flujos animados</p>

Todos los diagramas del proyecto en un solo lugar. Haz clic en cualquiera para verlo a pantalla completa, con zoom, y para descargar su `.drawio` o abrirlo en diagrams.net.

## Contexto

### Diagrama de contexto

Quién usa Legacy2Modern y con qué servicios se conecta. Se explica en [Visión general](../vision-general.md).

[![Diagrama de contexto: Legacy2Modern al centro, las personas que lo usan y los servicios externos](contexto.svg)](contexto.svg)

Fuente: [`contexto.drawio`](contexto.drawio).

## Diseño

### Arquitectura lógica

Petición, outbox, cola, motor, caché, correo y observabilidad, con el camino de una migración numerado. Se explica en [Arquitectura](../arquitectura.md).

[![Arquitectura lógica de Legacy2Modern con flujos animados](arquitectura-logica.svg)](arquitectura-logica.svg)

Fuente: [`arquitectura-logica.drawio`](arquitectura-logica.drawio).

### Componentes

Cada pieza con su código, responsabilidad y conexiones. Se explica en [Arquitectura](../arquitectura.md#componentes).

[![Componentes de Legacy2Modern con su código, responsabilidades y conexiones](arquitectura-componentes.svg)](arquitectura-componentes.svg)

Fuente: [`arquitectura-componentes.drawio`](arquitectura-componentes.drawio).

### Secuencia de una migración

Una migración de punta a punta, con caché y sondeo de estado. Se explica en [Arquitectura](../arquitectura.md).

[![Diagrama de secuencia de una migración: front, API, Valkey, MySQL y worker](arquitectura-secuencia-migracion.svg)](arquitectura-secuencia-migracion.svg)

Fuente: [`arquitectura-secuencia-migracion.drawio`](arquitectura-secuencia-migracion.drawio).

### Modo proyecto

Del zip a un archivo por módulo, en orden de dependencias. Se explica en [Arquitectura](../arquitectura.md).

[![Modo proyecto: del zip a un archivo por módulo con reporte](arquitectura-modo-proyecto.svg)](arquitectura-modo-proyecto.svg)

Fuente: [`arquitectura-modo-proyecto.drawio`](arquitectura-modo-proyecto.drawio).

### Motor por dentro

Fases del motor: de COBOL y Delphi a una IR común y cinco emisores. Se explica en [Arquitectura](../arquitectura.md).

[![Fases del motor: de COBOL y Delphi a una IR común y cinco emisores](arquitectura-motor-fases.svg)](arquitectura-motor-fases.svg)

Fuente: [`arquitectura-motor-fases.drawio`](arquitectura-motor-fases.drawio).

### Pipeline del motor

Lexer, parser, IR, reglas y emisores. Se explica en [Motor y reglas](../motor.md).

[![Pipeline del motor de COBOL y Delphi a cinco lenguajes](motor-pipeline.svg)](motor-pipeline.svg)

Fuente: [`motor-pipeline.drawio`](motor-pipeline.drawio).

## API y datos

### Ciclo de vida del job

Estados de un job y sus transiciones. Se explica en [Contrato](../contrato.md).

[![Ciclo de vida de un job: queued, running, done y failed](ciclo-job.svg)](ciclo-job.svg)

Fuente: [`ciclo-job.drawio`](ciclo-job.drawio).

### Modelo de datos

Tablas de MySQL con llaves y relaciones lógicas. Se explica en [Contrato](../contrato.md#modelo-de-datos).

[![Modelo de datos en MySQL](modelo-datos.svg)](modelo-datos.svg)

Fuente: [`modelo-datos.drawio`](modelo-datos.drawio).

### Login con Google

Login con Google a través de Caddy y oauth2-proxy. Se explica en [Autenticación](../autenticacion.md).

[![Secuencia del login con Google](secuencia-login-google.svg)](secuencia-login-google.svg)

Fuente: [`secuencia-login-google.drawio`](secuencia-login-google.drawio).

### Envío de correos

Outbox de correos hasta Mailtrap, con reintentos. Se explica en [Correos](../correos.md).

[![Secuencia del outbox de correos](secuencia-correos.svg)](secuencia-correos.svg)

Fuente: [`secuencia-correos.drawio`](secuencia-correos.drawio).

## Operación

### Outbox en el API

Transacción con outbox y publicación en Valkey. Se explica en [Robustez](../robustez.md).

[![Secuencia del outbox: transacción, 202 y publicación en Valkey](robustez-outbox.svg)](robustez-outbox.svg)

Fuente: [`robustez-outbox.drawio`](robustez-outbox.drawio).

### Worker idempotente con lease

Decisión del worker por cada mensaje: lease, DLQ y fencing. Se explica en [Robustez](../robustez.md).

[![Decisión del worker por cada mensaje con lease y fencing](robustez-lease.svg)](robustez-lease.svg)

Fuente: [`robustez-lease.drawio`](robustez-lease.drawio).

### Idempotency-Key

Idempotency-Key: reintento, conflicto y carrera. Se explica en [Robustez](../robustez.md).

[![Flujo de Idempotency-Key](robustez-idempotencia.svg)](robustez-idempotencia.svg)

Fuente: [`robustez-idempotencia.drawio`](robustez-idempotencia.drawio).

### Observabilidad con Grafana Cloud

Trazas, métricas y logs por Alloy hacia Grafana Cloud. Se explica en [Observabilidad](../observabilidad.md).

[![Telemetría hacia Grafana Cloud con Grafana Alloy](observabilidad-telemetria.svg)](observabilidad-telemetria.svg)

Fuente: [`observabilidad-telemetria.drawio`](observabilidad-telemetria.drawio).

## Despliegue

### Despliegue en Google Cloud

VPC, firewall, IP estática, VM de Compute Engine con Docker Compose y SSH por túnel de IAP. Se explica en [Google Cloud](../despliegue-gcp.md).

[![Despliegue en Google Cloud con flujos animados: VM e2-standard-2, Compose y túnel de IAP](despliegue-gcp.svg)](despliegue-gcp.svg)

Fuente: [`despliegue-gcp.drawio`](despliegue-gcp.drawio).

### Despliegue Oracle Always Free

VCN, subredes, VM A1, Bastion, HeatWave y Object Storage. Se explica en [Oracle Always Free](../despliegue-oracle.md).

[![Despliegue en Oracle Cloud Always Free con flujos animados](despliegue-oracle.svg)](despliegue-oracle.svg)

Fuente: [`despliegue-oracle.drawio`](despliegue-oracle.drawio).

### Recorrido en AWS

Recorrido de una petición en servicios administrados de AWS. Se explica en [AWS](../despliegue-cloud-aws.md).

[![Arquitectura AWS con flujos animados](../arquitectura-aws.svg)](../arquitectura-aws.svg)

Fuente: [`arquitectura-aws.drawio`](../arquitectura-aws.drawio).

### Despliegue en AWS

Borde, VPC, secretos, telemetría y escalado del worker por cola. Se explica en [AWS](../despliegue-cloud-aws.md).

[![Despliegue en AWS: servicios administrados, telemetría y escalado por cola](despliegue-aws.svg)](despliegue-aws.svg)

Fuente: [`despliegue-aws.drawio`](despliegue-aws.drawio).

### Recorrido en Google Cloud gestionado

Recorrido de una petición en servicios administrados de Google Cloud. Se explica en [Google Cloud gestionado](../despliegue-gcp-gestionado.md).

[![Arquitectura de Legacy2Modern en Google Cloud con servicios administrados](../arquitectura-gcp-gestionado.svg)](../arquitectura-gcp-gestionado.svg)

Fuente: [`arquitectura-gcp-gestionado.drawio`](../arquitectura-gcp-gestionado.drawio).

### Topología on-premise

DMZ, aplicación, datos y gestión con puertos del firewall. Se explica en [On-premise](../despliegue-onpremise.md).

[![Topología on-premise por zonas](despliegue-onpremise.svg)](despliegue-onpremise.svg)

Fuente: [`despliegue-onpremise.drawio`](despliegue-onpremise.drawio).

### CI/CD on-premise

Ocho pasos del push a producción. Se explica en [On-premise](../despliegue-onpremise.md#cicd).

[![Flujo propuesto de CI/CD on-premise en ocho pasos](despliegue-onpremise-cicd.svg)](despliegue-onpremise-cicd.svg)

Fuente: [`despliegue-onpremise-cicd.drawio`](despliegue-onpremise-cicd.drawio).

## Pruebas y calidad

### Prueba de equivalencia

Original compilado contra las cinco traducciones. Se explica en [Pruebas](../pruebas/index.md).

[![Prueba de equivalencia del original contra cinco traducciones](pruebas-equivalencia.svg)](pruebas-equivalencia.svg)

Fuente: [`pruebas-equivalencia.drawio`](pruebas-equivalencia.drawio).

### Aislamiento del código de terceros

Corpus de terceros procesado en contenedores sin red. Se explica en [Corpus real](../corpus.md).

[![Aislamiento del corpus en contenedores](corpus-aislamiento.svg)](corpus-aislamiento.svg)

Fuente: [`corpus-aislamiento.drawio`](corpus-aislamiento.drawio).

### Túnel de la prueba de carga

Túnel SSH de dos saltos para la prueba de carga. Se explica en [Carga](../carga.md).

[![Túnel SSH de dos saltos para la prueba de carga con k6](carga-tunel.svg)](carga-tunel.svg)

Fuente: [`carga-tunel.drawio`](carga-tunel.drawio).
