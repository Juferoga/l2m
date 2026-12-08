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

Corresponde al diseño de [despliegue en AWS](despliegue-cloud-aws.md), en us-east-1 y con un mes de uso bajo.

Supuestos:

- Todo encendido las 730 horas del mes, con el mínimo de tareas y de capacidad.
- Tráfico bajo: menos de 50 GB de salida y unos pocos millones de peticiones.
- Precios de lista de us-east-1 sin impuestos, plan de ahorro ni capa gratuita. No los verifiqué contra la calculadora de AWS a la fecha; las cifras están redondeadas y son aproximadas.

| Componente | Configuración | USD al mes, aprox. |
| --- | --- | --- |
| ECS Fargate, API | 2 tareas ARM de 1 vCPU y 2 GB | 58 |
| ECS Fargate, worker | 1 tarea ARM de 0,5 vCPU y 1 GB (escala con la cola) | 15 |
| Aurora MySQL Serverless v2 (RDS) | Escritor y lector en 0,5 ACU cada uno, más almacenamiento | 90 |
| ElastiCache Serverless Valkey | Mínimo facturable | 6 |
| Application Load Balancer | Una hora de ALB más LCU bajas | 22 |
| NAT Gateway | Uno, con poco tráfico | 35 |
| IPv4 públicas | ALB en 2 zonas y NAT | 11 |
| WAF | Una ACL con 4 reglas | 10 |
| CloudFront y S3 | Front estático | 2 |
| CloudWatch, X-Ray, Managed Prometheus, Secrets Manager, ECR | Retención de 30 días, 2 secretos, 2 repos | 15 |
| Total | | 260 aprox. |

Lo que más pesa es Aurora con dos instancias, el NAT y las dos tareas del API. En un ambiente de pruebas con un solo nodo de Aurora, una tarea de API y VPC endpoints en lugar del NAT, el total baja a unos 130 USD al mes. Con carga real, el costo crece sobre todo por las tareas del worker, que escalan hasta 10, y por las ACU de Aurora.
