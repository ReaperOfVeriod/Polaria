# Contributing and commit rules

These rules keep the Rust engine, desktop interface, local data, and damage-model documentation reviewable as the project grows.

## Before changing or committing

1. Check the current branch and working tree first. Preserve existing user changes; do not stage unrelated files just because they are already modified.
2. Do feature work on a short-lived branch named `<type>/<topic>` (for example `feat/named-loadouts` or `fix/viral-combination`). Keep the default branch stable; do not force-push or rewrite shared history.
3. Keep each change focused. A UI layout adjustment, engine mechanic, data refresh, and unrelated cleanup should be separate commits unless they are inseparable parts of one feature.
4. Update the relevant documentation when a formula, supported mechanic, source snapshot, limitation, or user workflow changes. Regression tests document model behavior; they do not prove in-game parity.
5. Review the staged patch before committing (`git diff --cached` and the whitespace check below). Stage explicit paths rather than using `git add -A` in a working tree with unrelated edits.
6. Run checks relevant to the changed areas:

   ```sh
   cargo fmt --manifest-path rust-engine/Cargo.toml -- --check
   cargo test --manifest-path rust-engine/Cargo.toml
   cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib
   cd desktop && npm run check
   ```

   Raw files in `rust-engine/data/weapon-wiki/sources/` retain upstream whitespace because their exact bytes are hash-recorded. Check whitespace everywhere else with:

   ```sh
   git diff --cached --check -- . ':(exclude)rust-engine/data/weapon-wiki/sources/**'
   ```

   For desktop packaging or bundle configuration changes, also run `npm run build` in `desktop` and a Tauri build when the host supports it. Do not claim a check passed if it was not run.

## Commit format

Use Conventional Commit subjects in the form:

```text
<type>(<scope>): <imperative summary>
```

Examples:

```text
fix(simulation): combine Tenet Glaxion innate elements
feat(loadouts): add named build persistence
test(engine): cover adversary weapon profiles
docs(project): document verification and commit rules
```

Allowed types: `feat`, `fix`, `test`, `docs`, `refactor`, `perf`, `style`, `build`, and `chore`. Keep the subject concise, present tense, and specific. Use a body when the reason, model limitation, data provenance, or verification result is not clear from the subject. Include `BREAKING CHANGE:` in the footer for an incompatible user or data-format change.

## Data and generated files

- Commit source snapshots, normalized data, and hashes together only when an intentional data refresh or data-driven feature requires them. Never update data files without preserving their source manifest and provenance.
- Do not commit Rust targets, frontend build output, `node_modules`, the local SQLite index, temporary simulation runs, or private environment files. `.gitignore` lists local-only paths.
- Lockfiles are tracked and should be included when dependency manifests change.

## Safe commit procedure

1. Review `git status --short` and identify which files belong to this task.
2. Stage only those files.
3. Run the focused checks above and inspect the staged diff.
4. Commit one logical change using the subject format above.
5. Review `git status --short` and the new commit summary afterward.

Do not amend, rewrite, or discard an existing commit or the user's uncommitted changes unless the user specifically asks. A clean commit is not a substitute for documenting unresolved mechanics or unverified game behavior.
