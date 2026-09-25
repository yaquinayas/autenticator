BEGIN;

DELETE FROM public.role_permissions
WHERE role_id IN (
    SELECT id
    FROM public.roles
    WHERE name = 'admin'
);

DELETE FROM public.permissions
WHERE name IN (
    'users.read',
    'users.create',
    'users.delete',
    'users.roles.manage',
    'roles.read',
    'roles.create',
    'roles.update',
    'roles.delete',
    'roles.permissions.manage',
    'permissions.read',
    'permissions.create',
    'permissions.update',
    'permissions.delete'
);

DELETE FROM public.roles
WHERE name IN ('user', 'admin');

COMMIT;
