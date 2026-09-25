-- DEPRECADO: no aplicar este archivo.
-- Conservado solo como referencia histórica. El esquema vigente de auth usa
-- nombres en inglés y UUID y se define mediante migracionBd/*.up.sql.
-- persona y persona_auth pertenecen al futuro servicio contable; consultar
-- appcontable.txt y examples/persona_auth_backfill.sql.

CREATE TABLE IF NOT EXISTS usuario_sistema (
    id BIGSERIAL PRIMARY KEY,
    id_persona BIGINT, -- FK opcional a tabla persona si se comparte DB
    username VARCHAR(100) UNIQUE NOT NULL,
    email VARCHAR(200) UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT now(),
    last_login TIMESTAMP WITH TIME ZONE,
    failed_attempts INT DEFAULT 0,
    locked_until TIMESTAMP WITH TIME ZONE
);

CREATE INDEX IF NOT EXISTS idx_usuario_username ON usuario_sistema(username);
CREATE INDEX IF NOT EXISTS idx_usuario_email ON usuario_sistema(email);

CREATE TABLE IF NOT EXISTS roles_sistema (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(100) UNIQUE NOT NULL,
    descripcion VARCHAR(255)
);

CREATE TABLE IF NOT EXISTS permiso (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(150) UNIQUE NOT NULL,
    descripcion VARCHAR(255)
);

CREATE TABLE IF NOT EXISTS role_permiso (
    id_role BIGINT NOT NULL REFERENCES roles_sistema(id) ON DELETE CASCADE,
    id_permiso BIGINT NOT NULL REFERENCES permiso(id) ON DELETE CASCADE,
    PRIMARY KEY (id_role, id_permiso)
);

CREATE TABLE IF NOT EXISTS usuario_roles (
    id_usuario BIGINT NOT NULL REFERENCES usuario_sistema(id) ON DELETE CASCADE,
    id_rol BIGINT NOT NULL REFERENCES roles_sistema(id) ON DELETE CASCADE,
    PRIMARY KEY (id_usuario, id_rol)
);

CREATE INDEX IF NOT EXISTS idx_usuario_roles_usuario ON usuario_roles(id_usuario);
CREATE INDEX IF NOT EXISTS idx_role_permiso_role ON role_permiso(id_role);

-- Refresh tokens persistidos (almacenar hash del token)
CREATE TABLE IF NOT EXISTS refresh_tokens (
    id BIGSERIAL PRIMARY KEY,
    id_usuario BIGINT NOT NULL REFERENCES usuario_sistema(id) ON DELETE CASCADE,
    token_hash VARCHAR(255) NOT NULL,
    user_agent VARCHAR(255),
    ip_address VARCHAR(50),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT now(),
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    revoked_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX IF NOT EXISTS idx_refresh_user ON refresh_tokens(id_usuario);

-- Auditoría de acciones de autenticación (login, logout, token_revoke...)
CREATE TABLE IF NOT EXISTS auditoria_auth (
    id BIGSERIAL PRIMARY KEY,
    id_usuario BIGINT REFERENCES usuario_sistema(id),
    accion VARCHAR(100) NOT NULL,
    detalle JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT now(),
    ip_address VARCHAR(50)
);

-- Columnas helper para integrarse con DB contable: se recomienda agregar
-- created_by / updated_by en las tablas transaccionales del servicio contable:
--   ALTER TABLE movimiento ADD COLUMN created_by BIGINT REFERENCES usuario_sistema(id);
--   ALTER TABLE movimiento ADD COLUMN updated_by BIGINT REFERENCES usuario_sistema(id);

-- Opciones adicionales de seguridad
-- 1) Forzar hashing con función segura fuera de DB (almacenar solo password_hash)
-- 2) Mantener claves JWT en secret manager y usar token rotation

-- Índices y performance
CREATE INDEX IF NOT EXISTS idx_usuario_last_login ON usuario_sistema(last_login);

-- Ejemplo de datos iniciales para roles básicos
INSERT INTO roles_sistema (nombre, descripcion)
    VALUES ('ADMIN', 'Administrador del sistema')
    ON CONFLICT (nombre) DO NOTHING;

INSERT INTO roles_sistema (nombre, descripcion)
    VALUES ('OPERADOR', 'Operador de negocio (puede gestionar prestamos y movimientos)')
    ON CONFLICT (nombre) DO NOTHING;

INSERT INTO permiso (nombre, descripcion)
    VALUES ('prestamo:create', 'Crear prestamos') ON CONFLICT (nombre) DO NOTHING;

INSERT INTO permiso (nombre, descripcion)
    VALUES ('prestamo:read', 'Leer prestamos') ON CONFLICT (nombre) DO NOTHING;


-- Fin DDL
