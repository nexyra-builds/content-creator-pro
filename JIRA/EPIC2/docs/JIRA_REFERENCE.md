# Read the complete indexed requirement before implementation

Start with [the catalog](jira-index/CATALOG.md), [source decisions](SOURCE_DECISIONS.md), [domain studies](jira-study/README.md), [architecture](ARCHITECTURE.md), and [execution order](../JIRA/EXECUTION_ORDER.md).

The source archive and its members are immutable evidence. Tutorial tickets in `prod/planning/tickets/` are the current implementation instructions, generated from structured authoring records. Each leaf maps to one primary Rust function; the exact numbered acceptance text appears in the function's Rustdoc. Source references, analytics capture coverage and dependencies remain inspectable.

From the package root:

```bash
python3 tools/jira_index.py check
python3 tools/jira_index.py task CCP2-128 --workspace prod
python3 tools/jira_index.py task CCP2-117 --workspace prod --all-sources
python3 tools/jira_index.py find "unknown outcome"
python3 tools/jira_index.py read reference/source/Nexyra_Analytics_and_Causal_Measurement_Specification.md
```

`build` rebuilds catalogs after a reviewed requirement change. `check` detects changed, added and removed indexed sources, unknown mappings, missing acceptance text and inconsistent planning references. It does not certify feature behavior. The `read` command also accepts catalog source IDs and nested-archive member paths. Use `--start` and `--end` for explicit line bounds when useful.

From the active workspace:

```bash
cd prod
cargo check --locked --workspace
cargo fmt --all -- --check
cargo run --locked -p creator-plan -- --write
```

No command runs a test suite. No test suite is supplied. If a required tool or external account is unavailable, retain that limitation rather than inventing verification.

Local `CCP2-*` identifiers are stable planning references. They are not evidence of a created remote Jira project or server-assigned issue keys. Use [the import guide](JIRA_IMPORT.md) when creating remote issues, and retain a local-to-remote mapping.

