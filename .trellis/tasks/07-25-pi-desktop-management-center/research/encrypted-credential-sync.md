# Optional End-To-End Encrypted Credential Sync

## Product Decision

The user selected optional end-to-end encrypted synchronization for
application-managed API keys, translation credentials, and MCP sensitive
values. Non-sensitive synchronization remains usable without enabling the
credential vault.

The encrypted vault is a normal snapshot artifact carried by either WebDAV or
S3-compatible storage. This explicitly preserves cross-device credential
sync: selected credentials are uploaded and downloaded, but only as
authenticated ciphertext.

## Security Boundary

The design must protect credentials against:

- disclosure by a WebDAV or S3 operator
- a read-only or read/write compromise of the remote bucket
- accidental inclusion in manifests, diffs, logs, diagnostics, or exports
- another local user reading downloaded snapshot files while the vault is locked

It cannot protect credentials after the operating system or an unlocked Pi
Switch process is compromised. That limitation must be stated plainly.

## Recommended Vault Shape

- Generate a random vault data-encryption key rather than encrypting every item
  directly with a human passphrase.
- Encrypt the credential payload with a versioned authenticated-encryption
  format. Wrap the data key independently with the user's sync passphrase and an
  optional recovery secret. Use maintained cryptography crates; do not implement
  primitives in the application.
- Derive passphrase-wrapping keys with a memory-hard KDF and store its salt and
  parameters alongside ciphertext. Nonces are random and never reused for a
  given key.
- Bind the vault schema version, snapshot identity, and artifact identity as
  authenticated metadata so ciphertext cannot be silently moved between roles.
- Keep credential names, provider identifiers, secret categories, and values
  inside the encrypted payload. The outer manifest exposes only the encrypted
  artifact's version, size, hash, and creation metadata.
- The sync passphrase is separate from WebDAV/S3 credentials. Cloud transport
  credentials remain in Windows Credential Manager or macOS Keychain.
- WebDAV/S3 credentials are bootstrap secrets: a new device must receive them
  out of band before it can reach and download the encrypted vault. They are
  never included inside that same vault.
- A device may remember an unlock secret only in its operating-system credential
  store. Plaintext and derived keys are held in memory only while unlocked and
  are cleared on lock, sign-out, or application exit as far as the runtime
  permits.

## Lifecycle Requirements

- Credential sync is off by default and requires an explicit setup flow.
- The user selects which eligible credentials enter the vault. Existing Pi
  `auth.json` and third-party MCP OAuth stores are not silently imported.
- Upload constructs the encrypted artifact locally before any network write.
- Download validates the snapshot and ciphertext before offering unlock/import.
  Decrypted values are written directly into the local OS credential store, not
  to a temporary plaintext file.
- Passphrase rotation re-wraps the vault key and publishes a new version. It
  cannot erase ciphertext retained by remote object versioning or provider
  backups; the UI must explain this.
- A failed unlock, interrupted transfer, or partially applied import leaves the
  previous local credentials unchanged.
- Multi-device conflict handling is item-based. Credential identifiers and
  values remain encrypted while locked; after explicit unlock, a conflict can
  be resolved by selecting the local or remote item version. Secret values are
  never text-merged, and conflict resolution is committed atomically with the
  new encrypted vault version.

## Recovery Decision

The user selected zero-knowledge recovery. The vault uses a separate sync
passphrase plus an exportable recovery key, and an already unlocked device can
rotate either wrapping path. Unlock material may be remembered only in the
local OS credential store.

There is no server-side reset, escrow, or account recovery path. If the sync
passphrase, recovery key, and every unlocked device are all lost, the encrypted
credentials are unrecoverable. This preserves the stated E2E property and
works with arbitrary user-owned WebDAV/S3 storage without adding a hosted
identity service.
