# authserviceb

Servicio de autenticación y autorización para la futura API contable.

## Base de desarrollo

La base local es `auth_service_dev`. Las migraciones se aplican en orden:

```sh
psql "$DATABASE_URL" -f migracionBd/202609250001_auth_schema.up.sql
psql "$DATABASE_URL" -f migracionBd/202609250002_auth_seed.up.sql
psql "$DATABASE_URL" -f migracionBd/202609250003_refresh_token_hash_index.up.sql
psql "$DATABASE_URL" -f migracionBd/202609250004_session_permissions.up.sql
psql "$DATABASE_URL" -f migracionBd/202609250005_auth_audit.up.sql
psql "$DATABASE_URL" -f migracionBd/202609250006_login_lockout.up.sql
```

Para rollback, ejecutar los archivos `.down.sql` en orden inverso.

## Configuración

Variables obligatorias:

- `DATABASE_URL`
- `JWT_PRIVATE_PEM_PATH`
- `JWT_PUBLIC_PEM_PATH`
- `JWT_KID`

Variables con valores predeterminados:

- `JWT_EXP_SECONDS=3600`
- `JWT_REF_EXP_SECONDS=604800`
- `LOGIN_MAX_FAILED_ATTEMPTS=5`
- `LOGIN_LOCK_SECONDS=900`

Las claves privadas y credenciales no deben almacenarse en Git. En producción,
el entorno de ejecución debe inyectarlas desde Secret Manager. TLS debe terminar
en el balanceador o plataforma y PostgreSQL debe exigir `sslmode=require`.

## Endpoints principales

- `POST /auth/api/register`
- `POST /auth/api/login`
- `POST /auth/api/refresh`
- `POST /auth/api/logout`
- `GET /auth/api/me`
- `GET /auth/api/.well-known/jwks.json`
- `GET /auth/api/admin/users`
- `GET /auth/api/admin/roles`
- `GET /auth/api/admin/permissions`
- `GET /auth/api/admin/sessions`
- `DELETE /auth/api/admin/sessions/{session_id}`
- `GET /auth/api/admin/audit-events`

`refresh` rota el refresh token. El token anterior deja de ser válido. `logout`
revoca el refresh token recibido.

## Prueba con Postman

1. Ejecutar el servicio con `DATABASE_URL` apuntando a `auth_service_dev`.
2. Crear una cuenta mediante `POST /auth/api/register`.
3. Asignar el rol `admin` directamente una sola vez en desarrollo:

```sql
INSERT INTO user_roles (user_id, role_id)
SELECT users.id, roles.id
FROM users CROSS JOIN roles
WHERE users.email = 'admin@example.com' AND roles.name = 'admin'
ON CONFLICT DO NOTHING;
```

4. Iniciar sesión nuevamente para recibir los permisos administrativos en el JWT.
5. Enviar `Authorization: Bearer <access_token>` a rutas protegidas.

## Contrato con el servicio contable

El servicio contable valida localmente access tokens RS256 usando JWKS. Debe
comprobar firma, expiración, audiencia `authClients`, tipo `access` y el permiso
requerido dentro de `perms`.

Ejemplos de policy:

- `prestamo:create` para crear préstamos.
- `prestamo:read` para consultar préstamos.
- `movimiento:create` para registrar movimientos.

`persona` pertenece a contabilidad. La tabla contable `persona_auth` guarda la
asociación con `users.id`; no existe FK entre servicios. El ejemplo de backfill
está en `examples/persona_auth_backfill.sql`.

## Validación

```sh
cargo test
DATABASE_URL=<auth_service_dev_url> cargo test admin_management_end_to_end -- --ignored
```

## Operación e incidentes

- Clave JWT comprometida: publicar una clave con nuevo `JWT_KID`, desplegarla,
  revocar sesiones activas y retirar la clave anterior tras expirar los access tokens.
- Credencial de base comprometida: rotarla en PostgreSQL y Secret Manager,
  desplegar y verificar `/health/ping`.
- Abuso de login: revisar `auth_audit_events`, ajustar los límites y revocar sesiones.
- Caída de auth: los access tokens existentes siguen verificándose mediante la
  clave pública; login y refresh permanecen indisponibles hasta recuperar el servicio.

## Pendientes externos

- Implementar el middleware y las tablas transaccionales en el servicio contable.
- Ejecutar E2E entre ambos servicios.
- Configurar Secret Manager, TLS y rotación en la plataforma destino.
- Definir verificación de correo y MFA con proveedor/canal confirmado.
- Ejecutar pruebas de penetración en el entorno desplegado.
