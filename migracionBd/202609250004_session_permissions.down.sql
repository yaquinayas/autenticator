BEGIN;

DELETE FROM public.role_permissions
WHERE permission_id IN (
    SELECT id
    FROM public.permissions
    WHERE name IN ('sessions.read', 'sessions.revoke')
);

DELETE FROM public.permissions
WHERE name IN ('sessions.read', 'sessions.revoke');

COMMIT;
