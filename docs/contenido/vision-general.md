# Visión general

Legacy2Modern traduce programas COBOL y Delphi a Java Spring Boot, Node.js, Python, Go o Rust, por archivo o como proyecto `.zip`. Trata la entrada como texto: no la compila ni la ejecuta. Los datos y ejemplos son ficticios.

Quién lo usa y con qué servicios se conecta:

[![Diagrama de contexto: Legacy2Modern al centro, las personas que lo usan y los servicios externos Google, Mailtrap, Grafana Cloud y GitHub; corre en Google Cloud y Oracle queda con la infraestructura creada, sin uso](diagramas/contexto.svg)](diagramas/contexto.svg)

Fuente editable: [`contexto.drawio`](diagramas/contexto.drawio).

## En video

!!! info "Demo en video"
    Dos versiones en YouTube: 6 minutos con lo esencial y 15 minutos con todo el recorrido (app, arquitectura, pruebas, producción y decisiones). Las dos están en [video.juferoga.pro](https://video.juferoga.pro).

## Cómo funciona

1. **Entrada.** Pegas un programa o subes un proyecto. En modo proyecto se resuelven `COPY`, `CALL` y `uses` entre módulos.
2. **Traducción.** El API encola el trabajo y el worker en Rust lo pasa por el motor: parser, una IR común y un emisor por destino, con reglas versionadas.
3. **Reporte.** Las reglas aplicadas, los warnings y la cobertura. Cada regla y cada warning señalan las líneas del original donde ocurren, y lo que no se traduce queda en la salida como `TODO(legacy2modern)` con su número de línea. No hay un mapa de cada línea generada a su origen.

## Probarlo en local

```bash
docker compose --profile app up -d --build
```

La interfaz queda en `http://localhost:8088` y la salud del API en `http://localhost:8080/health`.

Con login de Google, como en producción, `make login-local` y abrir `http://localhost:4180`. Necesita `~/.config/l2m/secrets.env`; detalles en [Autenticación](autenticacion.md#en-local).

## Adónde seguir

| Si quieres | Lee |
| --- | --- |
| Ver las piezas y cómo se hablan | [Arquitectura](arquitectura.md) |
| Saber qué traduce y cómo | [Motor y reglas](motor.md) |
| Integrarte con el API | [Contrato](contrato.md) y [Swagger](api/index.md) |
| Desplegarlo | [Despliegue](despliegue/index.md) y [costos](costos.md) |
| Revisar la evidencia | [Pruebas y calidad](pruebas/index.md) |
