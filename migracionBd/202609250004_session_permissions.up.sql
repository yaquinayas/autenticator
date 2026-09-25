BEGIN;

INSERT INTO public.permissions (name)
VALUES ('sessions.read'), ('sessions.revoke')
ON CONFLICT (name) DO NOTHING;

INSERT INTO public.role_permissions (role_id, permission_id)
SELECT roles.id, permissions.id
FROM public.roles
CROSS JOIN public.permissions
WHERE roles.name = 'admin'
  AND permissions.name IN ('sessions.read', 'sessions.revoke')
ON CONFLICT (role_id, permission_id) DO NOTHING;

COMMIT;
