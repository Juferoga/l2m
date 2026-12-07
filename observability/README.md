# observability

| Carpeta | Qué es |
| --- | --- |
| `local/` | Prometheus (`prometheus.yml` para el stack en Compose, `prometheus-host.yml` para procesos en el host), sus alertas y Grafana con su dashboard, para el stack de desarrollo |
| `cloud/` | Configuración de Grafana Alloy, dashboards y alertas de Grafana Cloud, y `importar.sh` para subirlos |

```bash
docker compose up -d
observability/cloud/importar.sh
```

Prometheus lee las métricas de los contenedores `api` y `worker` (perfil `app`). Si el API o el worker corren en el host (`quarkus dev`, `cargo run`), usa `L2M_PROMETHEUS_CONFIG=prometheus-host.yml docker compose up -d prometheus`.

Con el stack local, Grafana queda en http://localhost:3000/d/migrador. Documentación: [observabilidad](https://docs.l2m.juferoga.pro/observabilidad/).
