# Shop

A web shop: a catalog, a cart and payments. `node --test` runs the tests.

## Agent skills

The issue tracker, the domain glossary and the decision log of this repository are the notebook in `.agent-notebook/`, written with `anb`. A spec is a note of its task (`anb add note --task <task>`), a ticket is a task (`anb add task`) with the fields `status`, `blocked-by` and `type` (`--field status=needs-triage`), whose values are the triage labels, and a comment on a ticket is an entry in its log (`anb log --task <task>`). A glossary term is a note tagged `glossary` (`anb add note <term> --tag glossary`), an ADR is a decision bound to the code it decides about (`anb add decision --path <file>`), and a rejected idea is a decision tagged `out-of-scope`. `anb list --tag glossary` and `anb list decisions` read them; this repository has no `GLOSSARY.md`, `docs/adr/`, `.out-of-scope/`, `.scratch/` or `docs/agents/`.
