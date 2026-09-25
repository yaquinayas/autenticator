BEGIN;

INSERT INTO public.permissions (name)
VALUES
    ('persona.read'),
    ('persona.update'),
    ('movimiento.read'),
    ('movimiento.create'),
    ('prestamo.read'),
    ('prestamo.create'),
    ('prestamo.update')
ON CONFLICT (name) DO NOTHING;

INSERT INTO public.role_permissions (role_id, permission_id)
SELECT roles.id, permissions.id
FROM public.roles
CROSS JOIN public.permissions
WHERE roles.name = 'admin'
  AND permissions.name IN (
      'persona.read',
      'persona.update',
      'movimiento.read',
      'movimiento.create',
      'prestamo.read',
      'prestamo.create',
      'prestamo.update'
  )
ON CONFLICT (role_id, permission_id) DO NOTHING;

COMMIT;
