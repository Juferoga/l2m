# infra

Terraform de la infraestructura en la nube.

| Carpeta | Destino |
| --- | --- |
| `terraform/` | AWS: ECS Fargate, Aurora, ElastiCache y CloudWatch |
| `oracle/` | Oracle Cloud Always Free: VM A1, Bastion, HeatWave opcional y bucket de respaldos |
| `gcp/` | Google Cloud: VM de Compute Engine |
| `gcp-gestionado/` | Google Cloud con servicios administrados: Cloud Run, Cloud SQL y Memorystore. Diseño validado, sin aplicar |

```bash
cd infra/oracle && cp terraform.tfvars.example terraform.tfvars && terraform init && terraform plan
```

Las VM de Oracle y Google Cloud arrancan `deploy/vm/` con cloud-init. Documentación: [despliegue](https://docs.l2m.juferoga.pro/despliegue/), [AWS](https://docs.l2m.juferoga.pro/despliegue-cloud-aws/), [Oracle](https://docs.l2m.juferoga.pro/despliegue-oracle/) y [Google Cloud](https://docs.l2m.juferoga.pro/despliegue-gcp/) y [Google Cloud gestionado](https://docs.l2m.juferoga.pro/despliegue-gcp-gestionado/).
