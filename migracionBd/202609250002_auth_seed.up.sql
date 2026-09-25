BEGIN;

INSERT INTO public.roles (name)
VALUES ('user'), ('admin')
ON CONFLICT (name) DO NOTHING;

INSERT INTO public.permissions (name)
VALUES
    ('users.read'),
    ('users.create'),
    ('users.delete'),
    ('users.roles.manage'),
    ('roles.read'),
    ('roles.create'),
    ('roles.update'),
    ('roles.delete'),
    ('roles.permissions.manage'),
    ('permissions.read'),
    ('permissions.create'),
    ('permissions.update'),
    ('permissions.delete')
ON CONFLICT (name) DO NOTHING;

INSERT INTO public.role_permissions (role_id, permission_id)
SELECT roles.id, permissions.id
FROM public.roles
CROSS JOIN public.permissions
WHERE roles.name = 'admin'
ON CONFLICT (role_id, permission_id) DO NOTHING;

COMMIT;
