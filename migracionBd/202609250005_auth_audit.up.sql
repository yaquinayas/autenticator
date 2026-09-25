BEGIN;

CREATE TABLE public.auth_audit_events (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid REFERENCES public.users(id) ON DELETE SET NULL,
    action text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX idx_auth_audit_events_user_id
ON public.auth_audit_events (user_id);

CREATE INDEX idx_auth_audit_events_created_at
ON public.auth_audit_events (created_at DESC);

INSERT INTO public.permissions (name)
VALUES ('audit.read')
ON CONFLICT (name) DO NOTHING;

INSERT INTO public.role_permissions (role_id, permission_id)
SELECT roles.id, permissions.id
FROM public.roles
CROSS JOIN public.permissions
WHERE roles.name = 'admin'
  AND permissions.name = 'audit.read'
ON CONFLICT (role_id, permission_id) DO NOTHING;

COMMIT;
