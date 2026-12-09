# Costos

Producción corre en una VM de Google Cloud ([Despliegue en Google Cloud](despliegue-gcp.md)), pagada con el crédito de la prueba gratuita. Oracle Always Free costaría 0 USD, pero no tuvo capacidad A1 al desplegar: su infraestructura está en Terraform y no se usa. Las opciones AWS y Google Cloud gestionado son diseños con Terraform que no están encendidos. Los costos de Google Cloud y AWS son estimaciones.

## Despliegue actual: Google Cloud

Una VM `e2-standard-2` en us-central1 con 40 GB `pd-balanced` e IP estática, 730 horas al mes, precios de lista sin impuestos. Es una estimación. Durante la prueba gratuita (300 USD, 90 días) no hay cobro mientras la cuenta no se pase a pago.

| Componente | USD al mes, aprox. |
| --- | --- |
| `e2-standard-2` | 49 |
| 40 GB `pd-balanced` | 4 |
| IP externa estática en uso | 3,7 |
| Salida a internet con tráfico bajo | 1 a 3 |
| Total | 58 a 60 |

Los servicios externos de producción van en planes gratis. Los cupos son los de cada proveedor en 2026; cambian, así que conviene confirmarlos.

| Servicio | Plan | Uso en el proyecto | Límite que importa |
| --- | --- | --- | --- |
| Grafana Cloud | Free | Métricas, logs y trazas fuera de la VM | 10 000 series de métricas, 50 GB de logs, 50 GB de trazas, 14 días de retención |
| Mailtrap | Free | Correos transaccionales | 4000 correos al mes y 150 al día |
| GoatCounter | Gratis para uso no comercial | Analítica del front, sin cookies | Pensado para sitios pequeños |
| GitHub | Repositorio público | Actions, Pages para esta documentación y GHCR para las imágenes | Gratis en repos públicos; Actions con runners estándar |

Si un límite se agota, el efecto es acotado. Si Mailtrap rechaza un envío por el tope diario, el correo sigue en `mail_outbox` y se reintenta con espera creciente hasta agotar los intentos ([Correos](correos.md)). Si Grafana Cloud rechaza datos, la aplicación sigue funcionando y solo se pierde telemetría.

## Oracle Always Free: 0 USD al mes, sin uso

La misma pila en Oracle entra en los cupos Always Free. La infraestructura está en `infra/oracle/`, pero la VM A1 no se pudo crear por falta de capacidad ([problemas conocidos](despliegue-oracle.md#problemas-conocidos)). El detalle está en [Despliegue en Oracle](despliegue-oracle.md). Los servicios externos serían los mismos de la tabla anterior.

| Servicio | Plan | Uso en el proyecto | Límite que importa |
| --- | --- | --- | --- |
| Oracle Cloud, cómputo | Always Free | Una VM `VM.Standard.A1.Flex` de 2 OCPU y 12 GB | 2 OCPU y 12 GB de A1 por cuenta: la VM usa todo el cupo |
| Oracle Cloud, almacenamiento | Always Free | Volumen de arranque de 100 GB | 200 GB de bloque en total, sumando arranque y volúmenes |
| Oracle Cloud, Object Storage | Always Free | Respaldos y zips con ciclo de vida | 20 GB |
| Oracle Cloud, base de datos | HeatWave Always Free (`MySQL.Free`), opcional | MySQL gestionado en lugar del contenedor | Un nodo, 50 GB de datos y 50 GB de respaldos |
| Oracle Cloud, Bastion | Sin costo | SSH sin puertos abiertos | Sesiones de 3 horas como máximo |

## AWS: estimación

Corresponde al diseño de [despliegue en AWS](despliegue-cloud-aws.md), en us-east-1, con la configuración por defecto del Terraform de `infra/terraform/` y un mes de uso bajo. Precios consultados el 2026-12-09 en la Price List API de AWS (archivos `current/us-east-1/index.json` de cada servicio, con la fecha de publicación de cada uno) y contrastados con la página de precios del servicio.

Supuestos:

- Todo encendido las 730 horas del mes, con el mínimo de tareas y de capacidad.
- Tráfico bajo: 50 GB de salida y 3 millones de peticiones al mes.
- Precios de lista sin impuestos, plan de ahorro ni capa gratuita.
- El Terraform no crea NAT Gateway: el ALB es interno y las tareas salen por VPC endpoints, así que no hay IPv4 públicas que cobrar.

| Componente | Cantidad | Precio unitario | USD al mes |
| --- | --- | --- | --- |
| ECS Fargate ARM, API | 2 tareas de 1 vCPU y 2 GB: 2 x 730 h | 0,03238 USD por vCPU-hora y 0,00356 USD por GB-hora (0,0395 USD por tarea-hora) | 57,67 |
| ECS Fargate ARM, worker | 1 tarea de 0,5 vCPU y 1 GB: 730 h (escala con la cola) | Los mismos (0,01975 USD por tarea-hora) | 14,42 |
| Aurora MySQL Serverless v2 | 2 instancias de 0,5 ACU: 730 h; 10 GB; 10 millones de I/O | 0,12 USD por ACU-hora; 0,10 USD por GB-mes; 0,20 USD por millón de I/O | 90,60 |
| ElastiCache Serverless Valkey | 100 MB mínimo facturable: 730 h; 50 millones de ECPU | 0,084 USD por GB-hora; 0,0023 USD por millón de ECPU | 6,25 |
| Application Load Balancer | 730 h; 1 LCU de promedio | 0,0225 USD por hora; 0,008 USD por LCU-hora | 22,27 |
| VPC endpoints de interfaz | 6 endpoints en 2 zonas: 12 x 730 h; 50 GB procesados | 0,01 USD por endpoint por zona y hora; 0,01 USD por GB | 88,10 |
| NAT Gateway e IPv4 públicas | Ninguno en el diseño | 0,005 USD por hora por IPv4 pública, no aplica | 0,00 |
| WAF | 1 ACL, 4 reglas; 3 millones de peticiones | 5 USD por ACL; 1 USD por regla; 0,60 USD por millón de peticiones | 10,80 |
| CloudFront | 50 GB de salida; 3 millones de peticiones HTTPS | 0,085 USD por GB (primeros 10 TB); 0,01 USD por 10.000 peticiones HTTPS | 7,25 |
| S3 | 1 GB; 100.000 GET | 0,023 USD por GB-mes; 0,004 USD por 10.000 GET | 0,06 |
| CloudWatch | 3 GB de logs; 3 GB almacenados; 7 alarmas; 2 métricas propias | 0,50 USD por GB ingerido; 0,03 USD por GB-mes; 0,10 USD por alarma; 0,30 USD por métrica | 2,89 |
| X-Ray | 500.000 trazas | 5 USD por millón de trazas | 2,50 |
| Managed Prometheus | 105 millones de muestras (3 tareas, 200 series, cada 15 s); 1 GB | 0,90 USD por 10 millones de muestras; 0,03 USD por GB-mes | 9,49 |
| Secrets Manager | 2 secretos; 10.000 llamadas | 0,40 USD por secreto; 0,05 USD por 10.000 llamadas | 0,85 |
| ECR | 2 GB entre los 2 repositorios y la caché del ADOT | 0,10 USD por GB-mes | 0,20 |
| Total | | | 313,35 |

Fuentes, todas con precios de us-east-1 (entre paréntesis, la fecha de publicación del archivo de la Price List API):

- Fargate: [precios de Fargate](https://aws.amazon.com/fargate/pricing/), oferta [`AmazonECS`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonECS/current/us-east-1/index.json) (2026-11-25).
- Aurora: [precios de Aurora](https://aws.amazon.com/rds/aurora/pricing/), oferta [`AmazonRDS`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonRDS/current/us-east-1/index.json) (2026-12-08). Es la configuración Standard (no I/O-Optimized).
- Valkey: [precios de ElastiCache](https://aws.amazon.com/elasticache/pricing/), oferta [`AmazonElastiCache`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonElastiCache/current/us-east-1/index.json) (2026-11-25). La página fija el mínimo de 100 MB por caché para Valkey.
- ALB: [precios de Elastic Load Balancing](https://aws.amazon.com/elasticloadbalancing/pricing/), oferta [`AWSELB`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AWSELB/current/us-east-1/index.json) (2026-11-25). La página no fija un mínimo de LCU; 1 es un supuesto.
- VPC endpoints: [precios de PrivateLink](https://aws.amazon.com/privatelink/pricing/), oferta [`AmazonVPC`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonVPC/current/us-east-1/index.json) (2026-12-04), usos `USE1-VpcEndpoint-Hours` y `USE1-VpcEndpoint-Bytes`. El endpoint gateway de S3 no se cobra. La página de PrivateLink no publica la tarifa horaria de us-east-1; solo la da la Price List API.
- IPv4 públicas: [precios de VPC](https://aws.amazon.com/vpc/pricing/), oferta `AmazonVPC`, uso `USE1-PublicIPv4:InUseAddress`.
- WAF: [precios de WAF](https://aws.amazon.com/waf/pricing/), oferta [`awswaf`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/awswaf/current/us-east-1/index.json) (2026-12-03). Cada grupo administrado cuenta como una regla; la ACL de 4 reglas queda en el nivel base de 1.500 WCU.
- CloudFront: [precios de CloudFront](https://aws.amazon.com/cloudfront/pricing/pay-as-you-go/), oferta [`AmazonCloudFront`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonCloudFront/current/index.json) (2026-10-19), usos `US-DataTransfer-Out-Bytes` y `US-Requests-Tier2-HTTPS`. La página indica que el tráfico del origen al borde no se cobra y no lista un cargo aparte por el VPC origin.
- S3: [precios de S3](https://aws.amazon.com/s3/pricing/), oferta [`AmazonS3`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonS3/current/us-east-1/index.json) (2026-11-29).
- CloudWatch: [precios de CloudWatch](https://aws.amazon.com/cloudwatch/pricing/), oferta [`AmazonCloudWatch`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonCloudWatch/current/us-east-1/index.json) (2026-12-08).
- X-Ray: [precios de X-Ray](https://aws.amazon.com/xray/pricing/), oferta [`AWSXRay`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AWSXRay/current/us-east-1/index.json) (2026-11-25).
- Managed Prometheus: [precios de Managed Service for Prometheus](https://aws.amazon.com/prometheus/pricing/), oferta [`AmazonPrometheus`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonPrometheus/current/us-east-1/index.json) (2026-10-14).
- Secrets Manager: [precios de Secrets Manager](https://aws.amazon.com/secrets-manager/pricing/), oferta [`AWSSecretsManager`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AWSSecretsManager/current/us-east-1/index.json) (2026-11-25).
- ECR: [precios de ECR](https://aws.amazon.com/ecr/pricing/), oferta [`AmazonECR`](https://pricing.us-east-1.amazonaws.com/offers/v1.0/aws/AmazonECR/current/us-east-1/index.json) (2026-12-03).

Las cantidades de uso (I/O de Aurora, LCU, ECPU, logs, trazas, series de Prometheus, secretos y GB de imágenes) son supuestos de un mes de tráfico bajo, no mediciones; los precios unitarios sí vienen de AWS. Sumadas, esas filas pesan unos 23 USD, así que moverlas no cambia el orden de magnitud.

Lo que más pesa es Aurora con dos instancias, los 12 VPC endpoints de interfaz y las dos tareas del API. AWS anunció que desde el 2027-02-01 el WAF deja de cobrar ACL y reglas, incluye los grupos administrados base y cobra 0,60 USD por millón de peticiones más 0,01 USD por hora por recurso protegido: con este diseño serían unos 9,10 USD en lugar de 10,80.

### Ambiente de pruebas

Con `aurora_instances = 1` y `api_desired_count = 1` (el resto, como en `qa.tfvars.example`), y los mismos supuestos de tráfico, cambian tres filas:

| Componente | Cambio | USD al mes |
| --- | --- | --- |
| Fargate, API | 1 tarea en lugar de 2 | 28,84 |
| Aurora | 1 instancia de 0,5 ACU: 43,80 de cómputo, 1,00 de almacenamiento, 2,00 de I/O | 46,80 |
| Managed Prometheus | 2 tareas: 70 millones de muestras | 6,34 |
| Total | Las demás filas no cambian | 237,57 |

Los VPC endpoints son casi la mitad de ese total. El ALB exige dos subredes, así que los endpoints también quedan en dos zonas; quitar los endpoints de `xray` y `aps-workspaces`, y con ellos esa telemetría, ahorraría unos 29 USD solo en endpoints. Con carga real, el costo crece sobre todo por las tareas del worker, que escalan hasta 10, y por las ACU de Aurora.

## Google Cloud gestionado: estimación

Corresponde al diseño de [Google Cloud gestionado](despliegue-gcp-gestionado.md), en us-central1, con la configuración por defecto del Terraform de `infra/gcp-gestionado/` (el escenario mínimo) y con `pruebas.tfvars.example` (el reducido). Precios consultados el 2026-12-09 en las páginas oficiales de cada servicio en cloud.google.com. La Cloud Billing Catalog API pública pide una API key y no se creó ninguna; las páginas muestran los mismos precios de lista.

Supuestos:

- Todo encendido las 730 horas del mes (2.628.000 s), con el mínimo de instancias.
- Tráfico bajo, el mismo que en AWS: 50 GiB de salida y 3 millones de peticiones al mes.
- Precios de lista sin impuestos, compromiso de uso ni capa gratuita.
- Sin Cloud NAT: Cloud Run sale a internet directo (`PRIVATE_RANGES_ONLY`) y llega a Cloud SQL y Memorystore por IP privada.
- Cloud Run con facturación por instancia (CPU siempre asignada). Cada contenedor del servicio se factura con su límite: el `app` suma 1,5 vCPU y 1,875 GiB (API 1 y 1,25 GiB; Caddy, oauth2-proxy y front 0,1 y 128 MiB cada uno; Alloy 0,2 y 256 MiB) y el pool del worker 0,7 vCPU y 1,25 GiB (worker 0,5 y 1 GiB; Alloy 0,2 y 256 MiB). Se asume que Cloud Run factura la suma de los límites de cada contenedor; conviene confirmarlo en la primera factura.

### Escenario mínimo

| Componente | Configuración | Precio unitario | Cantidad | USD al mes | Fuente |
| --- | --- | --- | --- | --- | --- |
| Cloud Run `app`, CPU | 2 instancias de 1,5 vCPU | 0,000018 USD por vCPU-s | 7.884.000 vCPU-s | 141,91 | [Cloud Run](https://cloud.google.com/run/pricing) |
| Cloud Run `app`, memoria | 2 instancias de 1,875 GiB | 0,000002 USD por GiB-s | 9.855.000 GiB-s | 19,71 | [Cloud Run](https://cloud.google.com/run/pricing) |
| Worker pool, CPU | 2 instancias de 0,7 vCPU | 0,000011244 USD por vCPU-s | 3.679.200 vCPU-s | 41,37 | [Cloud Run](https://cloud.google.com/run/pricing) |
| Worker pool, memoria | 2 instancias de 1,25 GiB | 0,000001235 USD por GiB-s | 6.570.000 GiB-s | 8,11 | [Cloud Run](https://cloud.google.com/run/pricing) |
| Cloud SQL, vCPU | MySQL Enterprise, HA, 1 vCPU | 0,0826 USD por vCPU-hora | 730 h | 60,30 | [Cloud SQL](https://cloud.google.com/sql/pricing) |
| Cloud SQL, memoria | HA, 3,75 GiB | 0,014 USD por GiB-hora | 3,75 GiB x 730 h | 38,33 | [Cloud SQL](https://cloud.google.com/sql/pricing) |
| Cloud SQL, disco | SSD HA, 10 GiB | 0,000465753 USD por GiB-hora (0,34 por GiB-mes) | 10 GiB x 730 h | 3,40 | [Cloud SQL](https://cloud.google.com/sql/pricing) |
| Cloud SQL, respaldos | 10 GiB usados | 0,000109589 USD por GiB-hora (0,08 por GiB-mes) | 10 GiB x 730 h | 0,80 | [Cloud SQL](https://cloud.google.com/sql/pricing) |
| Memorystore for Valkey | `custom-pico` (1,25 GB), primario y 1 réplica | 0,0308 USD por nodo-hora | 2 x 730 h | 44,97 | [Memorystore](https://cloud.google.com/memorystore/docs/valkey/pricing) |
| Balanceador, reglas de reenvío | 2 reglas globales (HTTPS y HTTP), dentro de las 5 primeras | 0,025 USD por hora (las primeras 5) | 730 h | 18,25 | [Cloud Load Balancing](https://cloud.google.com/load-balancing/pricing) |
| Balanceador, datos | 50 GiB de salida y 5 de entrada | 0,008 USD por GiB procesado | 55 GiB | 0,44 | [Cloud Load Balancing](https://cloud.google.com/load-balancing/pricing) |
| Cloud Armor, política | 1 política | 0,006849315 USD por hora | 730 h | 5,00 | [Cloud Armor](https://cloud.google.com/armor/pricing) |
| Cloud Armor, reglas | 8 (límite, 3 en bloqueo, 3 en vista previa y la regla por defecto) | 0,001369863 USD por regla-hora | 8 x 730 h | 8,00 | [Cloud Armor](https://cloud.google.com/armor/pricing) |
| Cloud Armor, peticiones | 3 millones | 0,75 USD por millón (política global) | 3 | 2,25 | [Cloud Armor](https://cloud.google.com/armor/pricing) |
| Salida a internet | 50 GiB a Norteamérica, nivel Premium | 0,12 USD por GiB (de 1 a 1.024 GiB) | 50 GiB | 6,00 | [Precios de red](https://cloud.google.com/vpc/network-pricing) |
| Cloud Logging | 3 GiB de la app, 2 del balanceador y 1 de registros de flujo | 0,50 USD por GiB | 6 GiB | 3,00 | [Operations](https://cloud.google.com/stackdriver/pricing) |
| Secret Manager | 8 versiones activas; 10.000 accesos | 0,06 USD por versión; 0,03 USD por 10.000 accesos | 8; 1 | 0,51 | [Secret Manager](https://cloud.google.com/secret-manager/pricing) |
| Artifact Registry | 2 GiB | 0,000136986 USD por GiB-hora (0,10 por GiB-mes) | 2 GiB x 730 h | 0,20 | [Artifact Registry](https://cloud.google.com/artifact-registry/pricing) |
| Private Service Connect de Memorystore | 10 GiB entre zonas; el endpoint no cobra hora | 0,01 USD por GiB | 10 GiB | 0,10 | [Memorystore](https://cloud.google.com/memorystore/docs/valkey/pricing) |
| Cloud Monitoring | Métricas de Cloud Run, Cloud SQL, Memorystore y el balanceador; 4 alertas | Gratis; las alertas se cobran desde el 2027-09-01 | | 0,00 | [Operations](https://cloud.google.com/stackdriver/pricing) |
| Total | | | | 402,65 | |

Fecha de consulta de todas las filas: 2026-12-09. Los precios unitarios son los de lista de us-central1 de cada página; las cantidades de uso (datos del balanceador, peticiones, salida, logs, GiB de base y de respaldos, versiones de secretos, GiB entre zonas) son supuestos de un mes de tráfico bajo, no mediciones. Sumadas, esas filas pesan unos 17 USD.

Notas de las fuentes:

- Cloud Run: la página trae el precio de instancia (0,000018 y 0,000002) y el de los worker pools (0,000011244 y 0,000001235) por separado; el pool es un 37 % más barato por vCPU-s. Los cupos gratuitos no se descuentan.
- Cloud SQL: precios de la edición Enterprise, serie de uso general, que son los mismos de N4. La HA duplica vCPU, memoria y disco.
- Cloud Armor: la página cobra las reglas administradas de pago (0,75 USD por millón evaluado) como complemento y en vista previa sin cargo; las reglas WAF preconfiguradas del diseño no se contaron ahí. Si se facturaran, serían 2,25 USD más.
- Memorystore: la tarifa es por nodo y se cobra aunque no haya uso. `custom-pico` y `shared-core-nano` (1,4 GB, sin SLA) cuestan casi lo mismo (0,0308 y 0,0318 por hora).
- Balanceador: el global cobra la regla de reenvío por hora y el tráfico procesado por región.

El API, el edge, el front y Alloy comparten las instancias del `app`: 161,62 USD de los 402,65 son esas dos instancias, porque la CPU siempre asignada de Cloud Run (0,000018 USD por vCPU-s, unos 47 USD por vCPU al mes) cuesta casi el doble que un vCPU de Fargate ARM. Con compromiso de un año los precios bajan: `app` a 134,14 USD, el pool a 35,63 y Cloud SQL HA a 73,97, unos 66 USD menos en total (alrededor de 337 USD).

### Ambiente de pruebas

Con `pruebas.tfvars.example`: una instancia del `app` y una del worker, Cloud SQL zonal y un solo nodo de Valkey. Cambian cuatro componentes:

| Componente | Cambio | USD al mes |
| --- | --- | --- |
| Cloud Run `app` | 1 instancia: 3.942.000 vCPU-s a 0,000018 (70,96) y 4.927.500 GiB-s a 0,000002 (9,86) | 80,82 |
| Worker pool | 1 instancia: 1.839.600 vCPU-s a 0,000011244 (20,68) y 3.285.000 GiB-s a 0,000001235 (4,06) | 24,74 |
| Cloud SQL | Zonal: vCPU a 0,0413 (30,15), memoria a 0,007 (19,16), disco a 0,000232877 (1,70) y respaldos (0,80) | 51,81 |
| Memorystore for Valkey | 1 nodo sin réplica | 22,48 |
| Total | Las demás filas no cambian (43,75) | 223,60 |

El `app` y el worker pesan casi la mitad de ese total. Conservan el mismo borde (balanceador y Cloud Armor, 33,94 USD) para probar el diseño completo.

### Cómputo del worker: Cloud Run frente a GKE Autopilot

Solo la parte del worker (2 instancias de 0,7 vCPU y 1,25 GiB, 730 h), con precios de [GKE](https://cloud.google.com/kubernetes-engine/pricing) y [Cloud Run](https://cloud.google.com/run/pricing) consultados el 2026-12-09:

| Opción | Precio unitario | Cantidad | USD al mes |
| --- | --- | --- | --- |
| Worker pool de Cloud Run | 0,000011244 USD por vCPU-s y 0,000001235 por GiB-s | 3.679.200 vCPU-s y 6.570.000 GiB-s | 49,48 |
| Servicio de Cloud Run, CPU siempre asignada | 0,000018 USD por vCPU-s y 0,000002 por GiB-s | Los mismos | 79,37 |
| GKE Autopilot | 0,0445 USD por vCPU-hora y 0,0049225 por GiB-hora | 1,4 vCPU x 730 h y 2,5 GiB x 730 h | 54,46 |
| Cuota de clúster de GKE | 0,10 USD por hora, con 74,40 USD al mes de crédito por cuenta de facturación | 730 h | 73,00, que el crédito cubre si no hay otro clúster |

Con el `app` de Autopilot (2 pods de 1,5 vCPU y 1,875 GiB: 110,93 USD) el cómputo total sería de 165,39 USD frente a 211,10 en Cloud Run, unos 46 USD menos, sin contar la cuota de clúster. La diferencia no compensa operar Kubernetes para dos servicios; ver la [decisión](despliegue-gcp-gestionado.md#worker-en-un-pool-de-cloud-run-no-en-gke-autopilot).

### Frente a la VM y AWS

| Opción | Mínimo | Pruebas | Qué trae |
| --- | --- | --- | --- |
| VM e2-standard-2 (producción) | 58 a 60 | | Una zona, MySQL en contenedor, sin respaldos automáticos |
| Google Cloud gestionado | 402,65 | 223,60 | HA de base y de cómputo, respaldos y PITR, WAF, login con Google, parches de plataforma |
| AWS | 313,35 | 237,57 | HA de base y de cómputo, WAF, sin login (pendiente), sin NAT |

La comparación con AWS no es exacta: el diseño de AWS no incluye proxy de login, y Fargate ARM cuesta menos por vCPU que Cloud Run con CPU asignada; Aurora Serverless v2 arranca en 0,5 ACU y Cloud SQL en 1 vCPU. A cambio, Cloud SQL HA con compromiso y Autopilot reducen la distancia. En pruebas la diferencia es de unos 14 USD a favor de Google. Ninguna de las dos se acerca a los 60 USD de la VM; la [guía de cuándo migrar](despliegue-gcp-gestionado.md#cuándo-convendría-migrar) dice cuándo justifica pagarlos.
