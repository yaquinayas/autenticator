ALTER TABLE public.users
DROP CONSTRAINT IF EXISTS users_failed_attempts_nonnegative,
DROP COLUMN IF EXISTS locked_until,
DROP COLUMN IF EXISTS failed_attempts;
