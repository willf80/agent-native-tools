# Running the benchmark from a clone

What a run is and how to make one on your own machine. The runs in `bench/results/` were made this way, by an agent harness that can start sub-agents on a chosen model and reports each one's tokens, tool uses and duration.

## Once

```
scripts/bench-setup.sh            # builds gx, fetches the nine corpora at their pinned commits (about 700 MB)
scripts/bench-setup.sh angular    # or only the ones you name
```

Corpora go to `bench/.work/src/`, which git ignores. The commits are in the script and in the result pages.

## A run

1. **Register it first.** Write what is run, what is compared and what will count as what, in the research log or a protocol file, and push that commit before any subject starts. See [`AGENTS.md`](../AGENTS.md).
2. **Create the run directory.**
   ```
   python3 bench/tools/new_run.py bench/.work/run angular-2 bench/.work/src/angular \
       angular TypeScript "constructor(" "*.ts" bench/questions/heldout-angular-1.json \
       bench/results/heldout-angular-1-rerun --prompts v4
   ```
   It freezes the `gx` binary into the run, writes the two logging wrappers, the two answer recorders and 26 prompts: twelve questions and a calibration (`X0`) per condition. The parameters used so far: angular as above; jellyfin `C#` `"static void Main"` `"*.cs"`; Kubernetes docs `"Markdown avec shortcodes Hugo"` `"feature-gates"` `"*.md"`; Helm charts `"charts Helm : YAML et gabarits Go"` `"serviceMonitor"` `"*.yaml"`; immich `"TypeScript, Svelte, Dart, SQL, YAML, Markdown"` `"constructor("` `"*.ts"`. The runs on the Rust corpora were made with the earlier prompt files, which name Rust and take no such parameters.
3. **Start the subjects.** One fresh agent per prompt file, all on the model of the run, each given exactly the sentence `new_run.py` prints.  A harness may cap the agents that run at once (Claude Code: 20); start the two conditions of a question together and note the order in the deviations. A subject reaches the corpus only through its wrapper and records its answer once.
4. **Record usage.** In the result directory, `usage.csv` with the header `condition,id,batch,agent_tokens,harness_tool_uses,duration_s,status` and one line per subject: the tokens, tool uses and duration the harness reports; status `calibration` for `X0`, `answered` otherwise, `failed` for a subject that recorded nothing usable. Commit the raw run before grading.
5. **Grade blind.**
   ```
   python3 bench/tools/grading_pack.py <result_dir> <questions.json> <pack.json> <key.json> <seed>
   ```
   Put `pack.json` alone in a directory outside the repository and give a fresh agent [`prompts/grader-v1.en.txt`](prompts/grader-v1.en.txt) with `{PACK}`, `{OUTPUT}` and `{FORBIDDEN}` (this repository and the run directories) filled in. Keep the key away from the grader. Copy its output to `<result_dir>/grades-blind.json` and the key to `<result_dir>/grading-key.json`.
6. **Analyse.** `python3 bench/tools/analyze.py <result_dir>` for grep against `gx`; `bench/tools/conditions.py` for more conditions; `bench/analysis/one-call/` for the split of the cost and for two runs that differ by the prompt.
7. **Write the result page** in the result directory, with what was not controlled, and add the result to the README and the research log.

## What is not in the repository

- The corpora, fetched by the setup script.
- The exact `gx` binaries of past runs. Each result page names the spec the binary was built at; `git checkout` that merge and build to get the same source. The hash of the binary will differ with the compiler.
- tilth and Probe, installed with `cargo install tilth` and `cargo install probe-code` for the stage that used them; their prompts were made from [`prompts/condition-tool-v1.fr.txt`](prompts/condition-tool-v1.fr.txt) by hand.
- The grading keys are in the repository on purpose: a run is graded once, then unblinded.
