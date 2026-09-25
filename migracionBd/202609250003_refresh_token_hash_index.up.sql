CREATE INDEX idx_refresh_tokens_token_hash
ON public.refresh_tokens (token_hash);
