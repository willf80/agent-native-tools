# Answers that resolve types: design note

- Status: proposal, for the owner's review. No Rust is to be written from this note.
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-29

## What this is about

`gx` works on syntax. It knows that a line calls something named `open`; it does not know which `open`. Where a name is shared it says so (`3 functions are named open: receivers are not resolved`) and stops following. The question of this note is what it would take to answer exactly, what that would cost, and how to find out whether it is worth building before building it.

Four comparisons with agents have shown no token saving of the size this project hoped for. They have shown fewer round trips with `gx` and answers at least as complete. Exact answers are a bet on those two, not on tokens.

## How often are names not enough? Measured

Scripts: [`bench/analysis/semantic/`](../../bench/analysis/semantic/). They parse every Rust file of the three benchmark repositories with tree-sitter. They read no benchmark question.

**By function.** A little over half of all functions have a name no other function in their repository has.

| | helix | nushell | zed |
|---|---|---|---|
| Functions | 4,034 | 25,071 | 61,211 |
| With a name defined only once | 61 % | 55 % | 53 % |

For those, `gx callers` is right about calls written `name(…)` or `path::name(…)`. For the other half it lists every call to any function of that name.

**By call site.** Taking the call sites whose callee name is defined somewhere in the repository:

| How the call can be attributed to one definition | helix | nushell | zed |
|---|---|---|---|
| The name is defined once | 39.8 % | 28.2 % | 19.8 % |
| The call names its owner (`Type::f`, `Self::f`, `self.f` inside an impl) and that owner has one such function | 7.5 % | 11.2 % | 6.2 % |
| Neither: only the receiver's type can tell | 52.8 % | 60.6 % | 74.0 % |

The larger the repository, the more names collide: on zed three call sites in four cannot be attributed by syntax. That figure counts every `x.len()` and `y.new()`, so it overstates how often it matters for a function an agent asks about; the per-function table is the fairer picture of that. Even in the first row, a method call is uncertain: a method of the standard library or of a dependency with the same name would match too. Method calls are between 13 % and 25 % of all in-repository call sites in that row.

**Can types written in the source settle the rest?** Of the method calls with a shared name:

| The receiver is | helix | nushell | zed |
|---|---|---|---|
| `self`, a parameter, an annotated or constructed local, or `self.field`, of a type that has such a method | 14.5 % | 17.9 % | 15.6 % |
| The same, but the type has no such method in the repository (so the call goes elsewhere: standard library, dependency, trait default) | 23.5 % | 13.6 % | 15.3 % |
| Anything else: an unannotated local, the result of another call, a chain | 62 % | 68 % | 69 % |

So reading the types that are written down settles about a third of these calls, half of them by attributing the call and half by ruling the repository's functions out. Two thirds need real type inference.

## Three ways to do it

**A. Stay syntactic, and say what is certain.** Inside `gx`, with tree-sitter only: attribute calls that name their owner, attribute or exclude method calls whose receiver type is written nearby, and print three classes for a query such as `gx callers Store::open`: certain, possible (receiver unknown), excluded (the call names another owner). No setup, works on any checkout at once, like the rest of the tool. It makes about 6 % to 11 % more call sites exact and settles about a third of ambiguous method calls. It does not make the tool exact.

**B. Ask a compiler front end.** rust-analyzer resolves names and infers types. It can serve queries as a language server or, as far as the research lead knows, export a whole-project index in the SCIP format (to be verified against its documentation; it could not be run here). Either way the price is of another order: the toolchain and its standard-library sources, the dependency graph fetched, build scripts and procedural macros run, and on a large workspace minutes to hours and gigabytes of memory before the first answer. It only works on code that loads as a Cargo project.

It could not be installed in the environment this project runs in: the toolchain's download host is not reachable from it, and the GitHub API for the rust-analyzer repository is not enabled for the session. Building it from source is possible and has not been tried. So no cost of B is measured in this note.

**C. Both.** `gx` reads an index when one exists (made by the user or by continuous integration) and answers exactly; otherwise it answers as in A; and in both cases the reply says which kind of answer it is.

## How to find out before building

Two lessons from the day apply. A folded view and a focused view of source looked obviously useful and failed a one-hour offline test. And three predictions in four about what would help agents were wrong. So:

1. **Ground truth first, no Rust.** Obtain a rust-analyzer index of helix and of nushell, on the owner's machine or by building rust-analyzer from source here. For a few hundred functions drawn at random, compare what `gx callers` lists today with the exact references. That gives the precision and recall of the present tool, by kind of name, and the size of what A would fix and what only B can.

2. **An oracle run, still no Rust.** With that index, a few lines of Python can answer `callers` and "who overrides this method" exactly. Give agents that as a third condition, next to grep and to `gx` as it is, on questions that turn on telling same-named functions apart. If an exact answer handed over for nothing does not reduce calls or raise the number of exact answers, building B will not either.

3. **Then decide** between A, B, C and nothing, on those two results.

What to measure is not tokens. It is exactness against ground truth (step 1), and with agents the number of exact answers, the number of wrong inclusions in them, and tool calls (step 2), with the cost that counts calls as registered secondary measure.

## What the research lead expects

Stated so that it can be checked. In the runs so far, the questions that depended on same-named functions (which implementations override a method, which matches break) were answered correctly by both conditions, by reading. Exact answers would save that reading. The expectation is a gain in calls and time on such questions, small overall, and no gain in tokens. The oracle run is cheap enough to settle it.

## Smaller things this note found along the way

- "Who overrides this trait method" deserves a direct answer today, without types: it is a question about `impl` blocks, which syntax sees. On zed it cost `gx` 6,000 bytes twice through `gx impls`.
- When a method call's receiver has a written type that lacks the method, the call can be excluded from `callers` with certainty. That is precision gained without inference.
