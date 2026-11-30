# Where the project stands

For whoever picks the work up, human or agent, without the conversation it was done in. Written 2026-11-30. The rules are in [`AGENTS.md`](../AGENTS.md); the full story is the [README](../README.md) and the [research log](research-log.md).

## In one paragraph

`gx` is a search tool for AI agents, written to replace grep: it reads grep's own command lines (350 of 350 logged ones give grep's lines), knows the structure of Rust, TypeScript, JavaScript and C#, and has commands of its own (`def`, `callers`, `impls`, `show`, `outline`, `+` to join commands). Measured on questions it was not built from, on eight repositories, with two models, it does not do better than grep: the same answers at about the same cost. Two other tools made for agents, tilth and Probe, cost more than grep on the same questions. The logs say why: most of what a question costs is the number of calls, and that number goes with the model, not the tool ([design note](design/one-call.md)). The one large gain measured came from a sentence in the prompt telling a smaller model to join its commands: 38 to 45 % fewer calls, for grep and for `gx` alike.

## Open threads, most useful first

1. **Several passes per question, on jellyfin with Claude Haiku.** The registered run of `gx` against grep with the v4 prompts was made on 2026-11-30 and did not confirm the observation: both corpora count against `gx`, 21 exact answers of 24 each, 13 % fewer calls for `gx` ([angular](../bench/results/heldout-angular-1-haiku-join-2/README.md), [jellyfin](../bench/results/heldout-jellyfin-1-haiku-join-2/README.md)). What is left of it: on jellyfin `gx` has had fewer calls and fewer exact answers than grep in three Haiku runs of three. Whether its subjects stop too early there needs more than one pass. Agreed by the owner and registered on 2026-11-30: three passes, 78 subjects (research log).
2. **Put the sentence where it serves**: in `gx`'s help (a small spec for the Rust implementer), and say in the README what it does for grep.
3. **A defect in `gx impls`**: it prints `inherits default:` for a TypeScript class that implements another class, which inherits nothing. Found by bench subjects three times. Needs a spec.
4. **`callers` holds about 1 GB** on zed (spec 0007, review, point 13): keep call lists per file, not trees.
5. **Finding a file by name costs `gx` calls** (Kubernetes docs run): one `files` guess per call where grep's subjects join `ls` and `grep`.
6. **Way 2 and way 3 of the design note** (following call chains in the tool; a search loop run in a small context) are not started. Way 3 needs a model key and cannot be measured in the environment the runs were made in.
7. Not done: Python, Go and Java tables (the owner accepted to measure first); a write-up of the negative result.

## To run anything

[`bench/RUNNING.md`](../bench/RUNNING.md). `scripts/tour.sh <project>` shows `gx` on a project of yours.
