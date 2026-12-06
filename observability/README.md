# observability

| Carpeta | Qué es |
| --- | --- |
| `local/` | Prometheus, sus alertas y Grafana con su dashboard, para el stack de desarrollo |
| `cloud/` | Configuración de Grafana Alloy, dashboards y alertas de Grafana Cloud, y `importar.sh` para subirlos |

```bash
docker compose up -d
observability/cloud/importar.sh
```

Con el stack local, Grafana queda en http://localhost:3000/d/migrador. Documentación: [observabilidad](https://docs.l2m.juferoga.pro/observabilidad/).
