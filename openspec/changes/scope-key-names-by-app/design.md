## Storage

Use SQLite's case-sensitive composite primary key and a unique UUID. A partial unique index covers both NULL and empty application names, matching existing lookups. Create a sibling backup before rebuilding an existing table. Copy ciphertext and metadata and record the version in one transaction. Migrate v1 directly to avoid an intermediate global uniqueness constraint. Mark unsalted legacy rows for the existing re-encryption routine after PIN verification.

## Form

Cancel native submission synchronously. Return a safe duplicate message through the existing command error channel. Retain the draft only in the open modal and discard it on close. Do not include secrets in errors or logs.
