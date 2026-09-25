BEGIN;

DELETE FROM public.role_permissions
WHERE permission_id IN (
    SELECT id FROM public.permissions WHERE name = 'audit.read'
);
DELETE FROM public.permissions WHERE name = 'audit.read';
DROP TABLE IF EXISTS public.auth_audit_events;

COMMIT;
