BEGIN;

DELETE FROM public.role_permissions
WHERE permission_id IN (
    SELECT id
    FROM public.permissions
    WHERE name IN (
        'persona.read',
        'persona.update',
        'movimiento.read',
        'movimiento.create',
        'prestamo.read',
        'prestamo.create',
        'prestamo.update'
    )
);

DELETE FROM public.permissions
WHERE name IN (
    'persona.read',
    'persona.update',
    'movimiento.read',
    'movimiento.create',
    'prestamo.read',
    'prestamo.create',
    'prestamo.update'
);

COMMIT;
