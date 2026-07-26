CREATE TABLE config_operations (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('model_switch')),
    scope TEXT NOT NULL CHECK (scope IN ('global', 'project')),
    target_path TEXT NOT NULL,
    backup_path TEXT NOT NULL,
    old_sha256 TEXT NOT NULL,
    new_sha256 TEXT NOT NULL,
    provider TEXT NOT NULL,
    model_id TEXT NOT NULL,
    status TEXT NOT NULL CHECK (
        status IN ('prepared', 'committed', 'rolled_back', 'recovery_required')
    ),
    created_at TEXT NOT NULL DEFAULT (
        strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
    ),
    completed_at TEXT
) STRICT;

CREATE INDEX config_operations_status_idx
ON config_operations(status, created_at);
