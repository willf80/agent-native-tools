# 0003 — Compact `show`, fast look-up by name, and three small repairs

- Status: implemented
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-29

## Problem

Held-out run 2 left `gx` with two costs it does not need to have. Each line of source it prints carries one token of padding, on what is now 64 % of everything an agent reads through it. And every command that looks something up by name parses the whole repository first, which made `gx` slower than grep on a repository of 524,000 lines. The run also showed one way of writing a batch that fails for no good reason, and the review of spec 0002 left two places where the tool omits something without saying so.

This spec is deliberately small. Two larger ideas for reading less, a folded view of functions and reading focused on a name, were prototyped and are not in it; the log entry "Reading cheaper: prototypes, and a ceiling" says why.

## Evidence

[`docs/research-log.md`](../research-log.md), entries "Held-out run 2: result" and "Reading cheaper: prototypes, and a ceiling"; [`bench/results/heldout-nushell-1/`](../../bench/results/heldout-nushell-1/).

- **Gutter.** The same 428 lines of source were given to fresh agents in several renderings. As `gx show` prints them today (line number padded to five columns, two spaces): 6,513 tokens. Number, one space, code: 6,081 tokens, 6.6 % fewer, with nothing removed. The same change on the rows of `search` was measured too: 1.6 % fewer, which is not worth a change of format. So only `show` changes.
- **Speed.** On nushell (2,015 Rust files) the current build takes 2.6 s for `def eval_hook`, 2.7 s for `show eval_hook`, 2.7 s for `callers eval_hook`, 2.5 s for `impls Debugger` and 5.4 s for `matches HistoryFileFormat`, on a 2-core machine. `search eval_hook` takes 0.05 s and a recursive grep 0.01 s. In the run, the `gx` condition was 7 % slower than grep in total.
- **Batch.** One subject wrote `gx show <target> + <target> + <target>` and got `unknown command`.
- **Silences.** Points 2 and 7 of the review of spec 0002.

Section B is an optimisation with no change of output. Sections A, C, D and E change output.

Questions that informed this design, and may not be used to evaluate it: the pilot set and both held-out sets (helix, nushell).

## Interface

Examples are run from `gx/tests/fixtures/flow/`.

### A. The rows of `show`

A numbered source line is printed as the line number with no padding, then, if the line is not empty, one space and the line's text as it is in the file. An empty line prints its number alone, with no trailing space. Header lines (`── …`), the outline form, and every message of `show` are unchanged. The budget is still counted in bytes of output, so the same budget now holds more lines.

No other command changes its rows: `search` and `callers` keep theirs.

Example: `gx show src/store.rs:36-43`

```
── src/store.rs:36-43  lines 36-43
36 pub fn load(store: &mut Store, key: &str) -> usize {
37     if key.is_empty() {
38         log("load: empty key");
39         return 0;
40     }
41     store.keys.push(key.to_string());
42     1
43 }
```

Example: `gx show src/store.rs:3-5` (line 4 is empty)

```
── src/store.rs:3-5  lines 3-5
3 }
4
5 pub trait Backend {
```

Example: `gx show load_all`

```
── src/store.rs:27-33  impl Store > fn load_all
27     pub fn load_all(&mut self) -> usize {
28         let mut n = 0;
29         for key in self.keys.clone() {
30             n += load(self, &key);
31         }
32         n
33     }
```

### B. Look-up by name without parsing everything

`def`, `show` with a symbol query, `callers`, `impls` and `matches` each look for one or more names. A file whose text does not contain a name cannot hold a definition, an implementation, a call site or a pattern for it. These commands must stop parsing such files.

**The constraint is that no output changes.** Counts such as `searched <F> Rust files` keep their present meaning (the files considered, parsed or not). Classification of test code keeps its present result, including for files that are test code only because another file declares them under `#[cfg(test)]` (spec 0001, section G); whatever has to be read to decide that must still be read, but need not be a full parse of every file. The `similar identifiers` line of `callers` is computed on text, as today.

How to do it is the implementer's choice, within these limits: no new dependency, no cache or index on disk, no change of output.

**Targets, to be reported, not enforced by a test.** A copy of nushell is at `/home/claude/bench/src/nushell` (read-only: do not modify it, do not run cargo in it). With the release build, on that repository, each of these should take under 0.4 s; report the time of each before and after:

```
gx def eval_hook
gx show eval_hook
gx callers eval_hook
gx callers leave_instruction --depth 3
gx impls Debugger
gx matches HistoryFileFormat
```

If a target cannot be met without breaking the constraint, keep the constraint and report the time reached and what stands in the way.

**Check of the constraint.** For each of the six commands above, and for `gx def new`, `gx callers open --no-tests`, `gx impls Command --budget 3000` and `gx matches Value --budget 3000`, the output on that repository must be byte for byte the same with the build before this spec and the build after it, except for the rows of `show` changed by section A. Keep a copy of the present binary before you start, and report the result of each comparison.

### C. A `+` segment without a command

In a batch, a segment whose first word is not the name of a command is run with the command of the segment before it. Options are not carried over, only the command word. The `===` line shows the command as it was run. The first segment must name its command, as today.

A consequence: to look up a symbol whose name is also the name of a command (`show`, `search`, `def`, …) in a later segment, the command has to be written.

Example: `gx show src/store.rs:36-37 + src/lib.rs:7-10`

```
=== show src/store.rs:36-37
── src/store.rs:36-37  lines 36-37
36 pub fn load(store: &mut Store, key: &str) -> usize {
37     if key.is_empty() {
=== show src/lib.rs:7-10
── src/lib.rs:7-10  lines 7-10
7 pub enum State {
8     Idle,
9     Busy,
10 }
```

### D. `callers --no-tests` says what it leaves out at every level

With `--no-tests`, a section of level 2 or beyond whose call sites include some in test code prints, after its groups (or directly after its `level` line if it lists none): `not listed: <n> call site(s) in test code (drop --no-tests to list)`, n being the number left out of that section. The count on the `level` line is unchanged: it counts every call site.

Example: `gx callers refresh --no-tests`

```
callers of refresh — 2 call sites in 1 file (in test/example code: 0) · searched 2 Rust files
  defined  src/lib.rs:28-38  fn refresh
src/lib.rs
  fn tick  [40-47]
       41  cond    for _ in 0..2 {
       42  call    if refresh(store, state, false) > 0 {
       46  call    refresh(store, state, true)
level 2 — callers of tick — 1 call site
not listed: 1 call site in test code (drop --no-tests to list)
```

### E. `show` with a file next to other targets

Today, in `gx show src/lib.rs src/store.rs:1-3`, the first argument is read as a path and nothing of `src/lib.rs` is printed, without a word. New rule: in a `show` command that has no symbol query, an argument that is an existing file and is not followed by a bare range that applies to it is a whole-file target, as in section E of spec 0002, at its place in argument order.

When the command has a symbol query, files keep their present role (they narrow where the symbol is looked for, and give bare ranges their file); nothing changes there.

Example: `gx show src/store.rs src/lib.rs:7-10` prints exactly what `gx show src/store.rs:1-45 src/lib.rs:7-10` prints.

Unchanged: `gx show src/store.rs 36-37 log` and `gx show load_all src/store.rs` print the same blocks as today (with the rows of section A).

## Code organisation and tests

1. Work on branch `impl/0003-compact-show-fast-names`.
2. Every example above is a golden test on the `flow` fixture, named `spec3_<something>`, and its golden file must equal the text given here. The example of section E is tested by comparing the two outputs.
3. Section A changes every golden file that contains rows of `show`. Regenerate them. List in your report every golden file that changed. No golden file may change for any reason other than section A; in particular section B must change none.
4. The examples printed in specs 0001 and 0002 are superseded where section A changes them. Do not edit those specs.
5. Update `gx/README.md` where it shows output of `show`.

## Acceptance tests

- `cargo fmt --check`, `cargo build --release` and `cargo test` pass in `gx/` with no warning.
- Every example above produces exactly the output shown, run from `gx/tests/fixtures/flow/`.
- The check of section B passes on every listed command.
- The times of section B are reported, before and after.
- `gx src/store.rs:36-37` (a first segment without a command) still fails as it does today.

## Out of scope

- A folded view, reading focused on a name, and any other way of printing less source than was asked for.
- Changing the rows of `search` and `callers`.
- A cache or index on disk, and parallel parsing. If look-up by name is still slow after section B, say so in the report; that is for a later spec.
- The speed of a `search` whose pattern matches in very many files.
- Resolving receivers or types.

## Open questions

None. If an example in this spec contradicts a rule in this spec, stop and report it; do not pick one.

## Implementation notes

Written by the Rust implementer (claude-opus-5-5), branch `impl/0003-compact-show-fast-names`.

**B.** Every Rust file is still walked and read (so `searched <F> Rust files` and the `#[cfg(test)] mod x;` scan of spec 0001, section G, are unchanged, the latter still on text only). Parsing became lazy (`RustFile::parsed`). A file is parsed only if every whitespace-separated piece of the name looked for occurs in its text: the last segment of the query for `def` / `show` / `callers` definitions, the function name for `callers` (`named`; call sites already required a whole-word match on text), the trait name for `impls`, and the base name of the enum for `matches` (which also covers `Self::` inside an impl of it). Each compared name is text taken from the file, at most with whitespace collapsed, so a file that fails the test holds no match. Before / after, median of 5 runs, 2 cores, on nushell: def eval_hook 2936 / 66 ms; show eval_hook 2585 / 63 ms; callers eval_hook 2744 / 101 ms; callers leave_instruction --depth 3 3018 / 80 ms; impls Debugger 2986 / 84 ms; matches HistoryFileFormat 5646 / 126 ms. All ten outputs of the check are identical (show eval_hook after converting the old rows to section A's form).

**C / spec 0001, section E: contradiction, not settled.** With section C, the segment `bogus` of the spec 0001 batch example runs as `show bogus`, which changes the golden file `spec_e_batch.out`; item 3 above says no golden file may change except through section A. That test is marked `#[ignore]` and its golden file keeps the spec 0001 text with only the rows of section A changed, pending a decision.
After the research lead ruled that section C holds, the test was un-ignored, its golden file regenerated (`=== show bogus`, `── bogus: no such symbol · searched 3 Rust files`) and its expected exit code set to 0.

**E: two points read literally, to be confirmed.** (1) A bare range placed before the file (`gx show 36-37 src/store.rs`) still applies to that file and the file is not also shown whole, as today, although the rule says "not followed by". (2) An argument that is classified as a symbol query by spec 0001 but printed as `no such file` (`src/nope.rs`, `src/nope.rs:1-3`) still counts as a symbol query, so `gx show src/nope.rs src/store.rs` prints only the `no such file` line, as today.

**C: edge cases.** The command words are those `gx` accepts, including `s`, `help`, `-h`, `--help`. A segment after an unknown command inherits that unknown word (`gx bogus + x` reports `unknown command: bogus` twice). After an empty segment (`+ +`) nothing is inherited.

## Review by the research lead

Accepted and merged on 2026-11-29. `cargo fmt --check`, the release build and the 65 tests pass with no warning and nothing ignored. The five examples were reproduced byte for byte by a script that does not use the implementer's tests.

On nushell, the 55 commands of the subjects of held-out run 2 were replayed with the build before and the build after. 54 outputs are identical once the rows of `show` are converted; the other is the batch that used to fail and now runs (section C). Those 55 commands took 68.6 s in total before and 4.8 s after. Their output went from 285,152 to 272,773 bytes.

Rulings:

- The contradiction between section C and item 3 of "Code organisation and tests" was a defect of this spec, the second time a spec of this project contradicts itself. Section C holds. Item 3 should have named section C as a reason for a golden file to change.
- Section E: a bare range applies to its file whatever the order of the arguments. Accepted as implemented.
- Section E: an argument that names a missing file still counts as a symbol query, so `gx show src/nope.rs src/store.rs` prints the missing-file line and nothing of the second file. Accepted for now; it remains a silence to remove.
- Section C, edge cases: accepted as implemented.

Seen during the review and left for a later spec: `gx` panics with "Broken pipe" when its output is piped into a command that stops reading, such as `head`.
