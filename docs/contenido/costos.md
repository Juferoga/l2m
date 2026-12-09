# Costos

Producción corre en una VM de Google Cloud ([Despliegue en Google Cloud](despliegue-gcp.md)), pagada con el crédito de la prueba gratuita. Oracle Always Free costaría 0 USD, pero no tuvo capacidad A1 al desplegar: su infraestructura está en Terraform y no se usa. La opción AWS es un diseño con Terraform que no está encendido. Los costos de Google Cloud y AWS son estimaciones.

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
