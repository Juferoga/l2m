# api

API en Java 21 y Quarkus. Valida cada solicitud, revisa la caché de resultados, guarda el job y su outbox en una transacción en MySQL y publica en Valkey para el worker. También resuelve identidad y roles, envía correos y aplica las migraciones con Flyway.

```bash
docker compose up -d
cd api && ./mvnw quarkus:dev
```

Pruebas: `cd api && ./mvnw test`.

Documentación: [contrato](https://docs.l2m.juferoga.pro/contrato/), [Swagger](https://docs.l2m.juferoga.pro/api/) y [autenticación](https://docs.l2m.juferoga.pro/autenticacion/).
