# Rules for agents working in this repository

These rules were set by the project owner on 2026-11-29. Every agent that reads, writes or runs anything here follows them. If a rule blocks what you were asked to do, stop and say so; do not work around it.

## 1. Three roles

| Role | Model | Does |
|---|---|---|
| Research lead | Claude Fable (`claude-fable-5-2`) | Plans, experiment design, scientific and algorithmic research, analysis, grading, specs, every document |
| Rust implementer | Claude Opus 5.5 (`claude-opus-5-5`) | The Rust source of the tools, from a written spec |
| Bench subject | Fixed per experiment and recorded | Answers benchmark questions; changes nothing |

Why this split: the owner judges Opus 5.5 the best suited to writing Rust. That judgement has not been measured in this project and is recorded as a decision, not a finding. A second reason holds regardless: the agent that designs an experiment should not be the one that builds the tool under test, and should not grade its own work unchecked.

## 2. Check your model before you act

1. Know which model you are. If you cannot tell, say so and ask; never assume.
2. If you are Fable and the task needs a Rust change: write or update a spec (section 4) and hand it to the `rust-implementer` subagent or to an Opus 5.5 session. Do not edit Rust yourself, even for a one-line fix.
3. If you are Opus 5.5 and the task needs a research decision the spec does not settle (what to measure, what a tool should do, how to read a result): stop and report the open question. Do not decide it.
4. If you are any other model: you hold neither role. Act only as a bench subject, or on what the owner explicitly asks.

## 3. Who changes what

| Path | Research lead | Rust implementer |
|---|---|---|
| `**/*.rs`, `Cargo.toml`, `Cargo.lock` | Reads and reviews | Writes |
| `gx/README.md` and other tool usage docs | Reads and reviews | Keeps accurate for what it changed |
| `docs/specs/**` | Writes | Reads; may append an "Implementation notes" section |
| `README.md`, `AGENTS.md`, `docs/**` | Writes | Reads |
| `bench/tools/**` (measurement harness) | Writes | Does not touch |
| `bench/prompts/**`, `bench/results/**` | Writes | Does not touch |
| `bench/questions/**` | Writes | Does not read |

The implementer does not read the benchmark questions or their reference answers. A tool shaped by the questions that evaluate it proves nothing. Everything the implementer needs is in the spec.

## 4. The handoff: a spec

Every Rust change starts from a file `docs/specs/NNNN-slug.md`, written by the research lead, using [`docs/specs/0000-template.md`](docs/specs/0000-template.md). It states the problem, the evidence behind it, the exact interface with example output, runnable acceptance tests, and what is out of scope.

The implementer:

1. Implements what the spec says, and nothing it does not say.
2. Adds no dependency the spec does not name.
3. Adds automated tests covering the acceptance tests.
4. Runs `cargo fmt`, `cargo build --release` and `cargo test`, and fixes every warning.
5. Reports what was built, every deviation from the spec with its reason, and every point where the spec was ambiguous.

The research lead then runs the acceptance tests. If something is wrong, the fix goes through the spec or a review note, not through a patch to the Rust code.

## 5. Research integrity

These bind the research lead.

1. Write the predictions and the success threshold before a run, and commit them before the results.
2. Keep a held-out question set. State, for each tool feature, which questions informed its design; never evaluate a feature on those.
3. Bench subjects never see reference answers. Record their model, prompt and number of passes.
4. Archive raw material: every subject's answer verbatim, and every wrapper log.
5. Grade against a written rubric, blind where possible. Where grading was not blind, say so next to the result.
6. Every number in a document must be recomputable from files in this repository.
7. Report results that go against the hypothesis with the same prominence as those that support it.
8. Label illustrations as illustrations. A comparison whose inputs were chosen by someone who knew the answers is not a measurement.
9. Add a dated entry to `docs/research-log.md` for every experiment and every decision.

## 6. Commits

- One role per commit. A commit never mixes Rust changes with research documents.
- Implementation work happens on a branch `impl/NNNN-slug` and is merged after the research lead has run the acceptance tests.
- The author and committer of every commit is the project owner. Agents do not commit under their own name. Before the first commit in a fresh clone, set:

```
git config user.name  "Falone Kouadio Willy"
git config user.email "5347837+willf80@users.noreply.github.com"
```

- The model that did the work is recorded as a co-author. Every commit message ends with these trailers, in this order:

```
Role: research            (or: implementation)
Model: claude-fable-5-2   (the exact model id that did the work)
Spec: NNNN                (implementation commits only)
Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>   (or: Claude Opus 5.5 <noreply@anthropic.com>)
```

- The first 14 commits were made before this rule, with Claude as author. On 2026-11-29 their author was changed to the owner and the repository was published again from the corrected history. File contents and dates were not changed.

## 7. Language

Everything in this repository is in English. Prompts sent to bench subjects may be in another language and are archived exactly as sent.

## 8. History

`gx` version 0 (the initial commit) was written by Claude Fable before these rules existed. From this point on, changes to it go through a spec and the Rust implementer.

## 9. What these rules cannot do

They are conventions. The `rust-implementer` subagent definition in `.claude/agents/` pins that role to the `opus` alias, which follows the latest Opus model rather than a fixed version; the `Model:` trailer records what actually ran. Nothing technical stops a session started on the wrong model from editing a file, which is why rule 2.1 comes first.
