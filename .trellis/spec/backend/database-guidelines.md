# Database Guidelines

Pi Switch uses bundled `rusqlite` SQLite for application metadata. Pi files and
credentials are not stored in this database.

## Scenario: Application Database Migration

### 1. Scope / Trigger

Apply this contract when adding a table, column, index, repository, migration,
or database-backed command. Migrations are append-only and transactional.

### 2. Signatures

```text
Database::open(path: impl AsRef<Path>) -> Result<Database, DatabaseError>
Database::schema_version(&self) -> Result<u32, DatabaseError>
apply_migration(&mut Connection, version: u32, sql: &str) -> Result<(), DatabaseError>
```

Schema version 1 creates:

```sql
app_meta(key TEXT PRIMARY KEY, value TEXT NOT NULL)
ui_preferences(key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL)
diagnostics(id TEXT PRIMARY KEY, code TEXT NOT NULL,
            severity TEXT CHECK (severity IN ('info','warning','error')),
            safe_summary TEXT NOT NULL, created_at TEXT NOT NULL)
```

All foundation tables are `STRICT`.

### 3. Contracts

- Persistent connections enable foreign keys, a five-second busy timeout, and
  WAL mode before migrations.
- `app_meta['schema_version']` is the single integer schema owner.
- A migration and its version update execute in one transaction.
- Migration files are never edited after release; add the next numbered file.
- Database schema must not add secret values, authorization headers, API keys,
  unrestricted credential blobs, or raw diagnostic payloads.

### 4. Validation & Error Matrix

| Condition | Result |
| --- | --- |
| Parent directory missing | Create application-owned directory |
| No `app_meta` table | Treat version as 0 and migrate from zero |
| Current version equals binary | Open without rewriting schema |
| Current version behind binary | Apply each missing migration transactionally |
| Current version ahead of binary | `DatabaseError::FutureSchema`, fail closed |
| Any migration statement fails | Roll back statements and version update |
| SQLite read/write fails | `DatabaseError::Sqlite`, converted at command boundary |

### 5. Good / Base / Bad Cases

- Good: an empty file migrates to version 1 and exposes exactly the three
  foundation tables.
- Base: reopening version 1 is idempotent.
- Bad: a failing migration leaves a transient table or advances the version.

### 6. Tests Required

- Empty temporary database reaches current version and expected table set.
- Reopen is idempotent.
- A simulated future version returns `FutureSchema`.
- Invalid SQL rolls back both schema objects and version metadata.
- Any new repository test uses a unique temporary directory or in-memory DB.

### 7. Wrong vs Correct

#### Wrong

```rust
connection.execute_batch(sql)?;
set_schema_version(&connection, next)?; // partial migration can survive
```

#### Correct

```rust
let transaction = connection.transaction()?;
execute_migration(&transaction, next, sql)?;
transaction.commit()?;
```

## Query Patterns

Commands and React components never run SQL. Return typed records from a
repository/database method and use `OptionalExtension` for expected absence.
Parameterize values; never interpolate user or Pi content into SQL strings.
