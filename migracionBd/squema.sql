-- Esquema y datos exportados de la BD de .env el 2026-09-17.
-- Incluye hashes de contraseñas y tokens, según autorización del usuario.
BEGIN;

CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE IF NOT EXISTS public.users (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    email varchar(255) NOT NULL,
    password_hash text NOT NULL,
    created_at timestamptz DEFAULT now() NOT NULL,
    CONSTRAINT users_email_key UNIQUE (email),
    CONSTRAINT users_pkey PRIMARY KEY (id)
);

CREATE TABLE IF NOT EXISTS public.roles (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    name text NOT NULL,
    CONSTRAINT roles_name_key UNIQUE (name),
    CONSTRAINT roles_pkey PRIMARY KEY (id)
);

CREATE TABLE IF NOT EXISTS public.permissions (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    name text NOT NULL,
    CONSTRAINT permissions_name_key UNIQUE (name),
    CONSTRAINT permissions_pkey PRIMARY KEY (id)
);

CREATE INDEX IF NOT EXISTS idx_permissions_name ON public.permissions USING btree (name);

CREATE TABLE IF NOT EXISTS public.user_roles (
    user_id uuid NOT NULL,
    role_id uuid NOT NULL,
    CONSTRAINT user_roles_pkey PRIMARY KEY (user_id, role_id),
    CONSTRAINT user_roles_role_id_fkey FOREIGN KEY (role_id) REFERENCES public.roles(id) ON DELETE CASCADE,
    CONSTRAINT user_roles_user_id_fkey FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_user_roles_user_id ON public.user_roles USING btree (user_id);

CREATE TABLE IF NOT EXISTS public.role_permissions (
    role_id uuid NOT NULL,
    permission_id uuid NOT NULL,
    CONSTRAINT role_permissions_pkey PRIMARY KEY (role_id, permission_id),
    CONSTRAINT role_permissions_permission_id_fkey FOREIGN KEY (permission_id) REFERENCES public.permissions(id) ON DELETE CASCADE,
    CONSTRAINT role_permissions_role_id_fkey FOREIGN KEY (role_id) REFERENCES public.roles(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_role_permissions_role_id ON public.role_permissions USING btree (role_id);

CREATE TABLE IF NOT EXISTS public.refresh_tokens (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    user_id uuid NOT NULL,
    token_hash text NOT NULL,
    expires_at timestamptz NOT NULL,
    is_revoked bool DEFAULT false NOT NULL,
    created_at timestamptz DEFAULT now() NOT NULL,
    CONSTRAINT refresh_tokens_pkey PRIMARY KEY (id),
    CONSTRAINT refresh_tokens_user_id_fkey FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_refresh_tokens_expires_at ON public.refresh_tokens USING btree (expires_at);
CREATE INDEX IF NOT EXISTS idx_refresh_tokens_user_id ON public.refresh_tokens USING btree (user_id);

CREATE TABLE IF NOT EXISTS public.activities (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    user_id uuid,
    name varchar(255) NOT NULL,
    description text,
    category varchar(50),
    duration integer,
    created_at timestamp DEFAULT now(),
    CONSTRAINT activities_pkey PRIMARY KEY (id),
    CONSTRAINT activities_user_id_fkey FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE
);

-- Datos de todas las tablas, ordenados por sus dependencias.
-- Conserva UUID, hashes, fechas y estados de la base de origen.

-- users: 2 registros.
INSERT INTO public.users (id, email, password_hash, created_at) VALUES ('fc3ef3a8-ca89-4377-9320-44f6c60be991', 'yefersonqj@gmail.com', '$argon2id$v=19$m=19456,t=2,p=1$uAREsjSopwhygp43pEBr8Q$ZXXHZJbZyjMjG5dUPK36WQdj+neCuwWF1JIGMLwk+ks', '2026-04-28 18:06:03.497987-05') ON CONFLICT DO NOTHING;
INSERT INTO public.users (id, email, password_hash, created_at) VALUES ('02ef0457-1a65-49e7-a4a1-85667ad248f3', 'msolarte@unicauca.edu.co', '$argon2id$v=19$m=19456,t=2,p=1$4pgq+nJHDmiE9V6gkH3gWw$CIcBazoLGTYtylPU4bUiNV6mxZAhk+VQhFX+VCXVpiA', '2026-06-17 23:57:54.712084-05') ON CONFLICT DO NOTHING;

-- roles: 3 registros.
INSERT INTO public.roles (id, name) VALUES ('d2141fb6-d803-4c73-b315-96c1d46bc412', 'user') ON CONFLICT DO NOTHING;
INSERT INTO public.roles (id, name) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'admin') ON CONFLICT DO NOTHING;
INSERT INTO public.roles (id, name) VALUES ('ca06ed0e-0615-4a6a-8379-bd00291ff203', 'teacher') ON CONFLICT DO NOTHING;

-- permissions: 15 registros.
INSERT INTO public.permissions (id, name) VALUES ('e5c48776-8171-43a1-a43d-72db3d8ebea7', 'users.read') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('8f58de36-67d1-49e1-895d-1b13806b639d', 'users.create') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('dc1488be-53f4-4b56-9ada-c78c8b095b59', 'users.delete') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('61817bfd-4f48-4084-ba52-c6edb040d9f7', 'activitytracking.teacher') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('3306fb9e-0ec3-4acd-9ca1-b21a8ed388ff', 'activitytracking.admin') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('3323baab-f640-4782-8daa-dea4ce72ae06', 'users.roles.manage') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('38d2575a-b35f-4345-acc0-cc0d1b6ea33f', 'roles.read') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('c5ec6d7b-6216-4b31-80df-7adbf4a45734', 'roles.create') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('f6c181b5-1bfa-41d0-99ed-f4602ecd7cbe', 'roles.update') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('50bc4ba6-549f-4875-ba59-c5a753a5856d', 'roles.delete') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('11d16237-99dd-416c-a5b5-e6fc9e8f8f15', 'roles.permissions.manage') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('37bcf1e8-973b-4d7b-973e-e578da0e0c05', 'permissions.read') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('e210f3e5-5a84-4e42-978d-f42b51cd2c9a', 'permissions.create') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('db426c2f-cd70-45b2-a19f-df7d4e87ff28', 'permissions.update') ON CONFLICT DO NOTHING;
INSERT INTO public.permissions (id, name) VALUES ('cb54f9d3-6251-47f4-bf2c-33fd71621e4f', 'permissions.delete') ON CONFLICT DO NOTHING;

-- user_roles: 3 registros.
INSERT INTO public.user_roles (user_id, role_id) VALUES ('02ef0457-1a65-49e7-a4a1-85667ad248f3', 'd2141fb6-d803-4c73-b315-96c1d46bc412') ON CONFLICT DO NOTHING;
INSERT INTO public.user_roles (user_id, role_id) VALUES ('fc3ef3a8-ca89-4377-9320-44f6c60be991', 'ca06ed0e-0615-4a6a-8379-bd00291ff203') ON CONFLICT DO NOTHING;
INSERT INTO public.user_roles (user_id, role_id) VALUES ('fc3ef3a8-ca89-4377-9320-44f6c60be991', 'aec2e42b-8ab0-4b20-aa4a-48529eb6106b') ON CONFLICT DO NOTHING;

-- role_permissions: 15 registros.
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'e5c48776-8171-43a1-a43d-72db3d8ebea7') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', '8f58de36-67d1-49e1-895d-1b13806b639d') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'dc1488be-53f4-4b56-9ada-c78c8b095b59') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('ca06ed0e-0615-4a6a-8379-bd00291ff203', '61817bfd-4f48-4084-ba52-c6edb040d9f7') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', '3306fb9e-0ec3-4acd-9ca1-b21a8ed388ff') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', '3323baab-f640-4782-8daa-dea4ce72ae06') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', '38d2575a-b35f-4345-acc0-cc0d1b6ea33f') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'c5ec6d7b-6216-4b31-80df-7adbf4a45734') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'f6c181b5-1bfa-41d0-99ed-f4602ecd7cbe') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', '50bc4ba6-549f-4875-ba59-c5a753a5856d') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', '11d16237-99dd-416c-a5b5-e6fc9e8f8f15') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', '37bcf1e8-973b-4d7b-973e-e578da0e0c05') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'e210f3e5-5a84-4e42-978d-f42b51cd2c9a') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'db426c2f-cd70-45b2-a19f-df7d4e87ff28') ON CONFLICT DO NOTHING;
INSERT INTO public.role_permissions (role_id, permission_id) VALUES ('aec2e42b-8ab0-4b20-aa4a-48529eb6106b', 'cb54f9d3-6251-47f4-bf2c-33fd71621e4f') ON CONFLICT DO NOTHING;

-- activities: 0 registros.

-- refresh_tokens: 0 registros.

COMMIT;
