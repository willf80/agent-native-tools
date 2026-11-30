# 0007 — The same answers, sooner

- Status: implemented
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-30

## Problem

A structured answer costs a parse of every file it draws on, and `gx` parses them one after another. On a large repository a common name makes that seconds, where grep answers in tens of milliseconds and `gx --plain` in a quarter of a second. An agent waits for each of them.

## Evidence

Build of spec 0006, median of three runs, on a machine with 2 cores ([`bench/analysis/speed/timing.py`](../../bench/analysis/speed/timing.py)). zed is 1.9 million lines of Rust; angular `packages/` 1.1 million lines of TypeScript; jellyfin 376,000 lines of C#.

| Repository | Command | Time |
| --- | --- | --- |
| zed | `gx search copy_on_select` | 246 ms |
| zed | `gx search TODO` | 3171 ms |
| zed | `gx search "fn new"` | 6336 ms |
| zed | `gx search "impl .* for"` | 7249 ms |
| zed | `gx search "fn new" --plain` | 231 ms |
| zed | `gx def Workspace` | 4042 ms |
| zed | `gx def new` | 9214 ms |
| zed | `gx callers refresh` | 5168 ms |
| zed | `gx callers new` | 11423 ms |
| zed | `gx impls Render` | 4419 ms |
| zed | `gx show crates/editor/src/editor.rs:100-160` | 4 ms |
| zed | `gx outline crates/editor/src/editor.rs` | 60 ms |
| nushell | `gx search ShellError` | 1443 ms |
| nushell | `gx callers eval_block` | 215 ms |
| helix | `gx search Selection` | 281 ms |
| helix | `gx callers apply` | 282 ms |
| angular | `gx search Injectable packages` | 902 ms |
| angular | `gx callers inject packages` | 2601 ms |
| angular | `gx def Router packages` | 781 ms |
| angular | `gx impls OnInit packages` | 883 ms |
| jellyfin | `gx search ILogger` | 842 ms |
| jellyfin | `gx callers GetItemById` | 446 ms |
| jellyfin | `gx def BaseItem` | 1563 ms |
| jellyfin | `gx impls BaseItem` | 1606 ms |
|  | total | 63.4 s |

Where the time goes: the 169 Rust files of zed that hold `TODO` are 21.9 MB; parsing them alone, with the same grammar, takes 2.3 s of the 3.2 s (9.7 MB a second). Reading and matching every file takes 0.2 s (the `--plain` line). So the time is parsing, it is proportional to the bytes of the files drawn on, and the files are independent of one another.

## Principle

Nothing an agent reads changes. Only the time does.

## Interface

### A. No output changes

For every command, every option and every thread count, standard output, standard error and the exit status are byte for byte what the build of spec 0006 gives. This is the whole contract of this spec; sections B and C say how the time is to be gained.

### B. Files are handled in parallel

Reading a file, matching it, parsing it, and everything computed from one file alone (its symbols, the tags of its hits, their conditions and guards, its call sites, its definitions, its impls) is done on several threads, for every command that reads more than one file. What is gathered is put back in the order of today before anything is printed, so that section A holds.

The number of threads is the number the system reports as available, and at most 16. The environment variable `GX_THREADS` sets it; `GX_THREADS=1` means no thread is started and the work is done as today. A value that is not a whole number above 0 is ignored.

### C. No file is parsed twice for one answer

Within one command (one part of a batch), a file is read and parsed at most once, whatever the number of passes the command makes over its hits. If the present code already guarantees it, say so in the notes; if not, make it so.

## Code organisation and tests

1. Work on branch `impl/0007-speed`.
2. The parallel step is one helper used by every command, not a change repeated in each. Standard threads or the `rayon` crate; say which and why in the notes.
3. No golden file may change, and no test may be made to depend on timing. If a golden file changes, stop and report it.
4. Run the whole test suite with `GX_THREADS=1`, `GX_THREADS=2` and `GX_THREADS=7` (a test that runs the binary with each value on a few commands of the fixtures and compares the outputs is enough; say how you did it).
5. Add a test for `GX_THREADS=0` and `GX_THREADS=abc` (ignored, same output).
6. Update `gx/README.md` (one line on `GX_THREADS`). The help text does not change.

## Acceptance tests

- `cargo fmt --check`, `cargo build --release` and `cargo test` pass in `gx/` with no warning and nothing ignored, ten runs in a row.
- The research lead runs `timing.py` with the build of spec 0006 and this one: every output identical; with `GX_THREADS=1` the total is within 5 % of the build of spec 0006; with 2 threads the total is at least a third lower.
- The research lead runs the 311 commands of the earlier runs with both builds: every output identical.

## Out of scope

- Keeping parse results between two commands (a cache on disk, an index). It would help more than threads on a machine with few cores, and it brings state to keep right; it waits for a measure of how much agents lose to waiting.
- Not classifying hits that a mode does not show (`-l`). It changes what the header says.
- A faster parser.

## Open questions

None. If two rules of this spec contradict each other, stop and report it; do not pick one.

## Implementation notes

Rust implementer (claude-opus-5-5), 2026-11-30, branch `impl/0007-speed`. Each numbered point is a choice the spec does not settle, or a fact the research lead should rule on.

1. **Threads: standard threads, not `rayon`.** `gx/src/par.rs` holds the one helper, `par::map(items, f)`: `std::thread::scope`, the items taken one at a time from an atomic counter (files differ widely in size, so a fixed split would leave a thread idle), each result tagged with its index and put back in item order before it is returned. `par::any` is `map` with an early-stop flag. No dependency is added; `rayon` is not in the crate cache of this machine, and `map` is all the work needs.
2. **What "the number of threads" counts.** The calling thread works too: `GX_THREADS=n` means n threads working, n − 1 started. No more threads than items are started. With one thread, or at most one item, no thread is started and the items are done in order on the calling thread.
3. **`GX_THREADS` is capped at 16 too.** I read "the number of threads is … at most 16" as a bound on the number whichever way it is set, so `GX_THREADS=50` gives 16. It also keeps a large value from trying to start thousands of threads.
4. **What counts as "a whole number above 0".** Digits only: `7` and `07` are 7; `0`, `000`, `abc`, the empty string, `-1`, `+2`, ` 2` and `2.5` are ignored. A string of digits too large for the machine's integers is read as above 16, so 16.
5. **What runs on threads.** Reading the files of `search`, of the code commands (`load`) and of `files`; the `#[cfg(test)] mod` scan of a package; matching and the choice of a pattern's reading (`par::any`); parsing; tags, symbols, `cond` and `guard` lines; call sites (`callers`, at every level); definitions (`find`, used by `def`, `show <name>` and `callers`); the count of functions sharing a name; impl rows; match sites; the similar-identifiers count; the outlines of several files; the files named to `show`. Rendering, budgets and everything that crosses files stay sequential, after the results are back in order.
6. **Section C did not hold for `search`; it does now.** Before: (a) a result of at most 10 lines read and parsed every file hit a second time to get its `cond` and `guard` lines; (b) each `-e` pattern read and parsed every file again; (c) trying the readings of a pattern, and the similar-identifiers line, read the files again. Now each input is read once, up front; one pass handles every pattern, with one parse per file shared by all of them; the `cond` and `guard` lines of a small result are computed from syntax trees kept during that pass. A tree is kept only while its pattern has at most 10 hit lines so far (an atomic count across threads), so at most about 10 trees per pattern are held, and none once a pattern is past 10. For `callers`, `def`, `impls`, `matches` and `show <name>`, C already held: a file's parse is made on first use and kept (`OnceCell`, now `OnceLock` so that threads can share it). `show` of a whole file too long for the budget read the file again for its outline; it now outlines the text already read.
7. **Reads that remain beyond one per answer (for a ruling).** The scan for `#[cfg(test)] mod x;` reads every Rust file of the package of each path, a set that can be larger than the files searched, and is a separate read from the main one, as before (a regex scan, no parse; now on threads). Merging it with the main read would mean keeping every Rust file of the package in memory, keyed by canonical path; on zed the whole scan and walk take about 0.1 s. `show <name> <file>:<A>-<B>` reads the file of the range once for the range and once more if the name lookup loads it. Each part of a batch reads on its own, as the spec allows.
8. **Limit: memory.** Reading each input once means `search` holds the text of every file searched until it is done, instead of one at a time. Peak resident memory on zed, build of spec 0006 → this build: `search copy_on_select` 21 → 99 MB, `search TODO` 76 → 216 MB; `def new` 1931 → 1932 MB and `callers new` 2042 → 2043 MB (those commands already kept every text and every parse).
9. **Limit: freeing the syntax trees is sequential.** At the end of `def`, `callers`, `impls`, `matches` and `show <name>`, dropping the kept parses takes about 0.7 s on `gx def Workspace` in zed (of 2.4 s with 2 threads). Dropping them on several threads was tried and was slower (allocator contention), and was removed. Dropping a tree right after its symbols are read, for the commands that need no tree (`def`, `impls`, `show`), would remove most of it; it is not done, since the spec asks only for threads.
10. **Tests (items 4 and 5).** Every run of the binary in `gx/tests/golden.rs` now goes through `gx_in`, which runs it with `GX_THREADS` unset, `1`, `2` and `7` and fails unless standard output, standard error and exit status agree byte for byte; the golden comparison then uses that output. So the whole suite (176 tests before this spec) runs under the four values; the broken-pipe and `| head -1` tests loop over the four values themselves. New tests: `spec7_many_files_same_output_for_every_thread_count` (35 commands, most options of every command, on a generated tree of 85 files (Rust, TypeScript, C#, one binary file), including small results spread over 10 files and results just past 10), `spec7_own_source_same_output_for_every_thread_count` (9 commands on gx's own `src`), `spec7_bad_thread_counts_are_ignored` (`0`, `abc`, empty, `-1`, `2.5`, ` 2` against unset, on 6 commands), and unit tests in `par.rs` for the parsing of `GX_THREADS`, the order of `map` and `any`. 191 tests in all (12 unit, 179 golden). No golden file changed. `cargo fmt --check`, `cargo build --release` (no warning) and `cargo test` passed ten runs in a row; nothing is ignored, no test depends on timing.
11. **Measured** (2 cores; `timing.py`, median of three; build of spec 0006 → this build):
    - threads unset (2 on this machine): total 63.7 s → 38.9 s (−39 %); every output identical. Largest: zed `search "fn new"` 6812 → 3666 ms, `callers new` 11392 → 7177 ms, `def new` 9987 → 6553 ms.
    - `GX_THREADS=1`: total 64.5 s → 64.9 s (+0.6 %); every output identical. Single commands differ by up to ±9 % between runs of the same binary on this machine; five runs of zed `search TODO` gave medians 3181 and 3002 ms.
    - 43 further commands on the five repositories (every command, several options, a batch), build of spec 0006 against this build with `GX_THREADS` unset, 1, 2 and 7: every standard output, standard error and exit status identical.

**After review** (2026-11-30, the research lead's addition on memory, commit `1eaf0b2`). `search` reads each input inside the parallel step. It keeps the text of a file with hits only for context lines (`-A`, `-B`, `-C`) and `--plain`. The `cond` and `guard` lines a small result may need are computed while the file is parsed, while its pattern has at most 10 hit lines so far, so no tree is kept. Each pattern is searched under its first reading. Only a pattern whose first reading matches no line is tried under its other readings, reading the files again, and then searched again under the reading chosen; this is the relaxation the review allows. `def`, `impls`, `matches` and `show <name>` look at each file once, in one parallel step per command (all the queries of `def` and `show` together). Each file's text and tree are dropped in the worker; only what is printed later is kept: rows for `def` and `matches`, the subject and implementer symbols for `impls`, and for `show` the symbols found and the text of a file while its query has at most 3 matches so far. `callers` no longer copies the text of the files hit, but still keeps the text and tree of every file it reads (point 13). Peak resident memory (`/tmp/peak.py`) and time (median of three) in zed, on 2 cores:

| Command | 0006 | 0007, `4faaf83` | 0007, `1eaf0b2` |
| --- | --- | --- | --- |
| `gx search copy_on_select` | 21 MB, 190 ms | 99 MB, 134 ms | 29 MB, 114 ms |
| `gx search TODO` | 76 MB, 2833 ms | 216 MB, 1478 ms | 105 MB, 1521 ms |
| `gx def Workspace` | 846 MB, 4138 ms | 847 MB, 2557 ms | 95 MB, 1759 ms |
| `gx callers refresh` | 979 MB, 5026 ms | 979 MB, 3010 ms | 971 MB, 3178 ms |
| `gx impls Render` | 887 MB, 4449 ms | 889 MB, 2683 ms | 101 MB, 1781 ms |

With `GX_THREADS=1`, `search copy_on_select` peaks at 22 MB and `search TODO` at 70 MB. The rest of the peak with two threads is a second parse running at the same time, plus memory the allocator keeps per thread. `timing.py`, 0006 against `1eaf0b2`: total 62.7 s → 32.2 s with threads unset, and 62.4 s → 59.6 s (−4.5 %) with `GX_THREADS=1`; every output identical in both runs. These were also identical, between the build of spec 0006 and `1eaf0b2`: the 43 further commands of point 11 with `GX_THREADS` unset, 1, 2 and 7, and the 40 commands of the many-files test. Five commands were added to that test: patterns retried under other readings, with several `-e`, with `--plain` and with `-v`; and `show` with several names at once. 191 tests; `cargo fmt --check`, `cargo build --release` (no warning) and `cargo test` passed ten runs in a row. No golden file changed.

12. **Still read twice (for a ruling).** The similar-identifiers line needs every text, since words that contain the one matched word may be in files with no hit. That word is known only once every file has been searched. So when the line is printed (exactly one matched word, no `-v`), the inputs are read a second time, in parallel, each dropped once counted, as the build of spec 0006 did. The only way to read them once is to keep every text until the end, which is what the review rules out. This case is not covered by the relaxation the review allows.
13. **`callers`: rule B of the review and section C contradict each other; I did not pick one.** The review asks `callers` to keep only the files that hold a call site or a definition to print. But level 2 and beyond (the default `--depth` is 2) look up the callers of names that are only known once level 1 is printed, in every file: their call sites and the count of functions with each name. If only the files of level 1 are kept, every other file has to be read and parsed again at each later level, against section C. If every file is kept, the memory stays as it is (971 MB for `callers refresh`). A middle course, keeping texts and symbols but not trees and parsing again at later levels only the files whose text holds the name, still parses some files twice. `callers` is left as it was, apart from no longer copying the text of the files hit, until this is ruled.

## Review by the research lead

Accepted and merged on 2026-11-30. `cargo fmt --check`, the release build and the 191 tests pass with no warning and nothing ignored, five runs in a row. No golden file changed. Every test that runs the binary now runs it with `GX_THREADS` unset, 1, 2 and 7 and compares the four outputs.

**Section A, checked on real code.** The 24 commands of `timing.py` on five repositories: every output identical to the build of spec 0006, with all threads and with one. The 311 commands of the earlier runs: 311 identical. The comparison with the prototype of spec 0006 again: outline identical on 7,808 files.

**Time**, median of three runs, 2 cores:

| Repository | Command | Spec 0006 | Spec 0007 |
|---|---|---|---|
| zed | `gx search copy_on_select` | 233 ms | 144 ms |
| zed | `gx search TODO` | 3163 ms | 1563 ms |
| zed | `gx search "fn new"` | 6405 ms | 3224 ms |
| zed | `gx search "impl .* for"` | 7368 ms | 3534 ms |
| zed | `gx search "fn new" --plain` | 236 ms | 196 ms |
| zed | `gx def Workspace` | 4049 ms | 1838 ms |
| zed | `gx def new` | 9455 ms | 4195 ms |
| zed | `gx callers refresh` | 4664 ms | 3063 ms |
| zed | `gx callers new` | 11799 ms | 7005 ms |
| zed | `gx impls Render` | 4434 ms | 2060 ms |
| zed | `gx show crates/editor/src/editor.rs:100-160` | 5 ms | 4 ms |
| zed | `gx outline crates/editor/src/editor.rs` | 66 ms | 65 ms |
| nushell | `gx search ShellError` | 1537 ms | 814 ms |
| nushell | `gx callers eval_block` | 224 ms | 141 ms |
| helix | `gx search Selection` | 214 ms | 129 ms |
| helix | `gx callers apply` | 274 ms | 177 ms |
| angular | `gx search Injectable packages` | 897 ms | 502 ms |
| angular | `gx callers inject packages` | 2585 ms | 1559 ms |
| angular | `gx def Router packages` | 801 ms | 368 ms |
| angular | `gx impls OnInit packages` | 836 ms | 408 ms |
| jellyfin | `gx search ILogger` | 772 ms | 446 ms |
| jellyfin | `gx callers GetItemById` | 455 ms | 284 ms |
| jellyfin | `gx def BaseItem` | 1532 ms | 738 ms |
| jellyfin | `gx impls BaseItem` | 1728 ms | 776 ms |
|---|---|---|---|

With `GX_THREADS=1` the total is 60.3 s against 62.8 s for the build of spec 0006. The gain with two threads is close to what two cores allow; a machine with more cores should gain more, and that has not been measured.

**Memory, added after review.** The first commit of this spec made `search` hold the text of every file searched (21 MB to 98 MB for a search with few hits on zed). The implementer was asked to undo that and, following a remark of its own, to free each file's syntax tree as soon as the file has given what the command needs. Peak resident memory on zed:

| Command | Spec 0006 | Spec 0007 |
|---|---|---|
| `gx search copy_on_select` | 21 MB | 29 MB |
| `gx search TODO` | 76 MB | 105 MB |
| `gx def Workspace` | 846 MB | 90 MB |
| `gx impls Render` | 888 MB | 96 MB |
| `gx callers refresh` | 979 MB | 971 MB |
| `gx callers new` | 2,042 MB | 1,981 MB |

`def` and `impls` are also faster for it: freeing the trees one after another at the end was a quarter of their time.

**Rulings.** Points 1 to 4 accepted. Point 12 accepted: the line of similar identifiers reads the files a second time, since holding every text until the end was ruled out. Section C is relaxed for it, and for a pattern tried under another reading.

**Point 13 is left open, and is the gap of this spec.** `callers` still holds the tree of every file it looked at, because its second level asks, of every file, who calls names that are only known once the first level is done: about 1 GB for an ordinary name on zed, 2 GB for a name found everywhere. This was so before this spec and is unchanged. The way out is to keep, per file, a short list of its call sites and not its tree; it changes how `callers` is built and deserves a spec of its own.
