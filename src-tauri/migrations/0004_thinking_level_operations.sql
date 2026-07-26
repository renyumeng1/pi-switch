DROP INDEX config_operations_status_idx;

ALTER TABLE config_operations RENAME TO config_operations_v3;

CREATE TABLE config_operations (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (
        kind IN (
            'model_switch',
            'thinking_level_update',
            'profile_upsert',
            'profile_delete'
        )
    ),
    scope TEXT NOT NULL CHECK (scope IN ('global', 'project')),
    target_path TEXT NOT NULL,
    backup_path TEXT NOT NULL,
    old_sha256 TEXT NOT NULL,
    new_sha256 TEXT NOT NULL,
    provider TEXT,
    model_id TEXT,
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
    provider, model_id, profile_id, secret_ref_id, status, created_at, completed_at
)
SELECT
    id, kind, scope, target_path, backup_path, old_sha256, new_sha256,
    provider, model_id, profile_id, secret_ref_id, status, created_at, completed_at
FROM config_operations_v3;

DROP TABLE config_operations_v3;

CREATE INDEX config_operations_status_idx
ON config_operations(status, created_at);
