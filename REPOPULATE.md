# REPOPULATE.md — completing the GitHub tree

**Current state (2026-12-15):** this repository's `main` holds the workspace
root files, the module-system entry points, the expansion infrastructure
module + integration tests, and the delivery documents (11 files,
byte-verified). The remaining 362 of 373 project files live in the delivered
archives:

- `everywhen-engine-complete.zip`
- `everywhen-engine-source.tar.gz`
- `everywhen-engine-SHA256SUMS.txt`   (verify first: `sha256sum -c`)

Why the gap: the delivery channel available to the assistant (GitHub App
contents API) cannot write `.github/workflows/` (403 — missing Workflows
permission, which blocks the automated population route) and cannot carry
~5.7 MB of source text or the 77 binary artifact files through its
text-only API in one session. Both limits were verified twice; nothing is
claimed beyond what was pushed.

---

## Option A — populate from the archive (one command, ~30 seconds)

From a directory that contains the delivered `everywhen-engine-source.tar.gz`:

```bash
git clone https://github.com/cburn-ilead/engine.git && cd engine && \
tar -xzf ../everywhen-engine-source.tar.gz --strip-components=1 && \
git add -A && git commit -m "Complete Everywhen project population (373 files)" && \
git push
```

The archive is built from the same git tree as the already-pushed files, so the
extraction only ADDS the missing files — no conflicts, no overwrites of
foreign content.

## Option B — let the assistant finish via GitHub Actions

1. Grant the GitHub App integration used by the assistant the **Workflows:
   read and write** permission (GitHub → Settings → Applications → the
   installed app → Repository permissions → Workflows: Read and write).
2. Say "continue the Everywhen delivery" in the session. The assistant will
   push `.github/workflows/populate.yml` (it 403s until the permission is
   granted), which downloads the delivery archive, verifies its SHA256,
   commits the full tree, and deletes itself.

## Verify either result (independent of how population happened)

```bash
git clone https://github.com/cburn-ilead/engine.git fresh && cd fresh
# 1. count: 373 tracked files
git ls-files | wc -l
# 2. key markers
test -f modules/src/fam/expansion/render_x.rs && echo expansion-present
test -f engine/src/render/gpu/mod.rs && echo gpu-backend-present
# 3. build + full test suite (Rust 1.75+, libasound2-dev on Linux)
cargo test --workspace        # 685 passed / 0 failed / 2 doc-ignored
cargo run -p example-module_count          # 278 flagship + 15 legacy
cargo run -p example-phase55_scenarios     # ALL 12 SCENARIOS PASSED
```

The complete honest delivery state (what is verified, what is not —
including RTX 5070 Ti NOT physically validated) is in
`EVERYWHEN_FINAL_DELIVERY_REPORT.md`.
