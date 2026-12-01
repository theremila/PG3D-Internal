# Project maintenance

- Production code is in `src`. Tests belong in `tests/<subsystem>`; keep private
  unit tests connected with `#[cfg(test)]` paths instead of exposing test-only APIs.
- Read `docs/architecture.md` for module ownership and thread/resource contracts.
- Run `./scripts/test.sh <subsystem>` during development and `./scripts/check.sh`
  before reporting an implementation complete. Native behavior also needs a live
  game check; compilation and host tests do not establish gameplay correctness.
- The dump, generated references and generator belong to the separate `PG3D-SDK`
  checkout (a sibling by default; override with `PG3D_SDK_REPO`). Search that repository
  deliberately by assembly/type. `python3 scripts/sdk_reference.py` delegates there.
- Application binding contracts and metadata-path configuration live in `scripts/sdk_tools`.
  `docs/porting.md` records binding evidence and the version update procedure.
- Refactors preserve serialization, native invocation order, hook ABI and resource
  ownership. Verify renamed game methods against their declaring type, signature
  and native behavior; a matching name or arity is insufficient.
