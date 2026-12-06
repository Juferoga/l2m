# Autenticación y roles

El navegador nunca le dice al API quién es. Caddy le pregunta a oauth2-proxy si la cookie es válida y, si lo es, escribe el correo en `Remote-User`. El API solo cree ese header si la conexión viene de la IP del proxy, y con el correo busca el rol en `app_user`. Endpoints y errores: [contrato](contrato.md). Riesgos: [seguridad](seguridad.md#r10-login-abierto-con-google).

## Flujo

[![Secuencia del login con Google: Caddy, oauth2-proxy, Google y el API](diagramas/secuencia-login-google.svg)](diagramas/secuencia-login-google.svg)

Fuente editable: [`secuencia-login-google.drawio`](diagramas/secuencia-login-google.drawio).

| Pieza | Archivo | Papel |
| --- | --- | --- |
| Caddy | `deploy/vm/Caddyfile` | TLS, borra headers de identidad, `forward_auth`, copia el correo a `Remote-User`, 401 JSON en `/api` y 302 en navegación |
| oauth2-proxy | `deploy/vm/docker-compose.yml` | OIDC con Google, sesión en cookie cifrada, responde 202 o 401 |
| nginx del front | `front/nginx.conf` | Reenvía `/api/` con `Remote-User` |
| API | `Owners`, `TrustedProxies`, `Identities` | Lee `Remote-User` solo desde `HTTP_TRUSTED_PROXIES`; correo en minúsculas, rol, `AUTH_REQUIRED` |
| API | `UserDirectory`, `UserRepository` | Registro automático, `ADMIN_EMAILS`, caché de roles |
| API | `MeController`, `UserController`, `AuthRequiredFilter` | `/api/me`, `/api/users`, 401 global |
| Base | `V8__app_user.sql` | Tabla `app_user` |

Caddy borra `Remote-*` y `X-Auth-Request-*` del cliente antes de todo; si no, cualquiera mandaría `Remote-User: raiz@...` y sería admin. `copy_headers` solo copia lo que llega en la respuesta 202 de oauth2-proxy. La segunda barrera es la IP: quien llegue al API sin pasar por Caddy (otro contenedor, un puerto abierto por error) es anónimo, y con `MIGRADOR_AUTH_REQUIRED=true` recibe 401.

## Cliente OAuth de Google

1. En Google Cloud, crear un proyecto y la pantalla de consentimiento de tipo Externo ("Interno" deja fuera a quien no esté en el Workspace). Dominio autorizado: el de `MIGRADOR_HOST`. Publicarla "En producción"; con solo `openid email profile` Google no exige verificación.
2. Scopes: solo `openid email profile`. El API solo necesita el correo.
3. Credencial de tipo Aplicación web con dos URIs de redirección: `https://DOMINIO/oauth2/callback` y `http://localhost:4180/oauth2/callback`.
4. Guardar fuera del repo, en `~/.config/l2m/secrets.env`:

```bash
GOOGLE_OAUTH_CLIENT_ID=xxxxxxxx.apps.googleusercontent.com
GOOGLE_OAUTH_CLIENT_SECRET=xxxxxxxx
ADMIN_EMAILS=tu.correo@gmail.com
```

`deploy/vm/preparar.sh` genera `.env` (`chmod 600`) con un `OAUTH2_PROXY_COOKIE_SECRET` aleatorio y copia esas variables sin imprimirlas. `desplegar.sh` no despliega si falta alguna.

| Parámetro de oauth2-proxy | Por qué |
| --- | --- |
| `--email-domain=*` | Login abierto a cualquier cuenta de Google |
| `--redirect-url`, `--whitelist-domain=${MIGRADOR_HOST}` | El callback y el `rd` solo apuntan al propio dominio; evita redirecciones abiertas |
| `--upstream=static://202` | No reenvía tráfico, solo responde sí o no a Caddy |
| `--reverse-proxy`, `--trusted-proxy-ip=172.28.20.2` | Acepta `X-Forwarded-*` solo de Caddy |
| `--set-xauthrequest` | Pone el correo en la respuesta 202 |
| `--cookie-secure`, `--cookie-httponly`, `--cookie-samesite=lax`, `--cookie-expire=8h` | Solo HTTPS, invisible para JavaScript, no viaja en POST de otros sitios |
| `--skip-provider-button`, `--approval-prompt=auto` | Va directo a Google y no pide consentimiento en cada login |

Imagen fijada: `quay.io/oauth2-proxy/oauth2-proxy:v7.15.6`.

Authelia queda como perfil opcional para usuarios fijos con contraseña: `AUTH_PROVIDER=authelia ./preparar.sh`, y el Caddyfile importa `auth_authelia` en lugar de `auth_oauth2`. `Remote-User` pasa a ser el nombre de usuario; los roles funcionan igual. Las variables de Google siguen siendo obligatorias (con valores de relleno basta) porque oauth2-proxy está en el Compose base.

## Sesión

El primer `GET /api/me` registra al usuario con el rol por defecto (`migrador`). El front oculta o deshabilita opciones según `role`, pero el API decide en cada petición. La cookie vence a las 8 h; una llamada a `/api` sin cookie recibe 401 `unauthenticated` y el front navega a `/oauth2/start?rd=<ruta>`. `/oauth2/sign_out` borra la cookie de oauth2-proxy; la sesión de Google sigue abierta.

## Roles

| Rol | Crear | Ver lo suyo | Ver todo (`scope=all`) | Usuarios |
| --- | --- | --- | --- | --- |
| `migrador` | sí | sí | 403 | 403 |
| `auditor` | 403 | sí | sí, solo lectura | 403 |
| `admin` | sí | sí | sí | sí |

- Los correos de `ADMIN_EMAILS` son admin desde su primer login y no se pueden bajar (409 `admin_pinned`). Para quitarle el rol a uno, sacarlo de la variable, redesplegar y cambiarlo desde otro admin.
- Nunca queda el sistema sin admin (409 `last_admin`).
- Un usuario aparece en la lista después de su primer login; antes, `PUT` responde 404.

Se cambia desde la página Usuarios o con `curl` y la cookie del admin:

```bash
curl -s -b "_l2m_auth=<cookie>" -X PUT -H 'Content-Type: application/json' \
  -d '{"role":"auditor"}' https://DOMINIO/api/users/ana@example.com/role
```

El cambio aplica desde la siguiente petición en la misma réplica y en máximo `MIGRADOR_ROLE_CACHE_TTL` segundos (15, tope 30) en las demás. No hace falta cerrar sesión: la cookie dice quién es, el rol lo decide el API. Cada cambio queda en el log (`audit role_changed actor=... user=... from=... to=...`) y en `migrador_role_changes_total`.

Si se pierde todo acceso de admin, lo más simple es agregar el correo a `ADMIN_EMAILS` y redesplegar. En último caso:

```sql
UPDATE app_user SET role = 'admin', updated_by = 'manual', updated_at = NOW(3) WHERE email = 'tu.correo@gmail.com';
```

## Roles sin Google

Sin proxy todos son `anonymous` con `MIGRADOR_ANONYMOUS_ROLE` (`migrador`). Para probar roles sin Google se simula el proxy, porque el API confía en `127.0.0.1` por defecto:

```bash
ADMIN_EMAILS=raiz@ejemplo.test ./mvnw quarkus:dev
curl -s -H 'Remote-User: raiz@ejemplo.test' localhost:8080/api/me
curl -s -X PUT -H 'Remote-User: raiz@ejemplo.test' -H 'Content-Type: application/json' \
  -d '{"role":"auditor"}' localhost:8080/api/users/ana@ejemplo.test/role
curl -s -H 'Remote-User: ana@ejemplo.test' -H 'Content-Type: application/json' \
  -d '{"sourceLanguage":"cobol","targetLanguage":"java","code":"X"}' localhost:8080/api/migrations
```

La última responde 403.

## En local

El perfil `auth` del `docker-compose.yml` de la raíz repite la cadena de producción: un Caddy en `127.0.0.1:4180` con `deploy/local/Caddyfile` borra los headers de identidad, consulta a oauth2-proxy con `forward_auth` y copia el correo a `Remote-User`; el front y el API son los del perfil `app`. Usa el mismo `~/.config/l2m/secrets.env` que el despliegue.

```bash
make login-local
```

Abrir `http://localhost:4180`. Para bajarlo: `make login-local-down`.

`deploy/local/login.sh` toma solo `GOOGLE_OAUTH_CLIENT_ID`, `GOOGLE_OAUTH_CLIENT_SECRET` y `ADMIN_EMAILS` del archivo, sin imprimirlos, pone `MIGRADOR_AUTH_REQUIRED=true` y guarda una clave de cookie aleatoria en `~/.config/l2m/local-cookie-secret`. No usa `docker compose --env-file` con ese archivo porque también trae `DOMAIN`, `AUDIT_HASH_KEY` y otras variables de producción que pisarían los valores locales. Si el puerto 8080 está ocupado, el API se publica en `127.0.0.1:18080`.

| Diferencia con producción | Por qué |
| --- | --- |
| HTTP, `--cookie-secure=false` | No hay TLS en `localhost` |
| `--redirect-url=http://localhost:4180/oauth2/callback`, `--whitelist-domain=localhost:4180` | Es la segunda URI registrada en el cliente de Google |
| Caddy en `172.29.0.20`, oauth2-proxy en `172.29.0.21` | `--trusted-proxy-ip` apunta al Caddy local; el API sigue confiando solo en el front (`172.29.0.10`) |

Si Google responde `redirect_uri_mismatch`, falta `http://localhost:4180/oauth2/callback` en el cliente OAuth. El front sigue publicado en `127.0.0.1:8088` sin login; por ahí el navegador puede mandar `Remote-User` y el front lo reenvía, así que las pruebas de login van por el 4180.

## Prueba de punta a punta

En el servidor de pruebas se levantó el Compose y el Caddyfile de `deploy/vm/` con un override: oauth2-proxy se reemplazó en la ruta de Caddy por un stub (otro Caddy que responde 202 con el correo de una cookie `stub_user`, o 401), el oauth2-proxy real quedó corriendo para verificar su configuración, y el front fue un nginx con `front/nginx.conf`.

```caddyfile
{
	admin off
	auto_https off
}

:4180 {
	@signed {
		path /oauth2/auth
		header_regexp user Cookie stub_user=([a-z0-9.@+-]+)
	}
	handle @signed {
		header X-Auth-Request-Email {re.user.1}
		respond 202
	}
	handle /oauth2/auth {
		respond 401
	}
	handle {
		respond "stub oauth2" 200
	}
}
```

| Caso | Resultado |
| --- | --- |
| `/api/me` sin sesión | 401 `unauthenticated` desde Caddy |
| `/historial` sin sesión | 302 a `/oauth2/start?rd=/historial` |
| Primer login | `raiz` queda `admin` (está en `ADMIN_EMAILS`) y `ana` `migrador` |
| `ana` pide `/api/users` o `scope=all` | 403 |
| El admin pasa a `ana` a `auditor` y ella intenta crear | 403 en la petición siguiente |
| Bajar a `raiz` | 409 `admin_pinned` |
| `ana` manda `Remote-User` y `X-Auth-Request-Email` falsos | Sigue siendo `ana` |
| Otro contenedor llama al API directo con `Remote-User` | 401 |
| oauth2-proxy real | Arranca sin avisos y redirige a Google con el scope y `redirect_uri` correctos |
| Insertar `Mayus@x.test` en MySQL | Falla por `ck_app_user_email_lower` |

Pruebas automáticas en `api/src/test/`: `UserRepositoryTest`, `UserDirectoryTest` (registro, bootstrap de admins, TTL de la caché, `admin_pinned`, `last_admin`), `IdentitiesTest` (header falso desde IP no confiable, `scope=all` por rol), `AuthHttpTest` (cada rol en cada endpoint) y `AuthRequiredHttpTest` (401 en todo `/api`, `/health` abierto).
