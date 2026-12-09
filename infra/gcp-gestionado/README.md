# infra/gcp-gestionado

Terraform de Legacy2Modern sobre servicios administrados de Google Cloud: balanceador HTTPS global con Cloud Armor, Cloud Run, Cloud SQL para MySQL 8.4, Memorystore for Valkey y Secret Manager. Es el diseño objetivo de [Google Cloud gestionado](https://docs.l2m.juferoga.pro/despliegue-gcp-gestionado/). Producción sigue en la VM de [`../gcp/`](../gcp/). Pasa `terraform validate`; no se ha aplicado en una cuenta real.

| Archivo | Contenido |
| --- | --- |
| `services.tf` | APIs del proyecto |
| `network.tf` | VPC, subred de Cloud Run, acceso privado a servicios (Cloud SQL), política de Private Service Connect (Memorystore), firewall de salida |
| `data.tf` | Artifact Registry, Cloud SQL, Memorystore y Secret Manager |
| `run.tf` | Servicio `app` (edge, oauth2-proxy, front, API y Alloy) y pool del worker |
| `edge.tf` | IP global, certificado administrado, Cloud Armor, backend con NEG serverless y redirección de HTTP |
| `observability.tf` | Alertas de Cloud Monitoring |
| `edge/` | `Caddyfile` y `Dockerfile` de la imagen `edge` |

```bash
cp terraform.tfvars.example terraform.tfvars
terraform init
terraform validate
```

Guía de puesta en marcha, costos y pendientes en [la página de despliegue](../../docs/contenido/despliegue-gcp-gestionado.md). El estado contiene las contraseñas generadas y los secretos de las variables: usa un backend remoto cifrado (por ejemplo un bucket de Cloud Storage) y no lo subas al repositorio.
