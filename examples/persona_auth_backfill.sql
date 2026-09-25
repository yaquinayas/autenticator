-- Ejecutar en la base del servicio contable, no en auth_service_dev.
-- Variables psql requeridas:
--   \set persona_id 123
--   \set auth_user_id '00000000-0000-0000-0000-000000000000'

BEGIN;

INSERT INTO persona_auth (id_persona, auth_user_id, created_at)
SELECT :'persona_id'::bigint, :'auth_user_id'::uuid, now()
WHERE EXISTS (
    SELECT 1 FROM persona WHERE id = :'persona_id'::bigint
)
ON CONFLICT (id_persona)
DO UPDATE SET auth_user_id = EXCLUDED.auth_user_id;

COMMIT;
