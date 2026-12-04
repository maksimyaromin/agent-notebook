---
title: What it is
description: 'How project knowledge, personal practices and unfinished work become useful memory for the next session.'
---

A new agent can read the code. It cannot read yesterday's conversation, know which interpretation the team rejected or guess which unfinished change you mean by “continue.” Those gaps cost attention every time someone starts again.

agent-notebook keeps the context worth carrying across that boundary. It gives the project a shared account of what things mean, the person a view of their work and the conversation a place to resume. Its purpose is continuity of understanding, not completeness of the record.

## Keep the conclusion, not the conversation

A useful memory changes a later decision. “The request timed out” records an attempt. “This endpoint is unreliable” makes a broader claim that the attempt alone cannot support. The notebook preserves the attempt on its Task; a maintained Note needs evidence for the conclusion it offers.

This distinction separates quick capture from consolidation. Capture records what happened, what remains uncertain and the next useful action. Consolidation reads that evidence alongside the existing explanation and updates what the project can rely on. It preserves constraints that still hold and names a replacement when the ruling changes. It is not a shorter transcript of the latest conversation.

The record types follow those different lifetimes. A task ends when it is closed with its outcome. A note stays useful while its explanation is maintained. A rule or a decision applies until a newer record supersedes it or it is archived. Closing the task does not erase the knowledge learned from it. A small change needs no proposal, specification or separate report merely to complete this cycle.

## Remember enough to act

Stored memory and active context have different jobs. The files preserve detail; `anb context` supplies a bounded starting point: the current task and the titles of the rules when a session starts, and the records bound to a file before the agent changes it. The agent follows the user's subject, reads nearby knowledge and opens the sources needed for the decision. A title is an invitation to read further, not evidence that nothing else matters.

Retrieval does not change the records. Reading a rule should not increase its authority, alter its date or make competing explanations disappear. Related statements may complement each other. Only their meaning, evidence and scope can establish a contradiction.

Review begins when new evidence challenges a claim, the code under a decision changes or someone asks to reconsider it. The agent compares the relevant material and makes a deliberate correction. Age can prompt attention; it cannot justify automatic loss of knowledge.

### What biological memory contributes

Research on complementary learning systems distinguishes rapid learning of particular experiences from the integration of structured knowledge. That distinction informs the separation between work logs and maintained explanations. It does not establish a biological equivalence between files and neural systems. [Kumaran, Hassabis and McClelland, 2016](https://pubmed.ncbi.nlm.nih.gov/27315762/).

Experiments on schemas show that established knowledge can affect how new information is learned. The engineering consequence here is to read the existing model before creating another account of the same subject. A supported observation can refine that model; a single example does not establish a universal rule. [Tse and colleagues, 2007](https://pubmed.ncbi.nlm.nih.gov/17412951/).

These are design inferences, not borrowed operating parameters. Human working-memory estimates do not establish a four-record limit for an LLM. The notebook bounds the texts it prints, not a simulated attention span. It has no confidence coefficients, retrieval penalties, random forgetting or mandatory sleep cycle. Each would need independent evidence that it improves this software's behavior. [Cowan, 2001](https://pubmed.ncbi.nlm.nih.gov/11515286/).

## Share meaning without mixing responsibilities

Product, support and engineering encounter different parts of the same system. Their agents need to agree on what a Publication is, which boundary protects a tenant and why an export may be refused. A definition belongs to the project whoever wrote it. Where contexts use the same word differently, the model explains the difference instead of forcing a misleading universal definition.

A PM can bring an idea without designing its implementation. The idea preserves the problem, intended result and unresolved choices. The team can investigate it, record a ruling and deliver it through related Tasks. The proposal remains distinguishable from an approved commitment.

Authorship and responsibility stay separate. Creating a task records work that could be done; starting it records who takes it as the assignee. A task representing a larger result can have parts that name it as their parent, each with its own assignee. Its assignee is accountable for the overall result, not automatically the executor of every part. The current task belongs to a working tree, and a task that records its branch is found again on any machine that checks the branch out.

“What is on my list?” selects the tasks assigned to me. “What is Alex doing?” changes the view, not the assignment. “Work on the export redesign” requires finding the intended result and inspecting its parts before taking responsibility. Existing assignments remain visible during that inspection.

Personal practices have a different audience from project facts. “Ask me before running the slow suite here” belongs to that person's records under `.agent-notebook/local/`, which git ignores. A practice deliberately used across projects belongs to the global notebook in their home directory. Neither is committed, and a session lists personal rules under a heading of their own. A personal preference neither changes a shared definition nor silently outranks a team requirement.

## Leave useful files behind

The next reader may have no CLI, hook or skill. A record must therefore explain itself: a meaningful title, a conclusion with its scope, the reason or evidence behind it and links to the sources a reader can inspect. A readable name keeps references stable; it does not replace the meaning of the thing being referenced.

The frontmatter carries attribution, links and the code a record is bound to. The Markdown body carries the explanation. File search that includes the notebook can find the project's vocabulary, and a reader can distinguish a proposal from a ruling or an old ruling from its replacement. Setup leaves a discovery paragraph in the project's native agent instructions, including how to read the files when the command is unavailable. A project can also link the notebook from its ordinary documentation.

This makes the memory portable, not omniscient. An agent still has to discover and read the relevant files. A private source must remain private, and a shared conclusion must not depend on a teammate's local preferences. The notebook keeps a useful interpretation of a ticket or document; the original system retains its commitments and published explanation.

## Put each guarantee in the right place

The CLI owns facts it can check: record structure, references, and whether the code under a binding is still the code that was bound. It derives views from the records rather than persisting another dashboard or search database. `--json` encodes the same reply as the text. Failures identify what happened and the next useful read or correction.

The skill owns judgment: what deserves memory, which result the user means, what evidence supports a claim and when another person's agreement is needed. A team's way of working belongs in a skill of its own, which brings the fields it needs through `extends` without a fork of the installed reference skill. This boundary follows the software-design principle of hiding machinery behind a small, meaningful interface. A field or command earns its place by expressing a distinct fact, not by anticipating every phrase a user might say.

Files are shared through Git. A local lock protects cooperating writers on one machine. It does not create a distributed lease across disconnected clones. A view of a colleague's work reports the recorded state available in the checkout, not a live view of their computer.

The result is a memory the team can inspect and correct, and a routine the agent can resume. [Start with one piece of work](quickstart.md). The [record reference](../reference/records.md) explains the data contract.
