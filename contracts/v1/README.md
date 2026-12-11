# Colligo contract v1

The CLI, WASM and UniFFI consume the **same** UTF-8 JSON. The interpreter is
in `colligo-framework`; hosts authenticate and perform effects, never decide
who is missing, when a round closes, or how to normalize a submission.

## Command boundary

`commands.json` is the command table fragment for PLATFORM-001. Mount its
`namespace` then each `path`; for example `studev colligo collection progress`.
This is a proposed mount, not a change to an existing StuDev CLI. Take the
command arguments as JSON; insert the table's `name` (do not allow arguments to
override it) and send `{"version":1,"command":{...}}`. Return the terminal
envelope unchanged. No implicit date parsing, deduplication, identity, email
address, filenames or network URLs are accepted from the shell as proof of
authority. Changes requiring different semantics get another contract version.

| Command | Arguments after `name` | Terminal success value |
| --- | --- | --- |
| `organization.create` | `organization: {id,name}` | validated organization |
| `collection.create` | `collection`: core Collection (fields, status, rounds and roster) | validated collection |
| `collection.transition` | `organizationId, collectionId, status` | `{collection,changed}`; publish draft or close published collection |
| `submission.submit` | `organizationId, collectionId, roundId, submissionId, answers`; optional `receipt` boolean, default false | `{submission,receiptQueued}` |
| `collection.progress` | `organizationId, collectionId, roundId` | counts and ordered missing members |
| `collection.export` | same three IDs | deterministic, lossless domain export, not a ZIP/XLSX |

Example: `{"version":1,"command":{"name":"collection.progress","organizationId":"club","collectionId":"lab","roundId":"weekly"}}`.
All record field names, answer types and times use the serde DTOs in
`crates/colligo-core/src/model.rs`. UTC epoch milliseconds are integers; JS
hosts must use safe integers. IDs and revisions are opaque strings. Unknown
command fields are rejected: a participant cannot choose their identity or
request arrival time.

## Inversion of control

Construct one `Operation(requestJson)` (native Rust: `Session::begin`).
`current()` **reads**, `resume(replyJson)` **advances**. Both return JSON
strings. Keep the session and ports in a trusted host. An untrusted browser
can run locally against its own data, but cannot grant access to shared
organization data. An authoritative host checks permissions again at durable
I/O. Never implement a network endpoint that trusts a client's “effect”,
role booleans, object ownership result, timestamp, or completed workflow.

* Effect: `{"version":1,"status":"effect","effect":{"id":1,"port":"identity","method":"resolve","args":{"organizationId":"club"}}}`.
* Host reply: `{"id":1,"status":"ok","value":...}`; a unit reply is JSON
  **null** (not undefined). Failure: `{"id":1,"status":"error","code":"FORBIDDEN"}`.
* Terminal: `{"version":1,"status":"ok","value":...}` or
  `{"version":1,"status":"error","code":"ROUND_CLOSED"}`. Status/effect IDs
  are local to the session, not authentication tokens. Handle one effect at a
  time; no persisted/replayable continuations. Subsequent terminal reads do
  not perform new work. The native `dispatch(request,&mut impl Ports)` and
  asynchronous JS `bindings/dispatch.mjs` wrap exactly this loop.

## Five host ports

| Port / method | Arguments → success value | Required host invariant |
| --- | --- | --- |
| identity / resolve | `{organizationId} → {personId,canManage,canSubmit}` | Resolve authenticated caller and **organization-scoped** permissions. For organization creation, canManage must express a grant to create that exact ID; not mere sign-in. Never take grants from command JSON. |
| clock / receivedAt | `{} → integer` | Trusted UTC ms stamped **at request ingress**, even if identity/storage/object handling takes time. |
| records / organization.insert | `{organization} → null` | Create only, unique organization ID; conflict never overwrites. |
| records / collection.insert | `{collection} → null` | Existing authorized organization, unique collection ID in scope; no upsert. |
| records / collection.get | `{organizationId,collectionId} → {revision,collection}` | Read the requested scoped collection and its opaque nonempty version. Framework rejects mismatched IDs. |
| records / collection.setStatus | `{organizationId,collectionId,ifCollectionRevision,status} → null` | Atomically compare the scoped revision and active management grant; write only the status, bump the revision or return CONFLICT. Never blindly upsert/overwrite. |
| records / submission.list | `{organizationId,collectionId,roundId,ifCollectionRevision} → Submission[]` | All matching round records from a consistent snapshot; signal CONFLICT for a changed collection revision. Not a paginated prefix. |
| objects / inspectOwned | `{organizationId,collectionId,personId,objectIds} → {objectId:byteCount,...}` | Verify every immutable, finalized object is owned/usable by that caller **in this scope**; return measured sizes, never client metadata. Omitted/extra keys or mismatched byte counts fail closed. |
| records / submission.insert | `{organizationId,ifCollectionRevision,submission} → null` | Atomically check identity/scope, expected collection revision, finalized objects and uniqueness of submission ID, then durably insert. Refuse conflicting ID reuse, stale form/role, rollback or ambiguous write. Never overwrite someone else's record. |
| mail / enqueueReceiptOnce | `{organizationId,collectionId,roundId,submissionId,personId} → null` | Optional post-commit effect; resolve recipient through trusted identity, dedupe by scoped submission ID; return success for durable enqueue, **not** proof of email delivery. |

A transition advances draft → published → closed by exactly one step. Asking
for the current state is an idempotent read (`changed:false`, no write).
A stale write returns CONFLICT; there is no silent retry. To retry, send a
new command, allowing fresh authorization and a fresh snapshot. Skips,
backward transitions and attempts to reopen a closed collection are invalid.

Permitted port error codes: `NOT_FOUND, FORBIDDEN, CONFLICT, UNAVAILABLE`.
Domain failures use the core's upper snake case error enum. Protocol failures:
`INVALID_REQUEST, UNSUPPORTED_VERSION, INVALID_PORT_REPLY, OBJECT_MISMATCH`.
No raw database errors, object URLs, mail contents or tokens cross the boundary.
A false `receiptQueued` after a requested receipt means the submission succeeded
but enqueue was unconfirmed; do not resubmit the content just to retry mail.
A host crash between insert and enqueue may lose a best-effort receipt; use a
transactional outbox in deployments requiring guaranteed delivery. On uncertain
record-store writes, reconcile by the scoped submission ID before retrying.

## Reproduce the boundary

`cargo test -p colligo-framework` uses `tests/interop/lifecycle.json`, including
all commands, all ports, authorization/tenant rejection, attachment verification
against round-specific fields, stale revision, strict deadline, and mail failure.
`tests/interop/run.sh --browser` executes the **same fixtures** through native
Rust, browser/worker and Node WASM, and the generated UniFFI Python binding,
then compares every effect, argument and terminal value, not just a hash.
Screenshot: `target/interop/lifecycle.png`. These are synthetic adapter tests,
not credentials, deployments, emails, or installed-client verification.
