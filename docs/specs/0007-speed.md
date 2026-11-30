# 0007 — The same answers, sooner

- Status: ready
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
