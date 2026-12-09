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
| ALB interno | `ecs.tf`, `edge.tf` | En subredes privadas, sin IP pública. CloudFront llega por un VPC origin (`aws_cloudfront_vpc_origin`) con HTTPS (TLS 1.2+, política `ELBSecurityPolicy-TLS13-1-2-2021-06`). Solo acepta el prefix list de CloudFront en 443 y reenvía al API solo con la cabecera `X-Origin-Verify` |
| VPC endpoints | `network.tf` | Interfaz para `ecr.api`, `ecr.dkr`, `secretsmanager`, `logs`, `xray` y `aps-workspaces`; gateway para S3. La imagen de ADOT llega por una regla pull-through de ECR (`ecr-public/…`), sin salir a `public.ecr.aws` |
| Fargate `api` | `ecs.tf` | ARM64, 1 vCPU / 2 GB, 2 tareas, circuit breaker con rollback |
| Fargate `worker` | `ecs.tf` | ARM64, 0,5 vCPU / 1 GB, raíz de solo lectura, de 1 a 10 tareas: 20 mensajes por tarea o 60 % de CPU |
| Aurora MySQL 3 Serverless v2 | `data.tf` | 0,5 a 8 ACU, escritor y lector, cifrado, respaldos 7 días, contraseña maestra en Secrets Manager |
| ElastiCache Serverless Valkey | `data.tf` | Cola y caché con TLS, límites de almacenamiento y ECPU |
| ECR | `data.tf` | Tags inmutables, escaneo al subir |
| ADOT (sidecar) | `ecs.tf`, `adot-config.yaml` | OTLP a X-Ray, scrape a Managed Prometheus, `migrador_queue_depth` a CloudWatch |
| CloudWatch | `observability.tf` | Logs 30 días; alarmas de 5xx, tareas caídas, CPU y ACU de Aurora, Valkey limitado y cola acumulada, al SNS de `alarm_topic_arn` |

## Red y permisos

- ECS, Aurora, Valkey y el ALB en subredes privadas. El tramo CloudFront → ALB no pasa por internet (VPC origin) y va cifrado.
- Aurora acepta 3306 y Valkey 6379 únicamente desde los security groups de API y worker. Estos solo salen por 443 al security group de los VPC endpoints y al prefix list del endpoint de S3, y por 3306/6379 dentro de la VPC. Sin NAT ni `0.0.0.0/0`. El colector OTLP (ADOT) corre en la misma tarea y se alcanza por `localhost`. Si el API necesita internet (Mailtrap para correos, el JWKS de Google para el [token del proxy](autenticacion.md#token-firmado-del-proxy)), `api_egress_cidrs` abre 443 solo a esos rangos, con un NAT que el Terraform no crea. El worker no recibe tráfico.
- Rol de ejecución: política de ECS, `GetSecretValue` sobre los dos secretos y `CreateRepository`/`BatchImportUpstreamImage` sobre `ecr-public/*` para la caché pull-through. Rol de tarea: X-Ray, `aps:RemoteWrite` y el log group de EMF. Ninguno toca S3, RDS ni IAM.
- El worker se conecta con un usuario con `SELECT, INSERT, UPDATE` sobre `migration_job` y `migration_event`, no con el maestro.

## Puesta en marcha

```bash
cd infra/terraform
cp qa.tfvars.example qa.tfvars
terraform init
terraform apply -var-file=qa.tfvars
```

`qa.tfvars` necesita, además de la VPC y las subredes privadas:

| Variable | Qué es |
| --- | --- |
| `private_route_table_ids` | Tablas de ruta de las subredes privadas, para el endpoint gateway de S3 |
| `alb_certificate_arn` | Certificado ACM, en la región del ALB, para `api_origin_domain` |
| `api_origin_domain` | Nombre con el que CloudFront presenta SNI y valida el certificado del ALB (por ejemplo `origen-api.<dominio>`). No necesita registro DNS público: CloudFront enruta por el VPC origin |
| `api_egress_cidrs` | Opcional. Rangos a los que el API puede salir por 443 a través de un NAT |
| `image_tag` | Obligatoria. Etiqueta de las imágenes en ECR (por ejemplo `1.1.0`). Los repositorios son `IMMUTABLE`, así que `latest` se rechaza en la validación |

La VPC necesita un internet gateway aunque nada salga por él (lo exige el VPC origin) y, en `us-east-1`, subredes fuera de la zona `use1-az3`, que no admite VPC origins.

1. Crear en Aurora el usuario `migrador_worker` y guardar su URL (`mysql://...?ssl-mode=REQUIRED`) en el secreto de la salida `worker_database_url_secret`.
2. Subir las imágenes ARM64 a `ecr_api` y `ecr_worker` con la etiqueta `image_tag` (una nueva por despliegue; ECR no deja sobrescribirla).
3. `npm run build` en `front/` y subir `dist/front/browser` a `front_bucket`.
4. Abrir la salida `url`.

El Terraform no crea la VPC (subredes, tablas de ruta, internet gateway), el certificado ACM ni el tema SNS.

Costo estimado con precios oficiales de us-east-1: unos 313 USD al mes con la configuración por defecto y unos 238 USD en un entorno `qa` reducido. El cálculo por componente está en [Costos](costos.md).

## Decisiones

- Fargate y no Lambda: el worker es un consumidor de larga vida de un stream de Valkey, y Lambda no tiene disparador para Valkey Streams.
- ALB detrás de CloudFront y no API Gateway: un solo dominio sin CORS, caché de jobs en el borde y WAF en un punto. API Gateway tendría sentido si el API se abre a terceros.
- Escalado por cola: el motor tarda milisegundos y la CPU apenas sube aunque la cola crezca.
- ARM64 (Graviton): menor costo por vCPU; las imágenes base son multiarquitectura.

## Pendientes

| Pendiente | Por qué importa |
| --- | --- |
| Sin dominio propio para el público | La URL queda en `*.cloudfront.net`; solo el origen del API usa un nombre propio, con su certificado ACM |
| VPC origin con HTTPS | Validado con `terraform validate`, `tflint` y `trivy config`, sin `apply`. Falta confirmar en una cuenta que CloudFront acepta el certificado de `api_origin_domain` contra el ALB interno |
| Login | No hay proxy delante del front. Opciones: oauth2-proxy en ECS como en `deploy/vm`, Cognito con Lambda@Edge o autenticación OIDC del ALB ([autenticación](autenticacion.md)) |
| Outbox contra ElastiCache Serverless | El reconciliador republica jobs perdidos ([robustez](robustez.md)); falta probarlo ahí |
| CI/CD | Mismo flujo de [on-premise](despliegue-onpremise.md#cicd), con ECR como registry |
