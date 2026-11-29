# Pilot question set: ripgrep

- Repository: [BurntSushi/ripgrep](https://github.com/BurntSushi/ripgrep), version 16.0.0 plus two commits
- Pinned commit: `3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f` (2026-11-24)
- Size: about 58,500 lines of Rust, ten directories under `crates/`
- All `file:line` references below were re-read against this commit.

Each entry gives the question as translated into English, the French text actually sent to the agents, the reference answer, the evidence, and the prediction written before the baseline run of why grep should struggle. All twelve predictions of difficulty failed: the grep baseline answered every question correctly (see [`../results/baseline-a/`](../results/baseline-a/)).

Status of the reference answers: written and verified by reading by one author, not yet reviewed by a second person. I1 and I3 state what stops compiling; that was not checked by compiling.

## Localisation

### L1

**Question.** Where is rg's exit code (0, 1 or 2) computed at the end of a search?

**As asked (French).** Où est calculé le code de sortie de rg (0, 1 ou 2) à la fin d'une recherche ?

**Reference answer.** In `run()` in `crates/core/main.rs`: 0 if there was at least one match and either `--quiet` is on or no error was reported; 2 if an error was reported (`messages::errored()`); 1 otherwise. Upstream, `main()` returns 0 on a broken pipe and 2 on any other fatal error.

**Evidence.** `crates/core/main.rs:94-100` (run), `crates/core/main.rs:44-65` (main)

**Predicted grep trap.** `ExitCode::from` appears 9 times in `main.rs` (type listing, generation, help); the search path has to be isolated.

### L2

**Question.** Which byte triggers binary file detection, and where is the difference decided between a file passed explicitly and a file found by directory traversal?

**As asked (French).** Quel octet déclenche la détection de fichier binaire, et où est décidée la différence de traitement entre un fichier passé explicitement et un fichier trouvé par parcours ?

**Reference answer.** The NUL byte (`\x00`), in `BinaryDetection::from_low_args`. Explicit file: `convert` strategy (the search is never abandoned). Implicit file: `quit` by default, `convert` with `--binary`. Both become `none` with `-a/--text` or `--null-data`. The per-file choice is made in `SearchWorker::search`, based on `Haystack::is_explicit` (stdin, or a depth-0 entry that is not a directory).

**Evidence.** `crates/core/flags/hiargs.rs:1317-1333`, `crates/core/search.rs:249-253`, `crates/core/haystack.rs:131-139`

**Predicted grep trap.** Three types are named `BinaryDetection` (in `crates/core`, in grep-searcher, and in its `line_buffer` module); the rule is in the first, the mechanics in the other two.

### L3

**Question.** Where is the "smart case" rule implemented (case-insensitive unless the pattern contains an uppercase letter)? Is there a single implementation?

**As asked (French).** Où est implémentée la règle « smart case » (insensible à la casse sauf si le motif contient une majuscule) ? Y a-t-il une seule implémentation ?

**Reference answer.** No, there are two. Rust engine: `Config::is_case_insensitive`, based on an analysis of the pattern's AST (insensitive if the pattern has at least one literal and no uppercase literal). PCRE2 engine: a textual heuristic, `has_uppercase_literal`, which scans the pattern and skips the character after each backslash. On the rg side the option is passed in `matcher_rust` and `matcher_pcre2`.

**Evidence.** `crates/regex/src/config.rs:84-92`, `crates/regex/src/ast.rs:135-136`, `crates/pcre2/src/matcher.rs:64` and `422-432`, `crates/core/flags/hiargs.rs:437` and `489`

**Predicted grep trap.** Searching `case_smart` mostly returns setters and tests; one has to see that there are two different rules, not one.

## Impact

### I1

**Question.** A method with no default implementation is added to the `Sink` trait (crate grep-searcher). Which implementations must be completed for the whole workspace to compile, tests included?

**As asked (French).** On ajoute au trait Sink (crate grep-searcher) une méthode sans implémentation par défaut. Quelles implémentations faut-il compléter pour que tout le workspace compile, tests inclus ?

**Reference answer.** Nine implementations. Production (8): `StandardSink`, `JSONSink` and `SummarySink` in grep-printer; the two generic implementations for `&mut S` and `Box<S>`; the three closure sinks `UTF8`, `Lossy` and `Bytes`. Tests (1): `KitchenSink`, in a module compiled under `#[cfg(test)]`. None in the rg binary (`crates/core`). Today only `matched` is required.

**Evidence.** `crates/printer/src/standard.rs:772`, `crates/printer/src/json.rs:763`, `crates/printer/src/summary.rs:639`, `crates/searcher/src/sink.rs:225, 278, 544, 592, 642`, `crates/searcher/src/testutil.rs:128`

**Predicted grep trap.** The impl headers carry generics and three are indented inside a submodule: the naive pattern `^impl Sink for` finds one of nine.

### I2

**Question.** We want to change the signature of `Searcher::search_path` (crate grep-searcher). What are its call sites in the workspace?

**As asked (French).** On veut changer la signature de Searcher::search_path (crate grep-searcher). Quels sont ses sites d'appel dans le workspace ?

**Reference answer.** Four call sites. Three in the free function `search_path` of `crates/core/search.rs`, one per `Printer` variant (Standard, Summary, JSON). One in the `simplegrep` example. None in tests or doctests. Two namesakes in the same file are not concerned: the method `SearchWorker::search_path` (defined line 376, called lines 267, 333, 354, 366) and the free function `search_path` (defined line 414, called lines 381 and 383).

**Evidence.** `crates/searcher/src/searcher/mod.rs:658` (definition), `crates/core/search.rs:423, 431, 439`, `crates/grep/examples/simplegrep.rs:58`

**Predicted grep trap.** `grep search_path` returns 15 lines for three different symbols with the same name; only the receiver's type tells them apart.

### I3

**Question.** A variant is added to the `SearchMode` enum. Which `match` expressions stop compiling, and which places keep compiling without any signal?

**As asked (French).** On ajoute une variante à l'enum SearchMode. Quels match cessent de compiler, et quels endroits continuent de compiler sans rien signaler ?

**Reference answer.** Three exhaustive matches break, all in `crates/core/flags/hiargs.rs`: the computation of `line_number` in `HiArgs::from_low_args` (line 220) and the two choices of `SummaryKind` in `HiArgs::printer` (lines 586 and 597). Still compiling: two matches with a catch-all arm in `from_low_args` (lines 131-144 and 197-213) and three `matches!` (`main.rs:454`, `hiargs.rs:1432`, `defs.rs:3814`), which will treat the new variant as "other".

**Evidence.** `crates/core/flags/lowargs.rs:195` (enum), `crates/core/flags/hiargs.rs:220, 586, 597` (break), `crates/core/flags/hiargs.rs:131-144, 197-213, 1432`, `crates/core/main.rs:454`, `crates/core/flags/defs.rs:3814`

**Predicted grep trap.** `SearchMode::` appears on 58 lines; telling an exhaustive match from one with a `_` arm or a `matches!` means reading every site.

## Tracing

### T1

**Question.** With `rg -z pattern data.bin` (extension not recognised as compressed), by what path is the file read? Is mmap used?

**As asked (French).** Avec rg -z motif data.bin (extension non reconnue comme compressée), par quel chemin le fichier est-il lu ? Le mmap est-il utilisé ?

**Reference answer.** No mmap. `SearchZip::update` sets `args.search_zip`, which flows to `HiArgs.search_zip`, then `SearchWorkerBuilder::search_zip`; `build()` creates `decomp_builder`. In `SearchWorker::search`, `should_decompress` is false (no command for this extension) but `decomp_builder` exists, so `search_decompress_by_magic` runs and `DecompressionReaderBuilder::build_by_magic` reads 8 header bytes. With no recognised signature, the same open file is re-read in passthrough and the search goes through `search_reader` (buffered reader). It falls back to `search_path` only if no signature rule is defined.

**Evidence.** `crates/core/flags/defs.rs:6469-6470`, `crates/core/flags/hiargs.rs:330` and `725`, `crates/core/search.rs:71, 123, 245, 264-265, 349`, `crates/cli/src/decompress.rs:281-318`

**Predicted grep trap.** The flag changes name and shape at each layer (`SearchZip`, `search_zip`, `decomp_builder`); the last link no longer contains the word "zip".

### T2

**Question.** `rg pattern file.txt` on Linux: by what path does rg decide to read the file through mmap, and where is that path cut on macOS?

**As asked (French).** rg motif fichier.txt sous Linux : par quel chemin rg décide-t-il de lire le fichier via mmap, et où cette voie est-elle coupée sur macOS ?

**Reference answer.** `HiArgs::from_low_args`: in `MmapMode::Auto`, mmap is selected when there are at most 10 paths and all are files (unsafe call to `MmapChoice::auto`). `HiArgs::searcher` passes the choice to `SearcherBuilder::memory_map`. Then `Searcher::search_path` calls `search_file_maybe_path`, which calls `self.config.mmap.open`; `MmapChoice::open` does `Mmap::map`, and the search runs through `search_slice`. On macOS, `open` returns `None` unconditionally (`cfg!(target_os = "macos")`), hence the fallback to the generic reader.

**Evidence.** `crates/core/flags/hiargs.rs:239-266` and `747`, `crates/searcher/src/searcher/mod.rs:658, 693, 704, 720`, `crates/searcher/src/searcher/mmap.rs:65, 73, 84`

**Predicted grep trap.** The decision is spread over three files and two crates; the macOS exclusion is a `cfg!` inside a `pub(crate)` function, far from the heuristic.

### T3

**Question.** In the free function `search_path` (`crates/core/search.rs:414`), what is the concrete type of `M` with the default engine, and which `Matcher` impl actually runs?

**As asked (French).** Dans la fonction libre search_path (crates/core/search.rs:414), quel est le type concret de M avec le moteur par défaut, et quelle impl de Matcher est réellement exécutée ?

**Reference answer.** `M = &grep::regex::RegexMatcher`, because `SearchWorker::search_path` passes `m` bound by `ref`. The selected implementation is the generic impl of `Matcher` for `&M`, which forwards the trait's 25 methods to the impl for `RegexMatcher` in grep-regex. Then `&matcher` is passed to the sink and the searcher, that is `&&RegexMatcher`: the generic impl applies twice. Consequence: a method added to the trait with a default, but not forwarded by this impl, would silently fall back to the default with no compile error.

**Evidence.** `crates/core/search.rs:381, 414, 422-423`, `crates/matcher/src/lib.rs:1133`, `crates/regex/src/matcher.rs:409`

**Predicted grep trap.** No text links the call site to the impl that runs: the types have to be resolved (`ref m`, then `&matcher`) to reach the impl on `&M`.

## Absence

### A1

**Question.** Does the grep-searcher crate depend on a regex engine (crate `regex` or `grep-regex`) in its production code?

**As asked (French).** Le crate grep-searcher dépend-il d'un moteur regex (crate regex ou grep-regex) dans son code de production ?

**Reference answer.** No. `regex` and `grep-regex` appear only under `[dev-dependencies]`. The five occurrences in `src/` are all outside production: `testutil.rs` (3 occurrences; the module is declared under `#[cfg(test)]`), `glue.rs:1618` (inside the test module opened at line 353) and `lib.rs:43` (documentation example). In production the crate only knows the `grep_matcher::Matcher` trait.

**Evidence.** `crates/searcher/Cargo.toml:25-27`, `crates/searcher/src/lib.rs:43` and `105-106`, `crates/searcher/src/testutil.rs:8, 207, 306`, `crates/searcher/src/searcher/glue.rs:353` and `1618`

**Predicted grep trap.** grep finds 5 occurrences that look like uses; each has to be proven to be under `cfg(test)` or in a doctest.

### A2 (control)

**Question.** Is there any `unsafe` code in the workspace outside mmap handling and reading the host name?

**As asked (French).** Y a-t-il du code unsafe dans le workspace en dehors de la gestion du mmap et de la lecture du nom d'hôte ?

**Reference answer.** No. Five occurrences in all: two libc calls in `hostname.rs`, the declaration `unsafe fn auto` and the `Mmap::map` call in `mmap.rs`, and the call to `MmapChoice::auto` in `hiargs.rs`. Nothing in `tests/`, `fuzz/`, `benchsuite/` or `build.rs`.

**Evidence.** `crates/cli/src/hostname.rs:41` and `60`, `crates/searcher/src/searcher/mmap.rs:49` and `84`, `crates/core/flags/hiargs.rs:249`

**Predicted grep trap.** None: control question. grep returns exactly the 5 lines, and no gap between conditions is expected.

### A3

**Question.** Does the PCRE2 implementation of `Matcher` override `find_candidate_line`, `line_terminator` or `non_matching_bytes`?

**As asked (French).** L'implémentation PCRE2 de Matcher redéfinit-elle find_candidate_line, line_terminator ou non_matching_bytes ?

**Reference answer.** No. The impl for `RegexMatcher` in grep-pcre2 defines only 6 methods: `find_at`, `new_captures`, `capture_count`, `capture_index`, `try_find_iter` and `captures_at`. For the other three it inherits the trait defaults: `non_matching_bytes` and `line_terminator` return `None`, and `find_candidate_line` falls back to `shortest_match`. grep-regex overrides all three. Consequence: `is_line_by_line_fast`, which tests those two `None` values, always returns false with PCRE2.

**Evidence.** `crates/pcre2/src/matcher.rs:315-374`, `crates/matcher/src/lib.rs:1065, 1082, 1125-1130`, `crates/regex/src/matcher.rs:481, 486, 491`, `crates/searcher/src/searcher/core.rs:660-684`

**Predicted grep trap.** Proving an absence inside an impl block: grep finds the definitions elsewhere, but does not say there are none in this particular block.
