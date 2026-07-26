DROP INDEX config_operations_status_idx;

ALTER TABLE config_operations RENAME TO config_operations_v2;

CREATE TABLE config_operations (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (
        kind IN ('model_switch', 'profile_upsert', 'profile_delete')
    ),
    scope TEXT NOT NULL CHECK (scope IN ('global', 'project')),
    target_path TEXT NOT NULL,
    backup_path TEXT NOT NULL,
    old_sha256 TEXT NOT NULL,
    new_sha256 TEXT NOT NULL,
    provider TEXT NOT NULL,
    model_id TEXT NOT NULL,
    profile_id TEXT,
    secret_ref_id TEXT,
    status TEXT NOT NULL CHECK (
        status IN ('prepared', 'committed', 'rolled_back', 'recovery_required')
    ),
    created_at TEXT NOT NULL DEFAULT (
        strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
    ),
    completed_at TEXT
) STRICT;

INSERT INTO config_operations(
    id, kind, scope, target_path, backup_path, old_sha256, new_sha256,
    provider, model_id, status, created_at, completed_at
)
SELECT
    id, kind, scope, target_path, backup_path, old_sha256, new_sha256,
    provider, model_id, status, created_at, completed_at
FROM config_operations_v2;

DROP TABLE config_operations_v2;

CREATE INDEX config_operations_status_idx
ON config_operations(status, created_at);

CREATE TABLE secret_refs (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('model_api_key')),
    label TEXT NOT NULL,
    present INTEGER NOT NULL CHECK (present IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (
        strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
    ),
    updated_at TEXT NOT NULL DEFAULT (
        strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
    )
) STRICT;

CREATE TABLE model_profiles (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    model_id TEXT NOT NULL,
    secret_ref_id TEXT NOT NULL REFERENCES secret_refs(id) ON DELETE RESTRICT,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    created_at TEXT NOT NULL DEFAULT (
        strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
    ),
    updated_at TEXT NOT NULL DEFAULT (
        strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
    ),
    UNIQUE(provider, model_id)
) STRICT;

CREATE INDEX model_profiles_provider_model_idx
ON model_profiles(provider, model_id);
