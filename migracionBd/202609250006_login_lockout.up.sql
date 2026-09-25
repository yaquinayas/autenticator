ALTER TABLE public.users
ADD COLUMN failed_attempts integer NOT NULL DEFAULT 0,
ADD COLUMN locked_until timestamptz;

ALTER TABLE public.users
ADD CONSTRAINT users_failed_attempts_nonnegative CHECK (failed_attempts >= 0);
