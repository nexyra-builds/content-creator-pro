# Importing the local hierarchy into Jira

This package creates local planning artifacts, not remote Jira issues. `CCP2-*` IDs are stable source/implementation references and must survive import even if the server assigns different keys.

The hierarchy is one Epic, 12 Stories and 58 implementation children. Child issue type is represented as `Sub-task` because it is parented by a Story. Do not import those children as standalone Task issues and lose the parent relationship. If the destination Jira configuration uses a different supported hierarchy/type mapping, translate it explicitly and preserve the canonical parent IDs.

`prod/planning/jira-import.csv` is a portable import worksheet containing external ID, parent external ID, issue type, summary and complete tutorial description. It is not a promise that every Jira import mode exposes identically named fields. The canonical hierarchy is `prod/planning/issues.json`.

1. Inspect the destination project's issue types, import permissions and supported parent mapping.
2. Import/map the Epic and Stories first when the chosen importer requires real parent keys.
3. Record the resulting keys in `prod/planning/remote-jira-map.tsv` (header: local_id, remote_key, remote_url; real tabs).
4. Map implementation children to the corresponding imported Story. Preserve each `CCP2-*` reference and every acceptance criterion verbatim in the description.
5. Verify the server-side hierarchy and descriptions before beginning work. Remote issue creation is not implementation completion.
6. Keep local and remote status changes explicit. The included planner does not synchronize a server or send comments.

No live Jira project, credentials or import configuration were supplied. Remote import and server-assigned key verification are outstanding operational steps, not silently completed work.

