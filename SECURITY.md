# Política de seguridad

## Versiones con soporte

| Versión | Soporte |
| --- | --- |
| 1.1.x | Sí |
| < 1.1 | No |

Los arreglos de seguridad salen en una versión de parche de la última línea (1.1.x). La instancia pública, https://l2m.juferoga.pro, despliega siempre el último release.

## Cómo reportar una vulnerabilidad

No abras un issue público. Usa el reporte privado de GitHub:

1. Entra a la pestaña **Security** del repositorio.
2. Pulsa **Report a vulnerability** (o ve directo a https://github.com/Juferoga/l2m/security/advisories/new).
3. Describe el fallo, la versión o el commit, los pasos para reproducirlo y el impacto que esperas.

El reporte solo lo ven quien lo envía y quien mantiene el repositorio. Si el arreglo lo amerita, se publica un aviso de seguridad con crédito para quien reportó, salvo que prefiera no aparecer.

Si encuentras un secreto expuesto (token, clave o contraseña), repórtalo por la misma vía aunque parezca inválido.

## Qué esperar

Es un proyecto personal con una sola persona a cargo, así que los tiempos son un objetivo, no una garantía:

- Acuse de recibo en unos 5 días hábiles.
- Una primera evaluación (si se confirma y qué tan grave es) en unas 2 semanas.
- Los fallos confirmados se corrigen en una versión de parche; los graves van primero.

## Alcance

Entran el motor (`worker/`), el API (`api/`), el front (`front/`), las imágenes publicadas en GHCR y la configuración de despliegue del repositorio (`deploy/`, `infra/`). Los servicios de terceros (Google, Mailtrap, Grafana Cloud, GitHub) se reportan a cada proveedor.

Las pruebas contra la instancia pública deben ser moderadas: nada de carga sostenida, ni acceso a datos de otros usuarios más allá de lo necesario para demostrar el fallo.

## Más información

El modelo de amenazas, los riesgos y sus mitigaciones están en [Seguridad](docs/contenido/seguridad.md) (también en https://docs.l2m.juferoga.pro/seguridad/).
