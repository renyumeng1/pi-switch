use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use rusqlite::{Connection, OptionalExtension, Transaction};
use thiserror::Error;

const CURRENT_SCHEMA_VERSION: u32 = 4;
const MIGRATION_0001: &str = include_str!("../../../migrations/0001_foundation.sql");
const MIGRATION_0002: &str = include_str!("../../../migrations/0002_config_operations.sql");
const MIGRATION_0003: &str = include_str!("../../../migrations/0003_model_profiles.sql");
const MIGRATION_0004: &str = include_str!("../../../migrations/0004_thinking_level_operations.sql");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelProfileRecord {
    pub id: String,
    pub provider: String,
    pub model_id: String,
    pub secret_ref_id: String,
    pub sort_order: u32,
    pub secret_present: bool,
}

pub struct NewConfigOperation<'a> {
    pub id: &'a str,
    pub kind: &'a str,
    pub scope: &'a str,
    pub target_path: &'a Path,
    pub backup_path: &'a Path,
    pub old_sha256: &'a str,
    pub new_sha256: &'a str,
    pub provider: Option<&'a str>,
    pub model_id: Option<&'a str>,
    pub profile_id: Option<&'a str>,
    pub secret_ref_id: Option<&'a str>,
}

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("database operation failed")]
    Sqlite(#[source] rusqlite::Error),
    #[error("database directory could not be created")]
    Directory(#[source] std::io::Error),
    #[error("database schema {found} is newer than supported schema {supported}")]
    FutureSchema { found: u32, supported: u32 },
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

pub struct Database {
    connection: Connection,
    path: PathBuf,
}

impl Database {
    /// Open an application-owned `SQLite` database and apply append-only migrations.
    ///
    /// # Errors
    ///
    /// Returns an error when the directory/database cannot be opened, migration
    /// fails, or the database was created by a newer application schema.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(DatabaseError::Directory)?;
        }

        let connection = Connection::open(&path)?;
        Self::configure(&connection, true)?;
        let mut database = Self { connection, path };
        database.apply_migrations()?;
        Ok(database)
    }

    #[cfg(test)]
    fn in_memory() -> Result<Self, DatabaseError> {
        let connection = Connection::open_in_memory()?;
        Self::configure(&connection, false)?;
        let mut database = Self {
            connection,
            path: PathBuf::from(":memory:"),
        };
        database.apply_migrations()?;
        Ok(database)
    }

    fn configure(connection: &Connection, persistent: bool) -> Result<(), DatabaseError> {
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        if persistent {
            connection.pragma_update(None, "journal_mode", "WAL")?;
        }
        Ok(())
    }

    fn apply_migrations(&mut self) -> Result<(), DatabaseError> {
        let current = read_schema_version(&self.connection)?;
        if current > CURRENT_SCHEMA_VERSION {
            return Err(DatabaseError::FutureSchema {
                found: current,
                supported: CURRENT_SCHEMA_VERSION,
            });
        }

        if current < 1 {
            apply_migration(&mut self.connection, 1, MIGRATION_0001)?;
        }
        if current < 2 {
            apply_migration(&mut self.connection, 2, MIGRATION_0002)?;
        }
        if current < 3 {
            apply_migration(&mut self.connection, 3, MIGRATION_0003)?;
        }
        if current < 4 {
            apply_migration(&mut self.connection, 4, MIGRATION_0004)?;
        }
        Ok(())
    }

    /// Read the current application schema version.
    ///
    /// # Errors
    ///
    /// Returns an error when `SQLite` cannot read the metadata table.
    pub fn schema_version(&self) -> Result<u32, DatabaseError> {
        read_schema_version(&self.connection)
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Record a prepared model switch before any live Pi file is replaced.
    ///
    /// # Errors
    ///
    /// Returns a database error when the durable operation record cannot be written.
    #[allow(clippy::too_many_arguments)]
    pub fn begin_model_switch(
        &self,
        id: &str,
        scope: &str,
        target_path: &Path,
        backup_path: &Path,
        old_sha256: &str,
        new_sha256: &str,
        provider: &str,
        model_id: &str,
    ) -> Result<(), DatabaseError> {
        self.begin_config_operation(&NewConfigOperation {
            id,
            kind: "model_switch",
            scope,
            target_path,
            backup_path,
            old_sha256,
            new_sha256,
            provider: Some(provider),
            model_id: Some(model_id),
            profile_id: None,
            secret_ref_id: None,
        })
    }

    /// Persist a prepared configuration operation before replacing a Pi file.
    ///
    /// # Errors
    ///
    /// Returns a database error when the durable journal row cannot be written.
    pub fn begin_config_operation(
        &self,
        operation: &NewConfigOperation<'_>,
    ) -> Result<(), DatabaseError> {
        self.connection.execute(
            "INSERT INTO config_operations(
                id, kind, scope, target_path, backup_path, old_sha256,
                new_sha256, provider, model_id, profile_id, secret_ref_id, status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'prepared')",
            rusqlite::params![
                operation.id,
                operation.kind,
                operation.scope,
                operation.target_path.to_string_lossy(),
                operation.backup_path.to_string_lossy(),
                operation.old_sha256,
                operation.new_sha256,
                operation.provider,
                operation.model_id,
                operation.profile_id,
                operation.secret_ref_id,
            ],
        )?;
        Ok(())
    }

    /// Return all Pi Switch-owned model profile identities in display order.
    ///
    /// # Errors
    ///
    /// Returns a database error when profile metadata cannot be read.
    pub fn model_profiles(&self) -> Result<Vec<ModelProfileRecord>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "SELECT p.id, p.provider, p.model_id, p.secret_ref_id, p.sort_order, s.present
             FROM model_profiles p
             JOIN secret_refs s ON s.id = p.secret_ref_id
             ORDER BY p.sort_order, p.created_at, p.id",
        )?;
        statement
            .query_map([], |row| {
                let sort_order: u32 = row.get(4)?;
                let secret_present: bool = row.get(5)?;
                Ok(ModelProfileRecord {
                    id: row.get(0)?,
                    provider: row.get(1)?,
                    model_id: row.get(2)?,
                    secret_ref_id: row.get(3)?,
                    sort_order,
                    secret_present,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(DatabaseError::from)
    }

    /// Return one managed model profile identity.
    ///
    /// # Errors
    ///
    /// Returns a database error when profile metadata cannot be read.
    pub fn model_profile(&self, id: &str) -> Result<Option<ModelProfileRecord>, DatabaseError> {
        self.connection
            .query_row(
                "SELECT p.id, p.provider, p.model_id, p.secret_ref_id, p.sort_order, s.present
                 FROM model_profiles p
                 JOIN secret_refs s ON s.id = p.secret_ref_id
                 WHERE p.id = ?1",
                [id],
                |row| {
                    Ok(ModelProfileRecord {
                        id: row.get(0)?,
                        provider: row.get(1)?,
                        model_id: row.get(2)?,
                        secret_ref_id: row.get(3)?,
                        sort_order: row.get(4)?,
                        secret_present: row.get(5)?,
                    })
                },
            )
            .optional()
            .map_err(DatabaseError::from)
    }

    /// Allocate the next stable profile display position.
    ///
    /// # Errors
    ///
    /// Returns a database error when ordering metadata cannot be read.
    pub fn next_model_profile_order(&self) -> Result<u32, DatabaseError> {
        let next: u32 = self.connection.query_row(
            "SELECT COALESCE(MAX(sort_order) + 1, 0) FROM model_profiles",
            [],
            |row| row.get(0),
        )?;
        Ok(next)
    }

    /// Save a managed profile and its opaque secret reference atomically.
    ///
    /// # Errors
    ///
    /// Returns a database error when either metadata row cannot be persisted.
    pub fn save_model_profile(
        &self,
        profile: &ModelProfileRecord,
        label: &str,
        _old_secret_ref_id: Option<&str>,
    ) -> Result<(), DatabaseError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "INSERT INTO secret_refs(id, kind, label, present)
             VALUES (?1, 'model_api_key', ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET
                 label = excluded.label,
                 present = excluded.present,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            rusqlite::params![profile.secret_ref_id, label, profile.secret_present],
        )?;
        transaction.execute(
            "INSERT INTO model_profiles(id, provider, model_id, secret_ref_id, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                 provider = excluded.provider,
                 model_id = excluded.model_id,
                 secret_ref_id = excluded.secret_ref_id,
                 sort_order = excluded.sort_order,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            rusqlite::params![
                profile.id,
                profile.provider,
                profile.model_id,
                profile.secret_ref_id,
                profile.sort_order,
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Delete a managed profile and its opaque secret-reference metadata.
    ///
    /// # Errors
    ///
    /// Returns a database error when the metadata cannot be removed atomically.
    pub fn delete_model_profile(&self, profile: &ModelProfileRecord) -> Result<(), DatabaseError> {
        self.connection
            .execute("DELETE FROM model_profiles WHERE id = ?1", [&profile.id])?;
        Ok(())
    }

    /// Remove metadata after the matching operating-system credential was deleted.
    ///
    /// # Errors
    ///
    /// Returns a database error when the opaque reference cannot be removed.
    pub fn delete_secret_ref(&self, id: &str) -> Result<(), DatabaseError> {
        self.connection
            .execute("DELETE FROM secret_refs WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Replace the complete managed profile order.
    ///
    /// # Errors
    ///
    /// Returns a database error when the order cannot be updated atomically.
    pub fn reorder_model_profiles(&self, profile_ids: &[String]) -> Result<(), DatabaseError> {
        let transaction = self.connection.unchecked_transaction()?;
        for (index, id) in profile_ids.iter().enumerate() {
            let order = u32::try_from(index).unwrap_or(u32::MAX);
            transaction.execute(
                "UPDATE model_profiles SET sort_order = ?2,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?1",
                rusqlite::params![id, order],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Update the durable outcome of a configuration operation.
    ///
    /// # Errors
    ///
    /// Returns a database error when the operation outcome cannot be persisted.
    pub fn set_config_operation_status(&self, id: &str, status: &str) -> Result<(), DatabaseError> {
        self.connection.execute(
            "UPDATE config_operations
             SET status = ?2,
                 completed_at = CASE
                     WHEN ?2 = 'prepared' THEN NULL
                     ELSE strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 END
             WHERE id = ?1",
            [id, status],
        )?;
        Ok(())
    }

    /// Return whether a prior configuration mutation still requires resolution.
    ///
    /// # Errors
    ///
    /// Returns a database error when operation state cannot be read.
    pub fn has_unfinished_config_operation(&self) -> Result<bool, DatabaseError> {
        self.connection
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM config_operations
                    WHERE status IN ('prepared', 'recovery_required')
                 )",
                [],
                |row| row.get(0),
            )
            .map_err(DatabaseError::from)
    }
}

fn read_schema_version(connection: &Connection) -> Result<u32, DatabaseError> {
    let has_meta: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'app_meta')",
        [],
        |row| row.get(0),
    )?;
    if !has_meta {
        return Ok(0);
    }

    let raw: Option<String> = connection
        .query_row(
            "SELECT value FROM app_meta WHERE key = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .optional()?;

    Ok(raw.and_then(|value| value.parse().ok()).unwrap_or(0))
}

fn apply_migration(
    connection: &mut Connection,
    version: u32,
    sql: &str,
) -> Result<(), DatabaseError> {
    let transaction = connection.transaction()?;
    execute_migration(&transaction, version, sql)?;
    transaction.commit()?;
    Ok(())
}

fn execute_migration(
    transaction: &Transaction<'_>,
    version: u32,
    sql: &str,
) -> Result<(), DatabaseError> {
    transaction.execute_batch(sql)?;
    transaction.execute(
        "INSERT INTO app_meta(key, value) VALUES('schema_version', ?1)\
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [version.to_string()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_names(database: &Database) -> Vec<String> {
        let mut statement = database
            .connection
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .expect("table query should prepare");
        statement
            .query_map([], |row| row.get(0))
            .expect("table query should run")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("table names should decode")
    }

    #[test]
    fn migrates_an_empty_database_idempotently() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let path = directory.path().join("foundation.db");

        let first = Database::open(&path).expect("first migration should succeed");
        assert_eq!(first.schema_version().expect("version should read"), 4);
        assert_eq!(
            table_names(&first),
            vec![
                "app_meta",
                "config_operations",
                "diagnostics",
                "model_profiles",
                "secret_refs",
                "ui_preferences"
            ]
        );
        drop(first);

        let reopened = Database::open(&path).expect("reopening should be idempotent");
        assert_eq!(reopened.schema_version().expect("version should read"), 4);
    }

    #[test]
    fn rejects_a_future_schema() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let path = directory.path().join("future.db");
        let database = Database::open(&path).expect("database should initialize");
        database
            .connection
            .execute(
                "UPDATE app_meta SET value = '99' WHERE key = 'schema_version'",
                [],
            )
            .expect("fixture version should update");
        drop(database);

        let result = Database::open(&path);
        assert!(matches!(
            result,
            Err(DatabaseError::FutureSchema {
                found: 99,
                supported: 4
            })
        ));
    }

    #[test]
    fn failed_migration_rolls_back_all_statements() {
        let mut database = Database::in_memory().expect("database should initialize");
        let result = apply_migration(
            &mut database.connection,
            2,
            "CREATE TABLE transient(value TEXT); THIS IS NOT SQL;",
        );
        assert!(result.is_err());

        let exists: bool = database
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name = 'transient')",
                [],
                |row| row.get(0),
            )
            .expect("table existence should read");
        assert!(!exists);
        assert_eq!(database.schema_version().expect("version should read"), 4);
    }

    #[test]
    fn tracks_unfinished_configuration_operations() {
        let database = Database::in_memory().expect("database should initialize");
        assert!(
            !database
                .has_unfinished_config_operation()
                .expect("operation state should read")
        );

        database
            .begin_model_switch(
                "operation-1",
                "global",
                Path::new("settings.json"),
                Path::new("backup.json"),
                "old",
                "new",
                "provider",
                "model",
            )
            .expect("operation should be prepared");
        assert!(
            database
                .has_unfinished_config_operation()
                .expect("prepared state should read")
        );

        database
            .set_config_operation_status("operation-1", "committed")
            .expect("operation should commit");
        assert!(
            !database
                .has_unfinished_config_operation()
                .expect("committed state should read")
        );

        database
            .begin_config_operation(&NewConfigOperation {
                id: "operation-2",
                kind: "thinking_level_update",
                scope: "project",
                target_path: Path::new("project-settings.json"),
                backup_path: Path::new("thinking-backup.json"),
                old_sha256: "old-thinking",
                new_sha256: "new-thinking",
                provider: None,
                model_id: None,
                profile_id: None,
                secret_ref_id: None,
            })
            .expect("thinking-level operation should be prepared");
        assert!(
            database
                .has_unfinished_config_operation()
                .expect("thinking-level operation state should read")
        );
    }

    #[test]
    fn stores_only_profile_and_opaque_secret_metadata() {
        let database = Database::in_memory().expect("database should initialize");
        let profile = ModelProfileRecord {
            id: "profile-1".to_owned(),
            provider: "provider".to_owned(),
            model_id: "model".to_owned(),
            secret_ref_id: "secret-ref-1".to_owned(),
            sort_order: 0,
            secret_present: true,
        };
        database
            .save_model_profile(&profile, "Provider / model", None)
            .expect("profile metadata should save");

        assert_eq!(
            database.model_profiles().expect("profiles should read"),
            vec![profile]
        );
        let mut statement = database
            .connection
            .prepare("SELECT name FROM pragma_table_info('secret_refs') ORDER BY cid")
            .expect("secret metadata schema should prepare");
        let columns = statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("secret metadata schema should query")
            .collect::<rusqlite::Result<Vec<_>>>()
            .expect("secret metadata columns should decode");
        assert_eq!(
            columns,
            vec!["id", "kind", "label", "present", "created_at", "updated_at"]
        );
    }
}
