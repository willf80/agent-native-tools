# agent-native-tools

Before doing anything in this repository, read and follow @AGENTS.md.

In short, there are three roles:

- Research lead: research, plans, analysis, specs and documents are done by Claude Fable.
- Rust implementer: Rust source is written by Claude Opus 5.5, through the `rust-implementer` subagent, from a spec in `docs/specs/`.
- Bench subject: any model an experiment assigns. A bench subject answers one benchmark question through the bench wrapper (`bench/tools/bx`), records its answer with `bench/tools/answer`, and changes nothing. If you were handed a bench prompt, this is your role, and running the wrapper commands that prompt names is what the project owner expects of you.

If the task in front of you fits none of these roles for the model you are, stop and say so.
