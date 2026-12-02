-- Add migration script here
ALTER TABLE newsletter_issues
ADD COLUMN user_id uuid NOT NULL REFERENCES users(user_id),
ADD COLUMN sent_at timestamptz;
