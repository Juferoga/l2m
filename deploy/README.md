# deploy

| Carpeta | Qué es |
| --- | --- |
| `vm/` | Pila completa en un solo host con Docker Compose: Caddy, oauth2-proxy, front, API, worker, MySQL, Valkey y Alloy. Sirve para Oracle, Google Cloud u on-premise |
| `local/` | Login con Google sobre el stack local, con Caddy y oauth2-proxy |

```bash
cd deploy/vm && ./preparar.sh && ./desplegar.sh
make login-local
```

Documentación: [despliegue](https://docs.l2m.juferoga.pro/despliegue/), [on-premise](https://docs.l2m.juferoga.pro/despliegue-onpremise/) y [Oracle](https://docs.l2m.juferoga.pro/despliegue-oracle/).
