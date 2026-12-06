-- Add migration script here
ALTER TABLE idempotency
ADD CONSTRAINT idempotency_key_unique
UNIQUE (idempotency_key);
