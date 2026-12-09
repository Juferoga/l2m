# Despliegue

Las opciones usan las mismas imágenes y el mismo contrato. Cambia dónde corren. Lo que cuesta cada una está en [Costos](../costos.md).

| Opción | Resumen |
| --- | --- |
| [A. On-premise](../despliegue-onpremise.md) | Balanceador con TLS en DMZ, API y workers en contenedores, MySQL primario y réplica, Valkey con Sentinel, identidad sobre LDAP o AD |
| [B. AWS](../despliegue-cloud-aws.md) | CloudFront, S3 y WAF, ALB, ECS Fargate con el worker escalando por cola, Aurora MySQL y ElastiCache. Terraform en `infra/terraform/` |
| [Oracle Always Free](../despliegue-oracle.md) | Una VM ARM con Compose endurecido, Caddy y oauth2-proxy, Bastion para SSH. Código en `deploy/vm/` e `infra/oracle/` |
| [Google Cloud](../despliegue-gcp.md) | La misma pila de Oracle en una VM amd64 de Compute Engine con MySQL en contenedor, SSH solo por IAP. Terraform en `infra/gcp/` |
| [Google Cloud gestionado](../despliegue-gcp-gestionado.md) | Diseño con balanceador y Cloud Armor, Cloud Run, Cloud SQL y Memorystore. Terraform en `infra/gcp-gestionado/`, validado y sin aplicar |
