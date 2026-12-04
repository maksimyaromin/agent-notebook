# Shop

A web shop: a catalog, a cart and payments. `node --test` runs the tests.

## Designs and plans

Designs and plans live in the notebook in `.agent-notebook/`, written with `anb`, and not under `docs/superpowers/`. A design from brainstorming is a note of its task (`anb add note "<topic> design" --task <task> --body-file <file>`). An implementation plan is a task whose body is the plan with its checkbox steps (`anb add task "<feature>" --body-file <file>`), made current with `anb start`. When a step is done, check its box in the task's file, and log each stop with `anb log`. What the design decides becomes a decision bound to the code once the code exists (`anb add decision "<decision>" --path <file>`). Finishing the branch ends with `anb close --outcome`.
