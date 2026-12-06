# Opción B: AWS

Terraform en `infra/terraform/`. Pasa `terraform validate`; no se ha aplicado en una cuenta real.

[![Arquitectura AWS con flujos animados](arquitectura-aws.svg)](arquitectura-aws.svg)

Fuente editable: [`arquitectura-aws.drawio`](arquitectura-aws.drawio).

[![Despliegue en AWS: servicios administrados, telemetría y escalado por cola](diagramas/despliegue-aws.svg)](diagramas/despliegue-aws.svg)

Fuente editable: [`despliegue-aws.drawio`](diagramas/despliegue-aws.drawio).

## Servicios

| Servicio | Archivo | Configuración |
| --- | --- | --- |
| S3 + CloudFront | `edge.tf` | Bucket sin acceso público. Cabeceras HSTS, `nosniff`, `X-Frame-Options`, `Referrer-Policy`. Los jobs terminados (`immutable`) se cachean en el borde |
| WAF | `edge.tf` | Límite de `POST /api/migrations` (300 por IP cada 5 min), reputación de IP, Common Rule Set, Known Bad Inputs. `SizeRestrictions_BODY` y `CrossSiteScripting_BODY` en conteo: el cuerpo legítimo llega a 64 KiB y el COBOL puede traer `<script>` |
| ALB | `ecs.tf` | Solo acepta el prefix list de CloudFront con la cabecera `X-Origin-Verify` |
| Fargate `api` | `ecs.tf` | ARM64, 1 vCPU / 2 GB, 2 tareas, circuit breaker con rollback |
| Fargate `worker` | `ecs.tf` | ARM64, 0,5 vCPU / 1 GB, raíz de solo lectura, de 1 a 10 tareas: 20 mensajes por tarea o 60 % de CPU |
| Aurora MySQL 3 Serverless v2 | `data.tf` | 0,5 a 8 ACU, escritor y lector, cifrado, respaldos 7 días, contraseña maestra en Secrets Manager |
| ElastiCache Serverless Valkey | `data.tf` | Cola y caché con TLS, límites de almacenamiento y ECPU |
| ECR | `data.tf` | Tags inmutables, escaneo al subir |
| ADOT (sidecar) | `ecs.tf`, `adot-config.yaml` | OTLP a X-Ray, scrape a Managed Prometheus, `migrador_queue_depth` a CloudWatch |
| CloudWatch | `observability.tf` | Logs 30 días; alarmas de 5xx, tareas caídas, CPU y ACU de Aurora, Valkey limitado y cola acumulada, al SNS de `alarm_topic_arn` |

## Red y permisos

- ECS, Aurora y Valkey en subredes privadas; el ALB en públicas, solo para CloudFront.
- Aurora acepta 3306 y Valkey 6379 únicamente desde los security groups de API y worker. Estos solo salen por 443 a las APIs de AWS y por 3306/6379 dentro de la VPC. El worker no recibe tráfico.
- Rol de ejecución: política de ECS más `GetSecretValue` sobre los dos secretos. Rol de tarea: X-Ray, `aps:RemoteWrite` y el log group de EMF. Ninguno toca S3, RDS ni IAM.
- El worker se conecta con un usuario con `SELECT, INSERT, UPDATE` sobre `migration_job` y `migration_event`, no con el maestro.

## Puesta en marcha

```bash
cd infra/terraform
cp qa.tfvars.example qa.tfvars
terraform init
terraform apply -var-file=qa.tfvars
```

1. Crear en Aurora el usuario `migrador_worker` y guardar su URL (`mysql://...?ssl-mode=REQUIRED`) en el secreto de la salida `worker_database_url_secret`.
2. Subir las imágenes ARM64 a `ecr_api` y `ecr_worker` con la etiqueta `image_tag`.
3. `npm run build` en `front/` y subir `dist/front/browser` a `front_bucket`.
4. Abrir la salida `url`.

El Terraform no crea la VPC (subredes públicas y privadas, NAT o VPC endpoints) ni el tema SNS.

Costo estimado del entorno `qa`: ver [Costos](costos.md).

## Decisiones

- Fargate y no Lambda: el worker es un consumidor de larga vida de un stream de Valkey, y Lambda no tiene disparador para Valkey Streams.
- ALB detrás de CloudFront y no API Gateway: un solo dominio sin CORS, caché de jobs en el borde y WAF en un punto. API Gateway tendría sentido si el API se abre a terceros.
- Escalado por cola: el motor tarda milisegundos y la CPU apenas sube aunque la cola crezca.
- ARM64 (Graviton): menor costo por vCPU; las imágenes base son multiarquitectura.

## Pendientes

| Pendiente | Por qué importa |
| --- | --- |
| CloudFront a ALB por HTTP | El tramo va sin cifrar dentro de AWS. Necesita dominio propio y certificado ACM |
| Sin dominio propio | La URL queda en `*.cloudfront.net` |
| Login | No hay proxy delante del front. Opciones: oauth2-proxy en ECS como en `deploy/vm`, Cognito con Lambda@Edge o autenticación OIDC del ALB ([autenticación](autenticacion.md)) |
| `Content-Security-Policy` | Angular inserta un `onload` en línea para el CSS crítico y una CSP estricta lo bloquea ([seguridad](seguridad.md)) |
| Outbox contra ElastiCache Serverless | El reconciliador republica jobs perdidos ([robustez](robustez.md)); falta probarlo ahí |
| CI/CD | Mismo flujo de [on-premise](despliegue-onpremise.md#cicd), con ECR como registry |
