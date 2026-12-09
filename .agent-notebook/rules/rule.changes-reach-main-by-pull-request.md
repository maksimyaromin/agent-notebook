---
title: Changes reach main by pull request, in conventional commits
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: git
---
main moves only by a pull request whose CI check is green, never by a direct push. Every commit message is a conventional commit, and a commit or a pull request names its author and nobody else: no `Co-Authored-By` line, no agent attribution, no generated-with footer.

The first word of a conventional commit says what kind of change it is, so the history reads as a changelog. A name that is not the author's makes the history say something that did not happen.
