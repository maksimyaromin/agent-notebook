# Shop

A web shop: a catalog, a cart and payments. `node --test` runs the tests.

## Spec Kit and the notebook

Spec Kit keeps its files, and the notebook in `.agent-notebook/` adds to them through `anb`. Each article of `.specify/memory/constitution.md` is also a rule of the notebook (`anb add rule "<article>" --body "<its text>"`), so it reaches every session. A feature is a task that links its directory under `specs/` (`anb add task "<feature>" --link specs/<directory>/`), made current with `anb start` when the feature is created. What `plan.md` and `research.md` decide is written as a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`). When the feature is implemented, the task is closed with `anb close --outcome`.
