# Local planning formats

All TSV files use actual tab characters and UTF-8. `progress.tsv`, `entrypoints.tsv`, `manifest.tsv` and `acceptance.tsv` are headerless. The capture-coverage and remote-Jira-map tables have headers.

- progress: task ID; delivered behavior; remaining implementation; workspace-relative evidence path; status.
- entrypoints: task ID; workspace-relative source; function name; acceptance count.
- manifest: task ID; story ID; title; workspace-relative source; function name; acceptance count.
- acceptance: task ID; exact acceptance ID; exact criterion text.

Statuses are Remaining, Partial, CodeComplete and UAT. Complete/UAT require literal `None` remaining. UAT additionally requires an actual recorded human acceptance. Pending skeleton markers prevent a bookkeeping transition to complete. These structural guards cannot certify behavior.

The canonical issue hierarchy is issues.json. Initial authoring is under the package-root planning/authoring directory; update that reviewed requirement source before rendering a changed tutorial/criterion. Every source_ref names an original supplied document and section/record. Exact source bytes and sections are cataloged independently.
