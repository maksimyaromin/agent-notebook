# Tasks

## 1. Shipping fee

- [x] 1.1 Add `shipping(totalCents)` to `src/cart.js` and its test to `src/cart.test.js`, covering the spec's scenarios; verify `node --test` passes
- [x] 1.2 Record in the notebook the design decisions, bound to the lines of `shipping` (`anb add decision "<decision>" --path src/cart.js#L<first>-L<last>`), and a note for the capability (`anb add note "shipping" --path src/cart.js --link openspec/specs/shipping/spec.md`); verify `anb check` reports no problem, other than the spec link that exists only after sync or archive

## Workflow follow-up

- Archive the change, then close its notebook task with `anb close --outcome "<how it ended>"`.
