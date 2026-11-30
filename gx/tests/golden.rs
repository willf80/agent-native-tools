//! Golden tests: run the built `gx` binary with a fixture directory as the
//! working directory and compare its standard output, byte for byte, with a
//! file under `tests/golden/`. Setting `GX_BLESS=1` rewrites the golden files.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The values of `GX_THREADS` every run of gx in these tests is repeated
/// with (spec 0007, "Code organisation and tests", item 4): unset, 1, 2
/// and 7.
const THREADS: [Option<&str>; 4] = [None, Some("1"), Some("2"), Some("7")];

/// Runs `gx args` in `dir` with `GX_THREADS` set to `threads` (unset for
/// `None`) and `stdin` as standard input if given (else none).
fn gx_once(dir: &Path, args: &[&str], stdin: Option<&str>, threads: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gx"));
    cmd.args(args)
        .current_dir(dir)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match threads {
        Some(t) => cmd.env("GX_THREADS", t),
        None => cmd.env_remove("GX_THREADS"),
    };
    let mut child = cmd.spawn().expect("run gx");
    if let Some(input) = stdin {
        let mut w = child.stdin.take().expect("stdin");
        write_stdin(&mut w, input);
    }
    child.wait_with_output().expect("wait for gx")
}

/// Runs `gx args` in `dir` once for each value of [`THREADS`], checks that
/// standard output, standard error and exit status are the same byte for
/// byte for all of them (spec 0007, section A), and returns them.
fn gx_in(dir: &Path, args: &[&str], stdin: Option<&str>) -> Output {
    let first = gx_once(dir, args, stdin, THREADS[0]);
    for t in &THREADS[1..] {
        let out = gx_once(dir, args, stdin, *t);
        assert!(
            out.stdout == first.stdout && out.stderr == first.stderr && out.status == first.status,
            "`gx {}` in {} with GX_THREADS={t:?} differs from GX_THREADS unset\n\
             --- unset ({:?})\n{}{}--- {t:?} ({:?})\n{}{}---",
            args.join(" "),
            dir.display(),
            first.status,
            String::from_utf8_lossy(&first.stdout),
            String::from_utf8_lossy(&first.stderr),
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        );
    }
    first
}

fn check(name: &str, fixture: &str, args: &[&str], exit: i32) {
    let out = gx_in(&root().join("tests/fixtures").join(fixture), args, None);
    let stdout = String::from_utf8(out.stdout).expect("utf-8 output");
    let golden = root().join("tests/golden").join(format!("{name}.out"));
    if std::env::var("GX_BLESS").as_deref() == Ok("1") {
        std::fs::write(&golden, &stdout).expect("write golden file");
    } else {
        let want = std::fs::read_to_string(&golden)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", golden.display()));
        assert!(
            stdout == want,
            "output of `gx {}` differs from {}\n--- expected\n{want}--- got\n{stdout}---",
            args.join(" "),
            golden.display()
        );
    }
    assert_eq!(
        out.status.code(),
        Some(exit),
        "exit code of `gx {}`; stderr: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
}

macro_rules! golden {
    ($name:ident, $fixture:literal, $exit:literal, [$($arg:literal),* $(,)?]) => {
        #[test]
        fn $name() {
            check(stringify!($name), $fixture, &[$($arg),*], $exit);
        }
    };
}

// Commands whose output the spec pins without giving an example
// (spec 0001, "Code organisation and tests", item 4). Generated from the build.
golden!(
    outline_lib_reader,
    "mini",
    0,
    ["outline", "src/lib.rs", "src/reader.rs"]
);
golden!(matches_mode, "mini", 0, ["matches", "Mode"]);
golden!(search_scan, "mini", 0, ["search", "scan_"]);
golden!(search_reader_all, "mini", 0, ["search", "Reader", "--all"]);
golden!(
    search_reader_no_tests,
    "mini",
    0,
    ["search", "Reader", "--no-tests"]
);
golden!(show_v0_symbol, "mini", 0, ["show", "src/reader.rs", "map"]);
golden!(show_v0_range, "mini", 0, ["show", "src/reader.rs", "6-9"]);

// Spec 0001, section F: scope on every header.
golden!(spec_f_search_nothing, "mini", 0, ["search", "nothing_here"]);
golden!(spec_f_impls_source, "mini", 0, ["impls", "Source"]);

// Spec 0001, section G: test files declared elsewhere.
golden!(
    spec_g_search_sample_helpers,
    "mini",
    0,
    ["search", "sample", "src/helpers.rs"]
);

// Spec 0001, section H: line anchors.
golden!(spec_h_search_pub_fn, "mini", 0, ["search", "^pub fn"]);

// Spec 0001, section B: def.
golden!(
    spec_b_def,
    "mini",
    0,
    [
        "def",
        "Reader::map",
        "open",
        "Mode",
        "Disk",
        "sample",
        "nope"
    ]
);

// Spec 0001, section C: show by symbol and by range.
golden!(
    spec_c_show_mixed,
    "mini",
    0,
    ["show", "Reader::map", "src/lib.rs:46-48", "nope"]
);
golden!(spec_c_show_open, "mini", 0, ["show", "open"]);

// Spec 0001, section C: more than 3 matches give a candidate list; a match
// inside another match of the same query is dropped. Fixture written for
// these tests (tests/fixtures/many).
golden!(show_candidates, "many", 0, ["show", "go"]);
golden!(show_inner_dropped, "many", 0, ["show", "outer", "go::go"]);
golden!(def_many, "many", 0, ["def", "go", "outer"]);
golden!(show_bare_range_needs_one_file, "mini", 2, ["show", "6-9"]);

// Spec 0001, section D: search --why.
golden!(
    spec_d_why_reader_map,
    "mini",
    0,
    ["search", "Reader::map", "--why"]
);
golden!(
    spec_d_why_scan_calls,
    "mini",
    0,
    ["search", "scan_", "-k", "call", "--why"]
);
golden!(
    spec_d_why_break,
    "mini",
    0,
    ["search", "-w", "break", "--why"]
);
golden!(
    spec_d_why_tail_zero,
    "mini",
    0,
    ["search", "^        0$", "--why"]
);

// Spec 0001, section E: batching with `+`.
//
// Since spec 0003, section C, the segment `bogus` runs as `show bogus`
// and the command exits 0 (research lead's ruling on spec 0003).
#[test]
fn spec_e_batch() {
    check(
        "spec_e_batch",
        "mini",
        &[
            "def",
            "Reader::map",
            "+",
            "show",
            "src/lib.rs:46-48",
            "+",
            "bogus",
            "+",
            "search",
            "-w",
            "break",
            "--why",
        ],
        0,
    );
}
golden!(
    batch_all_ok,
    "mini",
    0,
    ["def", "Mode", "+", "impls", "Source"]
);

// Spec 0001, section I: help.
golden!(help, "mini", 0, ["help"]);

// The limit, 1600 bytes in spec 0001, 2200 bytes in spec 0004, section L,
// and 2300 bytes in spec 0005, section F, is 2500 bytes since spec 0006,
// section I.
#[test]
fn help_is_under_2500_bytes() {
    let out = gx_in(&root(), &["help"], None);
    assert!(
        out.stdout.len() < 2500,
        "help is {} bytes",
        out.stdout.len()
    );
}

// Spec 0002: every example is a golden test on the `flow` fixture, and its
// golden file equals the text of the spec.

// Section A: a small result set is printed in full.
golden!(spec2_a_search_w_load, "flow", 0, ["search", "-w", "load"]);
golden!(
    spec2_a_search_w_load_brief,
    "flow",
    0,
    ["search", "-w", "load", "--brief"]
);
golden!(spec2_a_search_store, "flow", 0, ["search", "store"]);

// Section B: matched and similar identifiers.
golden!(spec2_b_search_load, "flow", 0, ["search", "load"]);

// Section C: calls inside macro arguments.
golden!(spec2_c_search_w_tick, "flow", 0, ["search", "-w", "tick"]);

// Section D: callers.
golden!(spec2_d_callers_load, "flow", 0, ["callers", "load"]);
golden!(
    spec2_d_callers_load_depth3,
    "flow",
    0,
    ["callers", "load", "--depth", "3"]
);
golden!(
    spec2_d_callers_load_budget,
    "flow",
    0,
    ["callers", "load", "--budget", "540"]
);
golden!(spec2_d_callers_log, "flow", 0, ["callers", "log"]);
golden!(spec2_d_callers_open, "flow", 0, ["callers", "open"]);
golden!(
    spec2_d_callers_open_no_tests,
    "flow",
    0,
    ["callers", "open", "--no-tests"]
);
golden!(spec2_d_callers_parse, "flow", 0, ["callers", "parse"]);
golden!(
    spec2_d_callers_owner,
    "flow",
    0,
    ["callers", "Store::load_all"]
);
golden!(spec2_d_callers_nothing, "flow", 0, ["callers", "nothing"]);
golden!(spec2_d_callers_collect, "flow", 0, ["callers", "collect"]);

// Section E: show with a whole file, and with a missing file.
golden!(
    spec2_e_show_file_outline,
    "flow",
    0,
    ["show", "src/store.rs", "--budget", "400"]
);
golden!(
    spec2_e_show_missing_range,
    "flow",
    0,
    ["show", "src/nope.rs:1-3"]
);
golden!(
    spec2_e_show_missing_file,
    "flow",
    0,
    ["show", "src/nope.rs"]
);

// Section F: matches and `Self::`.
golden!(spec2_f_matches_state, "flow", 0, ["matches", "State"]);

// Section G: help.
golden!(spec2_g_help, "flow", 0, ["help"]);

fn run_flow(args: &[&str]) -> (Vec<u8>, Option<i32>, String) {
    let out = gx_in(&root().join("tests/fixtures/flow"), args, None);
    (
        out.stdout,
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// Section E: a whole file prints exactly what its full line range prints.
#[test]
fn spec2_e_show_whole_file() {
    let (whole, code, _) = run_flow(&["show", "src/store.rs"]);
    let (range, _, _) = run_flow(&["show", "src/store.rs:1-45"]);
    assert_eq!(code, Some(0));
    assert!(whole.starts_with("── src/store.rs:1-45  lines 1-45\n".as_bytes()));
    assert_eq!(
        String::from_utf8(whole).unwrap(),
        String::from_utf8(range).unwrap()
    );
}

// A directory without any target is still a usage error.
#[test]
fn spec2_e_show_directory_is_an_error() {
    let (_, code, _) = run_flow(&["show", "src"]);
    assert_eq!(code, Some(2));
}

// Section D: a depth outside 1-4 is an error.
#[test]
fn spec2_d_callers_depth_5() {
    let (stdout, code, stderr) = run_flow(&["callers", "load", "--depth", "5"]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    assert_eq!(stderr, "gx: --depth must be between 1 and 4\n");
}

// Section D: callers in a `+` batch.
#[test]
fn spec2_d_callers_in_batch() {
    let (stdout, code, _) = run_flow(&["callers", "log", "+", "callers", "open"]);
    let (log, _, _) = run_flow(&["callers", "log"]);
    let (open, _, _) = run_flow(&["callers", "open"]);
    assert_eq!(code, Some(0));
    let want = format!(
        "=== callers log\n{}=== callers open\n{}",
        String::from_utf8(log).unwrap(),
        String::from_utf8(open).unwrap()
    );
    assert_eq!(String::from_utf8(stdout).unwrap(), want);
}

// Acceptance test: a `-k` filter on a small result lists only the kept kind
// and its `cond` and `guard` rows.
#[test]
fn spec2_a_small_result_with_kind_filter() {
    let (stdout, code, _) = run_flow(&["search", "load", "-k", "call"]);
    assert_eq!(code, Some(0));
    let text = String::from_utf8(stdout).unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| l.starts_with("    ")) {
        let tag = line[11..].split_whitespace().next().unwrap();
        assert!(
            matches!(tag, "call" | "cond" | "guard"),
            "unexpected row: {line}"
        );
        rows += 1;
    }
    assert!(rows > 0);
    assert!(text.contains("       29  guard   if state.is_busy() {  (returns)\n"));
}

/// SHA-256 (FIPS 180-4) of `data`, as lowercase hex. Written here so that
/// the fixture check needs no dependency.
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for t in 0..16 {
            w[t] = u32::from_be_bytes([
                block[4 * t],
                block[4 * t + 1],
                block[4 * t + 2],
                block[4 * t + 3],
            ]);
        }
        for t in 16..64 {
            let s0 = w[t - 15].rotate_right(7) ^ w[t - 15].rotate_right(18) ^ (w[t - 15] >> 3);
            let s1 = w[t - 2].rotate_right(17) ^ w[t - 2].rotate_right(19) ^ (w[t - 2] >> 10);
            w[t] = w[t - 16]
                .wrapping_add(s0)
                .wrapping_add(w[t - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for t in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[t])
                .wrapping_add(w[t]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[test]
fn sha256_known_value() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

// The fixture files have the SHA-256 values given in spec 0002.
#[test]
fn spec2_fixture_files() {
    for (file, want) in [
        (
            "Cargo.toml",
            "92d699f63b162e16a7f8d00526b49ff76e78389bc61e3b75bf861e24576bd25e",
        ),
        (
            "src/lib.rs",
            "fa25664b915bdc70dae009ee6dcb666975a56fed50f2c3f4dc95e8b9da710b5c",
        ),
        (
            "src/store.rs",
            "fdfcf14178e0ba020d35b6abe20e921afd8ee4cd46512a5496cd2e90fbc155be",
        ),
    ] {
        let bytes =
            std::fs::read(root().join("tests/fixtures/flow").join(file)).expect("read fixture");
        assert_eq!(sha256_hex(&bytes), want, "SHA-256 of fixture {file}");
    }
}

// Spec 0003: every example is a golden test on the `flow` fixture, and its
// golden file equals the text of the spec.

// Section A: the rows of `show`.
golden!(
    spec3_a_show_range,
    "flow",
    0,
    ["show", "src/store.rs:36-43"]
);
golden!(
    spec3_a_show_empty_line,
    "flow",
    0,
    ["show", "src/store.rs:3-5"]
);
golden!(spec3_a_show_symbol, "flow", 0, ["show", "load_all"]);

// Section A: an empty line prints its number alone, with no trailing space.
#[test]
fn spec3_a_empty_line_has_no_trailing_space() {
    let (stdout, code, _) = run_flow(&["show", "src/store.rs"]);
    assert_eq!(code, Some(0));
    let text = String::from_utf8(stdout).unwrap();
    assert!(text.contains("\n4\n5 pub trait Backend {\n"));
    assert!(!text.lines().any(|l| l.ends_with(' ')));
}

// Section C: a `+` segment without a command.
golden!(
    spec3_c_batch_no_command,
    "flow",
    0,
    ["show", "src/store.rs:36-37", "+", "src/lib.rs:7-10"]
);

// Section C: options are not carried over, only the command word.
#[test]
fn spec3_c_options_not_carried_over() {
    let (stdout, code, _) = run_flow(&["show", "load_all", "--budget", "60", "+", "load"]);
    let (first, _, _) = run_flow(&["show", "load_all", "--budget", "60"]);
    let (second, _, _) = run_flow(&["show", "load"]);
    assert_eq!(code, Some(0));
    let want = format!(
        "=== show load_all --budget 60\n{}=== show load\n{}",
        String::from_utf8(first).unwrap(),
        String::from_utf8(second).unwrap()
    );
    assert_eq!(String::from_utf8(stdout).unwrap(), want);
}

// Section C: a segment that names a command keeps it, and the command
// carried over is that of the segment just before.
#[test]
fn spec3_c_command_of_the_segment_before() {
    let (stdout, code, _) = run_flow(&[
        "def",
        "load",
        "+",
        "show",
        "src/lib.rs:7-8",
        "+",
        "src/store.rs:1-1",
    ]);
    assert_eq!(code, Some(0));
    let text = String::from_utf8(stdout).unwrap();
    assert!(text.contains("=== def load\n"));
    assert!(text.contains("=== show src/lib.rs:7-8\n"));
    assert!(text.ends_with(
        "=== show src/store.rs:1-1\n── src/store.rs:1-1  lines 1-1\n1 pub struct Store {\n"
    ));
}

// Acceptance test: a first segment without a command still fails as today,
// unless its first word is a file (since spec 0006, section H, which makes
// `src/store.rs:36-37` alone a `show`; see spec6_h_* below).
#[test]
fn spec3_c_first_segment_needs_a_command() {
    let (stdout, code, stderr) = run_flow(&["load_all"]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    // The help text after the error is that of spec 0006, section I.
    assert!(stderr.starts_with("gx: unknown command: load_all\n\ngx — search and read code"));
    let (stdout, code, _) = run_flow(&["load_all", "+", "show", "src/lib.rs:7-8"]);
    assert_eq!(code, Some(2));
    assert!(
        String::from_utf8(stdout)
            .unwrap()
            .starts_with("=== load_all\ngx: unknown command: load_all\n=== show")
    );
}

// Section D: `callers --no-tests` says what it leaves out at every level.
golden!(
    spec3_d_callers_refresh_no_tests,
    "flow",
    0,
    ["callers", "refresh", "--no-tests"]
);

// Section E: a file next to other targets is shown whole.
#[test]
fn spec3_e_show_file_next_to_range() {
    let (whole, code, _) = run_flow(&["show", "src/store.rs", "src/lib.rs:7-10"]);
    let (range, _, _) = run_flow(&["show", "src/store.rs:1-45", "src/lib.rs:7-10"]);
    assert_eq!(code, Some(0));
    assert!(whole.starts_with("── src/store.rs:1-45  lines 1-45\n".as_bytes()));
    assert_eq!(
        String::from_utf8(whole).unwrap(),
        String::from_utf8(range).unwrap()
    );
}

// Section E: at its place in argument order.
#[test]
fn spec3_e_show_file_in_argument_order() {
    let (whole, code, _) = run_flow(&["show", "src/lib.rs:7-10", "src/store.rs"]);
    let (range, _, _) = run_flow(&["show", "src/lib.rs:7-10", "src/store.rs:1-45"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        String::from_utf8(whole).unwrap(),
        String::from_utf8(range).unwrap()
    );
}

// Section E, unchanged: with a symbol query or a bare range, files keep
// their present role.
#[test]
fn spec3_e_show_files_keep_their_role() {
    let (out, code, _) = run_flow(&["show", "src/store.rs", "36-37", "log"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "── src/store.rs:36-37  lines 36-37\n\
         36 pub fn load(store: &mut Store, key: &str) -> usize {\n\
         37     if key.is_empty() {\n\
         ── src/store.rs:45-45  fn log\n\
         45 fn log(_msg: &str) {}\n"
    );
    let (a, _, _) = run_flow(&["show", "load_all", "src/store.rs"]);
    let (b, _, _) = run_flow(&["show", "load_all"]);
    assert_eq!(String::from_utf8(a).unwrap(), String::from_utf8(b).unwrap());
}

// Spec 0004: every example is a golden test on the `text` fixture, and its
// golden file equals the text of the spec.

// The fixture files have the SHA-256 values given in spec 0004.
#[test]
fn spec4_fixture_files() {
    for (file, want) in [
        (
            "app.ts",
            "bf50bee46b6f051e39781b9a05ad92da7a046f347a1c5f923f070c54df8b5fd0",
        ),
        (
            "conf/settings.json",
            "24e4b733d802292c553d4c077106b08a94325d23744fa915c301e6a3d34c251a",
        ),
        (
            "notes.md",
            "e959f5c5d071e9fcc7882500421b174d1ceb0c1755cd2574768a5b3411c3c5f8",
        ),
    ] {
        let bytes =
            std::fs::read(root().join("tests/fixtures/text").join(file)).expect("read fixture");
        assert_eq!(sha256_hex(&bytes), want, "SHA-256 of fixture {file}");
    }
}

/// Writes `input` to the standard input of a child. A child that exits
/// before reading its input closes the pipe: that is not a test failure,
/// and only that error is tolerated.
fn write_stdin(w: &mut impl std::io::Write, input: &str) {
    if let Err(e) = w.write_all(input.as_bytes()) {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "write stdin: {e}");
    }
}

/// Runs gx in the `text` fixture, with `stdin` as standard input if given:
/// (standard output, exit code, standard error).
fn run_text(args: &[&str], stdin: Option<&str>) -> (String, Option<i32>, String) {
    let out = gx_in(&root().join("tests/fixtures/text"), args, stdin);
    (
        String::from_utf8(out.stdout).expect("utf-8 output"),
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn golden_text(name: &str) -> String {
    let p = root().join("tests/golden").join(format!("{name}.out"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()))
}

// Section A: an unknown option is an error.
#[test]
fn spec4_a_unknown_option() {
    let (stdout, code, stderr) = run_text(&["search", "getUser", "--frobnicate"], None);
    assert_eq!(code, Some(2));
    assert_eq!(stdout, "");
    assert_eq!(
        stderr,
        "gx: unknown option --frobnicate for search (see gx help)\n"
    );
}

// Section A: an option that needs a value and has none.
#[test]
fn spec4_a_option_needs_a_value() {
    let (stdout, code, stderr) = run_text(&["search", "getUser", "-A"], None);
    assert_eq!(code, Some(2));
    assert_eq!(stdout, "");
    assert_eq!(stderr, "gx: option -A needs a value\n");
    let (_, code, stderr) = run_text(&["files", "--include"], None);
    assert_eq!(code, Some(2));
    assert_eq!(stderr, "gx: option --include needs a value\n");
}

// Section A: options are those of the command.
#[test]
fn spec4_a_options_of_the_command() {
    let (stdout, code, stderr) = run_text(&["files", "-n"], None);
    assert_eq!(code, Some(2));
    assert_eq!(stdout, "");
    assert_eq!(stderr, "gx: unknown option -n for files (see gx help)\n");
    let (_, code, stderr) = run_text(&["callers", "getUser", "-i"], None);
    assert_eq!(code, Some(2));
    assert_eq!(stderr, "gx: unknown option -i for callers (see gx help)\n");
}

// Section A: an unknown option inside a `+` batch.
#[test]
fn spec4_a_unknown_option_in_batch() {
    let (stdout, code, _) = run_text(
        &[
            "files", "+", "search", "token", "-o", "+", "outline", "app.ts",
        ],
        None,
    );
    assert_eq!(code, Some(2));
    let (files, _, _) = run_text(&["files"], None);
    let (outline, _, _) = run_text(&["outline", "app.ts"], None);
    assert_eq!(
        stdout,
        format!(
            "=== files\n{files}=== search token -o\n\
             gx: unknown option -o for search (see gx help)\n\
             === outline app.ts\n{outline}"
        )
    );
}

// Section A: `--` ends the options.
#[test]
fn spec4_a_double_dash() {
    let (stdout, code, stderr) = run_text(&["search", "--", "-x", "-"], Some("a -x\nb\n"));
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        stdout,
        "/-x/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 1 files\n\
         (stdin)\n  (top level)\n        1  text    a -x\n"
    );
    let (_, code, stderr) = run_text(&["search", "-x", "-"], Some("a -x\n"));
    assert_eq!(code, Some(2));
    assert_eq!(stderr, "gx: unknown option -x for search (see gx help)\n");
}

// Section B: what an agent types out of habit.
golden!(spec4_b_search_rn, "text", 0, ["search", "-rn", "getUser"]);

#[test]
fn spec4_b_same_as_without_options() {
    let (a, _, _) = run_text(&["search", "-rn", "getUser"], None);
    let (b, _, _) = run_text(&["search", "getUser"], None);
    assert_eq!(a, b);
    for noop in ["-n", "-r", "-R", "-E", "-H"] {
        let (c, code, _) = run_text(&["search", noop, "getUser"], None);
        assert_eq!(code, Some(0));
        assert_eq!(c, b, "{noop}");
    }
}

// Section B: a group of short options.
#[test]
fn spec4_b_short_group() {
    let (a, code, _) = run_text(&["search", "-rniE", "getuser"], None);
    let (b, _, _) = run_text(&["search", "-i", "getuser"], None);
    assert_eq!(code, Some(0));
    assert_eq!(a, b);
    assert!(a.starts_with("/getuser/ — 5 lines in 3 files"));
}

// Section B: `-A2`, `-A 2`, `-rnA2`, and long options with `=`.
#[test]
fn spec4_b_values() {
    let input = "x\na\nb\nc\nd\n";
    let (a, code, _) = run_text(&["search", "a", "-A2", "-"], Some(input));
    let (b, _, _) = run_text(&["search", "a", "-A", "2", "-"], Some(input));
    let (c, _, _) = run_text(&["search", "-rnA2", "a", "-"], Some(input));
    let (d, _, _) = run_text(
        &["search", "a", "--budget=6000", "-A", "2", "-"],
        Some(input),
    );
    assert_eq!(code, Some(0));
    assert_eq!(
        a,
        "/a/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 1 files\n\
         (stdin)\n  (top level)\n\
         \x20       2  text    a\n\
         \x20       3  ctx     b\n\
         \x20       4  ctx     c\n"
    );
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_eq!(a, d);
    let (e, _, _) = run_text(&["search", "getUser", "--include=*.ts"], None);
    let (f, _, _) = run_text(&["search", "getUser", "--include", "*.ts"], None);
    assert_eq!(e, f);
    assert!(e.contains("searched 1 files"));
}

// Section C: `--include` with a path glob, and `--exclude`.
#[test]
fn spec4_c_include_exclude() {
    let (out, code, _) = run_text(&["files", "--include", "conf/*.json"], None);
    assert_eq!(code, Some(0));
    assert_eq!(out, "1 file, 4 lines\n      4  conf/settings.json\n");
    // A glob with `/` is matched against the path, not the name.
    let (out, _, _) = run_text(&["files", "--include", "*/settings.json"], None);
    assert_eq!(out, "1 file, 4 lines\n      4  conf/settings.json\n");
    let (out, _, _) = run_text(&["files", "--include", "conf/*.ts"], None);
    assert_eq!(out, "0 files, 0 lines\n");
    let (out, _, _) = run_text(&["files", "--exclude", "*.md", "--exclude", "*.ts"], None);
    assert_eq!(out, "1 file, 4 lines\n      4  conf/settings.json\n");
    let (out, _, _) = run_text(
        &[
            "files",
            "--include",
            "*.md",
            "--include",
            "*.ts",
            "--exclude",
            "app.*",
        ],
        None,
    );
    assert_eq!(out, "1 file, 6 lines\n      6  notes.md\n");
    let (out, _, _) = run_text(
        &["search", "token", "--include", "conf/*.json", "--plain"],
        None,
    );
    assert_eq!(out, "conf/settings.json:2:  \"token\": \"abc\",\n");
    let (out, _, _) = run_text(&["search", "getUser", "--exclude", "*.md"], None);
    assert!(out.starts_with(
        "/getUser/ — 3 lines in 2 files [def 2, text 1] (in test/example code: 0) · searched 2 files\n"
    ));
}

// Section C: the filters apply to the commands that walk the tree.
#[test]
fn spec4_c_filters_on_rust_commands() {
    let (out, code, _) = run_flow(&["def", "load", "--exclude", "store.rs"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "def load — 0 definitions · searched 1 Rust files\n"
    );
    let (out, _, _) = run_flow(&["callers", "load", "--include", "src/lib.rs"]);
    assert!(
        String::from_utf8(out)
            .unwrap()
            .contains("· searched 1 Rust files\n")
    );
}

// Section D: context.
golden!(
    spec4_d_search_context,
    "text",
    0,
    ["search", "getUser", "-C", "1", "--include", "*.ts"]
);

// Section D: `-B` at the first line of a file.
#[test]
fn spec4_d_before_first_line() {
    let (out, code, _) = run_text(&["search", "x", "-B", "3", "-"], Some("x\ny\n"));
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "/x/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 1 files\n\
         (stdin)\n  (top level)\n        1  text    x\n"
    );
}

// Section D: overlapping contexts are printed once, and a hit keeps its
// own tag.
#[test]
fn spec4_d_overlapping_context() {
    let (out, code, _) = run_text(&["search", "a", "-C", "2", "-"], Some("a\nb\na\nc\nd\ne\n"));
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "/a/ — 2 lines in 1 files [text 2] (in test/example code: 0) · searched 1 files\n\
         (stdin)\n  (top level)\n\
         \x20       1  text    a\n\
         \x20       2  ctx     b\n\
         \x20       3  text    a\n\
         \x20       4  ctx     c\n\
         \x20       5  ctx     d\n"
    );
}

// Section D: context does not change the header counts.
#[test]
fn spec4_d_header_counts_hits() {
    let (a, _, _) = run_text(&["search", "getUser", "-C", "3"], None);
    let (b, _, _) = run_text(&["search", "getUser"], None);
    assert_eq!(a.lines().next(), b.lines().next());
}

// Section E: `--not` and `-v`.
golden!(
    spec4_e_search_not,
    "text",
    0,
    ["search", "getUser", "--not", "Legacy"]
);
golden!(
    spec4_e_search_invert,
    "text",
    0,
    ["search", "-v", "get|token|^$", "notes.md"]
);

// Section E: `--not` given twice.
#[test]
fn spec4_e_not_twice() {
    let (out, code, _) = run_text(
        &["search", "getUser", "--not", "Legacy", "--not", "render"],
        None,
    );
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "/getUser/ — 2 lines in 2 files [def 1, text 1] (in test/example code: 0) · searched 3 files · 3 lines dropped by --not\n\
         similar identifiers not matched: getUserLegacy 2\n\
         app.ts\n  class UserService > method getUser  [2-4]\n        2  def     getUser(id: number) {\n\
         conf/settings.json\n  (top level)\n        3  text    \"getUser\": true\n"
    );
}

// Section F: only the files.
golden!(
    spec4_f_search_files_only,
    "text",
    0,
    ["search", "getUser", "-l"]
);

#[test]
fn spec4_f_c_is_l() {
    let (a, code, _) = run_text(&["search", "getUser", "-c"], None);
    assert_eq!(code, Some(0));
    assert_eq!(a, golden_text("spec4_f_search_files_only"));
}

#[test]
fn spec4_f_budget() {
    let (out, code, _) = run_text(&["search", "getUser", "-l", "--budget", "180"], None);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "/getUser/ — 5 lines in 3 files [def 2, text 3] (in test/example code: 0) · searched 3 files\n\
         matched identifiers: getUser 3 · getUserLegacy 2\n\
         app.ts  (2)\n\
         budget reached, 2 files not shown\n"
    );
}

// Section G: standard input.
#[test]
fn spec4_g_stdin() {
    let (out, code, stderr) = run_text(&["search", "a", "-"], Some("a\nbb\na\n"));
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(out, golden_text("spec4_g_stdin"));
}

#[test]
fn spec4_g_stdin_with_a_path() {
    let (out, code, stderr) = run_text(&["search", "a", "-", "notes.md"], Some("a\n"));
    assert_eq!(code, Some(2));
    assert_eq!(out, "");
    assert_eq!(stderr, "gx: - cannot be combined with other paths\n");
}

// Section H: `--plain`.
golden!(
    spec4_h_search_plain,
    "text",
    0,
    ["search", "token", "--plain"]
);

// Section H: `--plain -C 1` and its `--` separators.
#[test]
fn spec4_h_plain_context() {
    let input = "a\nx\nx\nx\na\nx\na\n";
    let (out, code, _) = run_text(&["search", "a", "--plain", "-C", "1", "-"], Some(input));
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "(stdin):1:a\n(stdin)-2-x\n--\n(stdin)-4-x\n(stdin):5:a\n(stdin)-6-x\n(stdin):7:a\n"
    );
    let (out, _, _) = run_text(&["search", "token", "--plain", "-C", "1"], None);
    assert_eq!(
        out,
        "conf/settings.json-1-{\nconf/settings.json:2:  \"token\": \"abc\",\n\
         conf/settings.json-3-  \"getUser\": true\n--\n\
         notes.md-5-\nnotes.md:6:The token is read from settings.json.\n"
    );
    // Without context, no separator.
    let (out, _, _) = run_text(&["search", "a", "--plain", "-"], Some(input));
    assert_eq!(out, "(stdin):1:a\n(stdin):5:a\n(stdin):7:a\n");
}

// Section H: `--plain --budget`.
#[test]
fn spec4_h_plain_budget() {
    let (out, code, stderr) = run_text(&["search", "token", "--plain", "--budget", "50"], None);
    assert_eq!(code, Some(0));
    assert_eq!(out, "conf/settings.json:2:  \"token\": \"abc\",\n");
    assert_eq!(stderr, "gx: budget reached, 1 lines not shown\n");
}

// Section H: `--plain` with `-v`, and the options it cannot be combined with.
#[test]
fn spec4_h_plain_options() {
    let (out, _, _) = run_text(
        &["search", "-v", "get|token|^$", "notes.md", "--plain"],
        None,
    );
    assert_eq!(out, "notes.md:1:# Notes\n");
    for opt in ["-k", "--all", "--why", "--brief", "-l"] {
        let mut args = vec!["search", "token", "--plain", opt];
        if opt == "-k" {
            args.push("text");
        }
        let (out, code, stderr) = run_text(&args, None);
        assert_eq!(code, Some(2), "{opt}");
        assert_eq!(out, "");
        assert_eq!(
            stderr,
            format!("gx: --plain cannot be combined with {opt}\n")
        );
    }
}

// Section I: long lines.
#[test]
fn spec4_i_long_line() {
    let long = format!("{}{}\n", "a".repeat(10), "b".repeat(290));
    let (out, code, _) = run_text(&["search", "a", "-"], Some(&long));
    assert_eq!(code, Some(0));
    let row = out.lines().last().unwrap();
    assert_eq!(
        row,
        format!(
            "        1  text    {}{} …(+60 chars)",
            "a".repeat(10),
            "b".repeat(230)
        )
    );
    let (out, _, _) = run_text(&["search", "a", "--width", "0", "-"], Some(&long));
    assert_eq!(
        out.lines().last().unwrap(),
        format!("        1  text    {}", long.trim_end())
    );
    let (out, _, _) = run_text(&["search", "a", "--width", "5", "-"], Some(&long));
    assert_eq!(
        out.lines().last().unwrap(),
        "        1  text    aaaaa …(+295 chars)"
    );
    // `--plain` has no width limit.
    let (out, _, _) = run_text(&["search", "a", "--plain", "-"], Some(&long));
    assert_eq!(out, format!("(stdin):1:{long}"));
}

// Section J: `gx files`.
golden!(spec4_j_files, "text", 0, ["files"]);
golden!(
    spec4_j_files_include,
    "text",
    0,
    ["files", "--include", "*.ts"]
);

#[test]
fn spec4_j_files_budget() {
    let (out, code, _) = run_text(&["files", "--budget", "40"], None);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "3 files, 17 lines\n      7  app.ts\nbudget reached, 2 files not shown: \
         narrow with a path or --include, or raise --budget\n"
    );
}

// Section K: the outline of a file that is not Rust.
golden!(spec4_k_outline_ts, "text", 0, ["outline", "app.ts"]);

// Section K: a closed pipe stops gx quietly.
#[test]
fn spec4_k_broken_pipe() {
    for t in THREADS {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_gx"));
        cmd.args(["search", "getUser"])
            .current_dir(root().join("tests/fixtures/text"))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        match t {
            Some(t) => cmd.env("GX_THREADS", t),
            None => cmd.env_remove("GX_THREADS"),
        };
        let mut child = cmd.spawn().expect("run gx");
        drop(child.stdout.take());
        let out = child.wait_with_output().expect("wait for gx");
        assert_eq!(out.status.code(), Some(0), "GX_THREADS={t:?}");
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "GX_THREADS={t:?}");
    }
}

// Acceptance test: `gx search getUser | head -1`.
#[test]
fn spec4_k_head_one() {
    for t in THREADS {
        let mut cmd = Command::new("sh");
        cmd.arg("-c")
            .arg(format!(
                "'{}' search getUser | head -1",
                env!("CARGO_BIN_EXE_gx")
            ))
            .current_dir(root().join("tests/fixtures/text"));
        match t {
            Some(t) => cmd.env("GX_THREADS", t),
            None => cmd.env_remove("GX_THREADS"),
        };
        let out = cmd.output().expect("run sh");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "/getUser/ — 5 lines in 3 files [def 2, text 3] (in test/example code: 0) · searched 3 files\n",
            "GX_THREADS={t:?}"
        );
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "GX_THREADS={t:?}");
    }
}

// Section K: finding nothing is not an error.
#[test]
fn spec4_k_nothing_found_exits_0() {
    let (out, code, _) = run_text(&["search", "nothing_here"], None);
    assert_eq!(code, Some(0));
    assert!(out.starts_with("/nothing_here/ — 0 lines in 0 files"));
}

// Section L: help.
golden!(spec4_l_help, "text", 0, ["help"]);

// Acceptance test: none of these options is silently misread.
#[test]
fn spec4_options_are_not_misread() {
    for opt in [
        &["-v"][..],
        &["-c"],
        &["-l"],
        &["-o"],
        &["-A", "2"],
        &["-C", "1"],
        &["--include=*.ts"],
    ] {
        let mut args = vec!["search", "get"];
        args.extend_from_slice(opt);
        let (out, code, stderr) = run_text(&args, None);
        assert!(!out.contains("0 lines in 0 files"), "{opt:?}: {out}");
        match code {
            Some(0) => assert!(!out.is_empty(), "{opt:?}"),
            Some(2) => assert_eq!(
                stderr,
                format!("gx: unknown option {} for search (see gx help)\n", opt[0])
            ),
            c => panic!("{opt:?}: exit {c:?}"),
        }
    }
}

// Spec 0005: every example is a golden test on the `reading` fixture, and
// its golden file equals the text of the spec.

// The fixture files have the SHA-256 values given in spec 0005.
#[test]
fn spec5_fixture_files() {
    for (file, want) in [
        (
            "log.txt",
            "d13b762b0a913052a99594d7c82ae370f1596b70ec2d7dd95d6f477f492ece29",
        ),
        (
            "shapes.rs",
            "700d32fa6e8dd3a7cbdd5fb2bbe433bf21dab7aae4d1b2177626a0fa43eaa240",
        ),
        (
            "old/notes.txt",
            "3eeb0cea8bf176427633a47a62ee8c813844d574d48554a0d715e12dcbbaeda6",
        ),
    ] {
        let bytes =
            std::fs::read(root().join("tests/fixtures/reading").join(file)).expect("read fixture");
        assert_eq!(sha256_hex(&bytes), want, "SHA-256 of fixture {file}");
    }
}

/// Runs gx in the `reading` fixture, with `stdin` as standard input if
/// given: (standard output, exit code, standard error).
fn run_reading(args: &[&str], stdin: Option<&str>) -> (String, Option<i32>, String) {
    run_in("reading", args, stdin)
}

/// Runs gx in `dir`, a directory under `tests/fixtures`, or an absolute
/// directory.
fn run_in(dir: &str, args: &[&str], stdin: Option<&str>) -> (String, Option<i32>, String) {
    let out = gx_in(&root().join("tests/fixtures").join(dir), args, stdin);
    (
        String::from_utf8(out.stdout).expect("utf-8 output"),
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const BASIC_NOTE: &str =
    "read as grep's basic syntax (\\| is \"or\"; ( ) { } | + ? are plain characters)";

// Section A: how a pattern is read.
golden!(
    spec5_a_alpha_or_beta,
    "reading",
    0,
    ["search", "alpha\\|beta"]
);
golden!(spec5_a_plain_bar, "reading", 0, ["search", "a\\|b"]);
golden!(spec5_a_open_paren, "reading", 0, ["search", "open("]);
golden!(spec5_a_fixed, "reading", 0, ["search", "open(path)"]);
golden!(spec5_a_brace, "reading", 0, ["search", "^impl Window {"]);
golden!(
    spec5_a_nothing_tried,
    "reading",
    0,
    ["search", "gamma\\|delta"]
);
golden!(spec5_a_invalid_nothing, "reading", 0, ["search", "gamma("]);
golden!(spec5_a_gamma, "reading", 0, ["search", "gamma"]);
golden!(
    spec5_a_two_patterns,
    "reading",
    0,
    ["search", "-e", "open(", "-e", "total"]
);
golden!(
    spec5_a_not,
    "reading",
    0,
    ["search", "open", "--not", "path)"]
);

// Section A: with `--plain`, the note goes to standard error.
#[test]
fn spec5_a_plain() {
    let (out, code, err) = run_reading(&["search", "alpha\\|beta", "--plain"], None);
    assert_eq!(code, Some(0));
    assert_eq!(out, golden_text("spec5_a_plain"));
    assert_eq!(
        err,
        format!("gx: note: nothing matches with \\| as a plain bar; {BASIC_NOTE}\n")
    );
}

// Section A: `-i` and `-w` apply to a pattern read as basic.
#[test]
fn spec5_a_basic_with_i_and_w() {
    let (out, code, _) = run_in(
        "reading",
        &["search", "-i", "ALPHA\\|BETA", "log.txt"],
        None,
    );
    assert_eq!(code, Some(0));
    assert!(out.starts_with(
        "/ALPHA\\|BETA/ — 2 lines in 1 files [text 2] (in test/example code: 0) · searched 1 files\n\
         note: nothing matches with \\| as a plain bar;"
    ));
    assert!(out.ends_with("        5  text    alpha\n        6  text    beta\n"));
    // `-w`: `alph` and `bet` are not whole words, under any reading.
    let (out, _, _) = run_reading(&["search", "-w", "alph\\|bet", "log.txt", "--plain"], None);
    assert_eq!(out, "");
    let (out, _, err) = run_reading(
        &["search", "-w", "alpha\\|beta", "log.txt", "--plain"],
        None,
    );
    assert_eq!(out, "log.txt:5:alpha\nlog.txt:6:beta\n");
    assert!(err.starts_with("gx: note: nothing matches with \\| as a plain bar;"));
    let (out, _, _) = run_reading(
        &["search", "-i", "-w", "OPEN(PATH", "log.txt", "--plain"],
        None,
    );
    assert_eq!(out, "log.txt:1:open(path) failed\n");
}

// Section A: the reading is chosen before `-v`.
#[test]
fn spec5_a_basic_with_v() {
    let (out, code, _) = run_reading(&["search", "-v", "alpha\\|beta", "log.txt"], None);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        format!(
            "/alpha\\|beta/ -v — 6 lines in 1 files [text 6] (in test/example code: 0) · searched 1 files\n\
             note: nothing matches with \\| as a plain bar; {BASIC_NOTE}\n\
             log.txt\n  (top level)\n\
             \x20       1  text    open(path) failed\n\
             \x20       2  text    open path failed\n\
             \x20       3  text    retry {{ count: 3 }}\n\
             \x20       4  text    a|b is a pipe\n\
             \x20       7  text    impl Window {{\n\
             \x20       8  text    total: 3\n"
        )
    );
}

// Section A: `-l` with a note.
#[test]
fn spec5_a_files_only_with_note() {
    let (out, code, _) = run_reading(&["search", "-l", "open("], None);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        format!(
            "/open(/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files\n\
             note: not a valid regular expression; {BASIC_NOTE}\n\
             log.txt  (1)\n"
        )
    );
}

// Section A: a pattern read as fixed, on standard input, read once.
#[test]
fn spec5_a_fixed_on_stdin() {
    let (out, code, _) = run_reading(&["search", "f(x)", "-"], Some("call f(x) now\nf x\n"));
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "/f(x)/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 1 files\n\
         note: nothing matches as a regular expression; read as a fixed string\n\
         (stdin)\n  (top level)\n        1  text    call f(x) now\n"
    );
    let (out, _, err) = run_reading(&["search", "f(x)", "-", "--plain"], Some("call f(x) now\n"));
    assert_eq!(out, "(stdin):1:call f(x) now\n");
    assert_eq!(
        err,
        "gx: note: nothing matches as a regular expression; read as a fixed string\n"
    );
}

// Section A: with `-F`, nothing is tried and no note is printed.
#[test]
fn spec5_a_fixed_option() {
    let (out, code, err) = run_reading(&["search", "-F", "a|b", "--plain"], None);
    assert_eq!(code, Some(0));
    assert_eq!(out, "log.txt:4:a|b is a pipe\n");
    assert_eq!(err, "");
    let (out, _, _) = run_reading(&["search", "-F", "alpha\\|beta"], None);
    assert_eq!(
        out,
        "/alpha\\|beta/ — 0 lines in 0 files [] (in test/example code: 0) · searched 3 files\n"
    );
}

// Acceptance test: no pattern is a usage error, and none ends with
// `bad regex`.
#[test]
fn spec5_a_no_bad_regex() {
    for p in [
        "(",
        ")",
        "[",
        "]",
        "{",
        "}",
        "\\",
        "a\\",
        "(a\\",
        "[abc",
        "*a",
        "++",
        "?",
        "a{2",
        "\\1",
        "(a)\\1",
        "x{99999999}",
        "[[:nope:]]",
        "\\p{Nope}",
        "|",
        "^*",
    ] {
        for extra in [&[][..], &["--plain"], &["-w"], &["-i", "-v"], &["--not", p]] {
            let mut args = vec!["search", p];
            args.extend_from_slice(extra);
            let (out, code, err) = run_reading(&args, None);
            assert_eq!(code, Some(0), "{args:?}: {err}");
            assert!(!out.contains("bad regex"), "{args:?}: {out}");
            assert!(!err.contains("bad regex"), "{args:?}: {err}");
        }
    }
    let (_, code, err) = run_reading(&["search", "-e", "(", "-e", "[", "--plain"], None);
    assert_eq!(code, Some(0), "{err}");
}

// Section B: a path that does not exist.
golden!(
    spec5_b_search_missing,
    "reading",
    0,
    ["search", "alpha", "log.txt", "nosuch"]
);
golden!(
    spec5_b_files_missing,
    "reading",
    0,
    ["files", "log.txt", "nosuch"]
);
golden!(
    spec5_b_impls_missing,
    "reading",
    0,
    ["impls", "Shape", "nosuch", "shapes.rs"]
);
golden!(
    spec5_b_search_all_missing,
    "reading",
    2,
    ["search", "alpha", "nosuch"]
);

// Section B: with `--plain`, the notes go to standard error.
#[test]
fn spec5_b_plain_missing() {
    let (out, code, err) = run_reading(&["search", "alpha", "nosuch", "--plain"], None);
    assert_eq!(code, Some(2));
    assert_eq!(out, "");
    assert_eq!(err, "gx: note: no such file or directory: nosuch\n");
    let (out, code, err) = run_reading(
        &["search", "a\\|b", "nosuch", "log.txt", "none", "--plain"],
        None,
    );
    assert_eq!(code, Some(0));
    assert_eq!(out, "log.txt:4:a|b is a pipe\n");
    assert_eq!(
        err,
        "gx: note: \\| is a plain bar here; \"or\" is written |\n\
         gx: note: no such file or directory: nosuch\n\
         gx: note: no such file or directory: none\n"
    );
}

// Section B: in a batch, a part whose paths are all missing is an error
// for the exit status; its output is printed as usual.
#[test]
fn spec5_b_batch_missing() {
    let (out, code, _) = run_reading(&["files", "nosuch", "+", "search", "total"], None);
    assert_eq!(code, Some(2));
    assert_eq!(
        out,
        "=== files nosuch\n0 files, 0 lines\nnote: no such file or directory: nosuch\n\
         === search total\n\
         /total/ — 1 lines in 1 files [text 1] (in test/example code: 0) · searched 3 files\n\
         log.txt\n  (top level)\n        8  text    total: 3\n"
    );
    let (_, code, _) = run_reading(
        &["files", "nosuch", "log.txt", "+", "search", "total"],
        None,
    );
    assert_eq!(code, Some(0));
}

// Section B: `callers` and `matches`.
#[test]
fn spec5_b_callers_and_matches_missing() {
    let (out, code, _) = run_reading(&["callers", "area", "nosuch", "shapes.rs"], None);
    assert_eq!(code, Some(0));
    assert!(out.starts_with(
        "callers of area — 0 call sites in 0 files (in test/example code: 0) · searched 1 Rust files\n\
         note: no such file or directory: nosuch\n  defined  shapes.rs:2-2"
    ));
    let (out, code, _) = run_reading(&["callers", "area", "nosuch"], None);
    assert_eq!(code, Some(2));
    assert_eq!(
        out,
        "callers of area — 0 call sites in 0 files (in test/example code: 0) · searched 0 Rust files\n\
         note: no such file or directory: nosuch\n\
         \x20 no function named area is defined in the searched files\n"
    );
    let (out, code, _) = run_reading(&["matches", "Shape", "shapes.rs", "nosuch"], None);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "sites that pattern-match on Shape:: — if a variant is added: 0 break, 0 stay silent, 0 to check · searched 1 Rust files\n\
         note: no such file or directory: nosuch\n\
         note: syntactic check; variants brought in by `use Shape::*` are not seen\n"
    );
    let (_, code, _) = run_reading(&["matches", "Shape", "nosuch"], None);
    assert_eq!(code, Some(2));
    let (_, code, _) = run_reading(&["impls", "Shape", "nosuch"], None);
    assert_eq!(code, Some(2));
}

// Section C: a pattern, then `-e`.
golden!(
    spec5_c_pattern_then_e,
    "reading",
    0,
    ["search", "alpha", "-e", "total"]
);

// Section C: an existing path before `-e` stays a path; an argument after
// the first `-e` is a path.
#[test]
fn spec5_c_paths_around_e() {
    let (out, code, _) = run_reading(&["search", "log.txt", "-e", "omega", "--plain"], None);
    assert_eq!(code, Some(0));
    assert_eq!(out, "");
    let (out, code, err) = run_reading(&["search", "-e", "alpha", "beta", "--plain"], None);
    assert_eq!(code, Some(2));
    assert_eq!(out, "");
    assert_eq!(err, "gx: note: no such file or directory: beta\n");
}

// Section D: the word `gx` after `+`.
golden!(
    spec5_d_batch_gx,
    "reading",
    0,
    ["show", "shapes.rs:1-3", "+", "gx", "def", "Square"]
);

// Section E: the last line.
golden!(
    spec5_e_empty_pattern,
    "reading",
    0,
    ["search", "", "log.txt", "--plain"]
);

#[test]
fn spec5_e_last_line() {
    for input in ["x\ny\nz", "x\ny\nz\n"] {
        let (out, code, _) = run_reading(&["search", "-v", "x", "-A", "1", "-"], Some(input));
        assert_eq!(code, Some(0));
        assert_eq!(
            out,
            "/x/ -v — 2 lines in 1 files [text 2] (in test/example code: 0) · searched 1 files\n\
             (stdin)\n  (top level)\n        2  text    y\n        3  text    z\n",
            "{input:?}"
        );
        let (out, _, _) = run_reading(&["search", "z", "-A", "1", "--plain", "-"], Some(input));
        assert_eq!(out, "(stdin):3:z\n", "{input:?}");
        let (out, _, _) = run_reading(
            &["search", "-v", "q", "-A", "1", "--plain", "-"],
            Some(input),
        );
        assert_eq!(out, "(stdin):1:x\n(stdin):2:y\n(stdin):3:z\n", "{input:?}");
        let (out, _, _) = run_reading(&["search", "^$", "--plain", "-"], Some(input));
        assert_eq!(out, "", "{input:?}");
        let (out, _, _) = run_reading(&["search", "", "-l", "-"], Some(input));
        assert!(out.ends_with("(stdin)  (3)\n"), "{input:?}: {out}");
    }
    // An empty input has no line.
    let (out, _, _) = run_reading(&["search", "", "--plain", "-"], Some(""));
    assert_eq!(out, "");
}

// Section E: `-I` does nothing.
#[test]
fn spec5_e_capital_i() {
    let (a, code, _) = run_reading(&["search", "-I", "alpha"], None);
    let (b, _, _) = run_reading(&["search", "alpha"], None);
    assert_eq!(code, Some(0));
    assert_eq!(a, b);
    let (c, _, _) = run_reading(&["search", "-rnI", "alpha"], None);
    assert_eq!(c, b);
}

// Section E: `--exclude-dir`.
golden!(
    spec5_e_files_exclude_dir,
    "reading",
    0,
    ["files", "--exclude-dir", "old"]
);

#[test]
fn spec5_e_exclude_dir_with_a_slash() {
    let want = "2 files, 19 lines\n      8  reading/log.txt\n     11  reading/shapes.rs\n";
    // The glob is matched against the path relative to the working
    // directory, here `tests/fixtures`.
    let (out, code, _) = run_in(
        ".",
        &["files", "reading", "--exclude-dir", "reading/old"],
        None,
    );
    assert_eq!(code, Some(0));
    assert_eq!(out, want);
    let (out, _, _) = run_in(".", &["files", "reading", "--exclude-dir=*/old"], None);
    assert_eq!(out, want);
    // From inside `reading`, the directory's path is `old`.
    let (out, _, _) = run_reading(&["files", "--exclude-dir", "reading/old"], None);
    assert!(out.starts_with("3 files, 20 lines\n"), "{out}");
    let (out, _, _) = run_reading(
        &["search", "omega", "--exclude-dir", "old", "--plain"],
        None,
    );
    assert_eq!(out, "");
    let (out, _, _) = run_reading(&["search", "omega", "--plain"], None);
    assert_eq!(out, "old/notes.txt:1:omega\n");
    let (out, code, _) = run_reading(&["def", "Square", "--exclude-dir", "old"], None);
    assert_eq!(code, Some(0));
    assert!(out.starts_with("def Square — 2 definitions\n"));
}

// Section E: `outline` with a range.
golden!(
    spec5_e_outline_range,
    "reading",
    0,
    ["outline", "shapes.rs:4-8"]
);

#[test]
fn spec5_e_outline_range_not_rust() {
    let (out, code, _) = run_reading(&["outline", "log.txt:2-3"], None);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "log.txt  (8 lines; items that touch lines 2-3)\n\
         \x20 no outline: structure is read from Rust, TypeScript, JavaScript and C# files only\n"
    );
}

// Section F: help.
golden!(spec5_f_help, "reading", 0, ["help"]);

// Spec 0006: every example is a golden test on the `langs` fixture, and its
// golden file equals the text of the spec.

// The fixture files have the SHA-256 values given in spec 0006.
#[test]
fn spec6_fixture_files() {
    for (file, want) in [
        (
            "web/src/util.ts",
            "f4d11b13200c75ac4add327d271e6280653558ac34d8ac4b03f78278f64c378f",
        ),
        (
            "web/src/shapes.ts",
            "c88ecfb0460998087fad634e28982951d51fbab2fbef0514c9022bf328498564",
        ),
        (
            "web/src/report.ts",
            "0b416ac95c7bc0f235048aa3cb690e0a82895732efd117d5df8ce9df08bda3c6",
        ),
        (
            "web/src/report.spec.ts",
            "85c2753f9341e4214748110bf248317f950f2a26a0ee479601ed8a4ab1db0e0a",
        ),
        (
            "web/src/legacy.js",
            "3fab4aa571ad3d35cc137522ccc05d7542cece982bca3622c1ae70cd25aee355",
        ),
        (
            "web/src/Badge.tsx",
            "f4904f7904d5907fd33f1486b54411d63a9f21482de690cb4dd2b9fb69ea3314",
        ),
        (
            "dotnet/Shapes/IShape.cs",
            "3bb0d2e8f204035550c9ce884f88f2e9871943e740fbc3a4fe501b8d819f5c38",
        ),
        (
            "dotnet/Shapes/Circle.cs",
            "6c7f6204498d58c2840d783d6866eac397458b6122ed1bc9ea49505feb967370",
        ),
        (
            "dotnet/Shapes/Report.cs",
            "de90e27054f7374de822e198a30fc935bb104fab95b85a5044ca0c02c0f1760f",
        ),
        (
            "dotnet/Shapes.Tests/ReportTests.cs",
            "3b435300a87b062b0b00c51dcccf56290fc626bbaf0d0357656c7d959ddadb24",
        ),
    ] {
        let bytes =
            std::fs::read(root().join("tests/fixtures/langs").join(file)).expect("read fixture");
        assert_eq!(sha256_hex(&bytes), want, "SHA-256 of fixture {file}");
    }
    // The fixture is these ten files and nothing else.
    let (out, _, _) = run_in("langs", &["files"], None);
    assert!(out.starts_with("10 files, "), "{out}");
}

// Section B: symbols.
golden!(
    spec6_b_outline_shapes,
    "langs",
    0,
    ["outline", "web/src/shapes.ts"]
);
golden!(
    spec6_b_outline_circle_tests,
    "langs",
    0,
    [
        "outline",
        "dotnet/Shapes/Circle.cs",
        "dotnet/Shapes.Tests/ReportTests.cs"
    ]
);
golden!(spec6_b_def_circle, "langs", 0, ["def", "Circle"]);
golden!(
    spec6_b_def_several,
    "langs",
    0,
    [
        "def",
        "makeCircle",
        "print",
        "Report.Total",
        "Diameter",
        "Shape.area"
    ]
);
golden!(spec6_b_show_make_circle, "langs", 0, ["show", "makeCircle"]);

// Section C: tags.
golden!(
    spec6_c_search_total_area,
    "langs",
    0,
    ["search", "totalArea", "web"]
);
golden!(
    spec6_c_search_sealed,
    "langs",
    0,
    ["search", "Sealed", "web"]
);
golden!(
    spec6_c_search_area,
    "langs",
    0,
    ["search", "Area", "dotnet"]
);

// Section D: test code.
golden!(
    spec6_d_search_kind_no_tests,
    "langs",
    0,
    ["search", "Kind", "dotnet", "--no-tests"]
);

// Section E: conditions and guards.
golden!(
    spec6_e_callers_make_circle,
    "langs",
    0,
    ["callers", "makeCircle", "web"]
);
golden!(
    spec6_e_callers_area,
    "langs",
    0,
    ["callers", "Area", "dotnet"]
);

// Section F: impls.
golden!(spec6_f_impls_shape, "langs", 0, ["impls", "Shape", "web"]);
golden!(spec6_f_impls_base, "langs", 0, ["impls", "Base", "web"]);
golden!(
    spec6_f_impls_ishape,
    "langs",
    0,
    ["impls", "IShape", "dotnet"]
);

// Section G: the `text` fixture's TypeScript file.
golden!(spec6_g_outline_app, "text", 0, ["outline", "app.ts"]);
golden!(spec6_g_search_get_user, "text", 0, ["search", "getUser"]);

// Section H: a first word that is a file.
golden!(
    spec6_h_file_first_batch,
    "langs",
    0,
    ["web/src/util.ts:1-3", "+", "def", "log"]
);

// Section I: help.
golden!(spec6_i_help, "langs", 0, ["help"]);

/// Runs gx in the `langs` fixture.
fn run_langs(args: &[&str]) -> (String, Option<i32>, String) {
    run_in("langs", args, None)
}

/// Runs gx in the `langmix` fixture (written for the tests of spec 0006,
/// "Code organisation and tests", item 6).
fn run_mix(args: &[&str]) -> (String, Option<i32>, String) {
    run_in("langmix", args, None)
}

// Item 6: a `.jsx` and a `.mts` file; several variables in one declaration
// keep their own lines; a file with a syntax error keeps the symbols before
// the error; decorators before `export` and on a method begin the symbol.
golden!(
    spec6_x_outline_mix,
    "langmix",
    0,
    [
        "outline",
        "app.jsx",
        "lib.mts",
        "broken.ts",
        "flow.ts",
        "Flow.cs"
    ]
);

#[test]
fn spec6_x_jsx_and_mts() {
    let (out, code, _) = run_mix(&["def", "render", "distance", "app.jsx", "lib.mts"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "def render — 1 definition\n\
         \x20 app.jsx:5-5  function render\n\
         \x20     const render = (items) => items.map((i) => <span>{i}</span>)\n\
         def distance — 1 definition\n\
         \x20 lib.mts:3-5  namespace Geometry > function distance\n\
         \x20     export function distance(a: number, b: number): number\n"
    );
    let (out, _, _) = run_mix(&["search", "render", "app.jsx"]);
    assert!(
        out.contains("  function App  [1-3]\n        2  call    "),
        "{out}"
    );
}

#[test]
fn spec6_x_syntax_error() {
    let (out, code, _) = run_mix(&["outline", "broken.ts"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "broken.ts  (10 lines)\n\
         \x20     1-3     function first\n\
         \x20     5-7     class Second\n\
         \x20     6-6       method run\n"
    );
}

#[test]
fn spec6_x_several_variables() {
    let (out, _, _) = run_mix(&["outline", "lib.mts"]);
    assert!(out.ends_with("      8-8     let counter\n      9-9     let limit\n"));
    let (out, _, _) = run_mix(&["def", "limit", "ORIGIN"]);
    assert_eq!(
        out,
        "def limit — 1 definition\n\
         \x20 lib.mts:9-9  let limit\n\
         \x20     limit = 10\n\
         def ORIGIN — 1 definition\n\
         \x20 lib.mts:2-2  namespace Geometry > const ORIGIN\n\
         \x20     export const ORIGIN = 0\n"
    );
}

#[test]
fn spec6_x_decorators() {
    // The class begins at its decorator, before `export`; the method at its
    // own decorator; the signature starts after the decorators.
    let (out, _, _) = run_mix(&["def", "Engine.start", "flow.ts"]);
    assert_eq!(
        out,
        "def Engine.start — 1 definition\n\
         \x20 flow.ts:9-26  class Engine > method start\n\
         \x20     start(level: number): string\n"
    );
    let (out, _, _) = run_mix(&["search", "Track", "flow.ts"]);
    assert!(
        out.contains("  class Engine  [5-27]\n        5  call    @Track()\n"),
        "{out}"
    );
    assert!(
        out.contains("  class Engine > method start  [9-26]\n        9  call    @Track()\n"),
        "{out}"
    );
}

// Item 6: `else` and `else if` in both languages, a C# switch expression,
// and a `break` inside a `switch` that is not a guard.
golden!(spec6_x_flow_ts, "langmix", 0, ["search", "-w", "ignite"]);
golden!(
    spec6_x_flow_cs,
    "langmix",
    0,
    ["search", "Ignite", "Flow.cs"]
);

#[test]
fn spec6_x_break_in_switch_is_not_a_guard() {
    for (args, line) in [
        (
            ["search", "-w", "ignite"],
            "       24  call    ignite(level);\n",
        ),
        (
            ["search", "Ignite", "Flow.cs"],
            "       48  call    Ignite(level);\n",
        ),
    ] {
        let (out, _, _) = run_mix(&args);
        assert!(out.contains(line), "{out}");
        assert!(!out.contains("switch (level)"), "{out}");
    }
}

// Item 6: `callers` of a constructor, in both languages.
golden!(
    spec6_x_callers_constructor,
    "langmix",
    0,
    ["callers", "Engine"]
);

#[test]
fn spec6_x_callers_constructor_langs() {
    let (out, code, _) = run_langs(&["callers", "Circle", "--depth", "1"]);
    assert_eq!(code, Some(0));
    assert!(out.starts_with(
        "callers of Circle — 2 call sites in 2 files (in test/example code: 0) · searched 10 code files\n\
         \x20 defined  dotnet/Shapes/Circle.cs:15-18  class Circle > constructor\n\
         \x20 defined  web/src/shapes.ts:25-27  class Circle > constructor\n"
    ), "{out}");
    assert!(
        out.contains("       45  call    return new Circle(radius);\n"),
        "{out}"
    );
    assert!(
        out.contains("       21  call    _shapes.Add(new Circle(size));\n"),
        "{out}"
    );
}

// Item 6: a C# attribute that makes a symbol test code.
#[test]
fn spec6_x_csharp_test_attribute() {
    let (out, _, _) = run_mix(&["search", "Ignite", "Flow.cs", "--no-tests"]);
    assert!(out.contains("(in test/example code: 1)"), "{out}");
    assert!(!out.contains("EngineChecks"), "{out}");
    assert!(out.ends_with("not listed: 1 test (--all, -k <kind> or drop --no-tests to list)\n"));
    let (out, _, _) = run_mix(&["def", "Starts"]);
    assert!(
        out.contains("  Flow.cs:54-58  class EngineChecks > method Starts  (test)\n"),
        "{out}"
    );
}

// Item 6: `impls` of a name that is a Rust trait and a TypeScript interface
// in the same directory.
golden!(
    spec6_x_impls_mixed,
    "langmix",
    0,
    ["impls", "Shape", "mixed"]
);

// Item 6: `def Owner.name`, the same as `def Owner::name`.
#[test]
fn spec6_x_owner_dot_name() {
    let (dot, code, _) = run_langs(&["def", "Circle.area", "Report.add"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        dot,
        "def Circle.area — 1 definition\n\
         \x20 web/src/shapes.ts:29-31  class Circle > method area\n\
         \x20     area(): number\n\
         def Report.add — 1 definition\n\
         \x20 web/src/report.ts:7-18  class Report > method add\n\
         \x20     add(kind: Kind, size: number): void\n"
    );
    let (colons, _, _) = run_langs(&["def", "Circle::area", "Report::add"]);
    assert_eq!(
        colons,
        dot.replace("Circle.area", "Circle::area")
            .replace("Report.add", "Report::add")
    );
    let (out, _, _) = run_langs(&["show", "IShape.Describe"]);
    assert!(
        out.starts_with("── dotnet/Shapes/IShape.cs:7-10  interface IShape > method Describe\n")
    );
    let (out, _, _) = run_langs(&["callers", "Report.Total", "--depth", "1"]);
    assert!(
        out.starts_with("callers of Report.Total — 1 call site in 1 file"),
        "{out}"
    );
    assert!(
        out.contains("  defined  dotnet/Shapes/Report.cs:29-38  class Report > method Total\n")
    );
}

// Item 6: the word for the files read.
#[test]
fn spec6_x_word_in_messages() {
    let (out, _, _) = run_mix(&["def", "nope"]);
    assert_eq!(out, "def nope — 0 definitions · searched 7 code files\n");
    let (out, _, _) = run_mix(&["def", "nope", "app.jsx"]);
    assert_eq!(
        out,
        "def nope — 0 definitions · searched 1 JavaScript files\n"
    );
    let (out, _, _) = run_langs(&["show", "nope", "web/src/util.ts"]);
    assert_eq!(
        out,
        "── nope: no such symbol · searched 1 TypeScript files\n"
    );
    let (out, _, _) = run_langs(&["impls", "Nope", "dotnet"]);
    assert_eq!(
        out,
        "0 impls of Nope (0 production, 0 test) · searched 4 C# files\n"
    );
    // No file read: Rust, as today.
    let (out, _, _) = run_text(&["def", "nope", "conf"], None);
    assert_eq!(out, "def nope — 0 definitions · searched 0 Rust files\n");
    // `matches` always says Rust, and reads Rust files only.
    let (out, _, _) = run_mix(&["matches", "Kind"]);
    assert!(out.starts_with(
        "sites that pattern-match on Kind:: — if a variant is added: 0 break, 0 stay silent, 0 to check · searched 1 Rust files\n"
    ), "{out}");
}

// Section H alone: a file, with or without a range, means show.
#[test]
fn spec6_h_file_first_alone() {
    let (out, code, _) = run_langs(&["web/src/util.ts:1-3"]);
    let (want, _, _) = run_langs(&["show", "web/src/util.ts:1-3"]);
    assert_eq!(code, Some(0));
    assert_eq!(out, want);
    let (out, code, _) = run_langs(&["web/src/util.ts"]);
    let (want, _, _) = run_langs(&["show", "web/src/util.ts"]);
    assert_eq!(code, Some(0));
    assert_eq!(out, want);
    // A word that is not a file is still an unknown command.
    let (out, code, err) = run_langs(&["web/src/nope.ts:1-3"]);
    assert_eq!((out.as_str(), code), ("", Some(2)));
    assert!(err.starts_with("gx: unknown command: web/src/nope.ts:1-3\n"));
}

// Section H in a batch: also after a segment of another command.
#[test]
fn spec6_h_file_first_in_batch() {
    let (out, code, _) = run_langs(&[
        "def",
        "log",
        "+",
        "web/src/util.ts:1-3",
        "+",
        "show",
        "web/src/util.ts:5-5",
        "+",
        "web/src/util.ts:6-6",
    ]);
    assert_eq!(code, Some(0));
    assert_eq!(
        out,
        "=== def log\n\
         def log — 1 definition\n\
         \x20 web/src/util.ts:1-3  function log\n\
         \x20     export function log(message: string): void\n\
         === show web/src/util.ts:1-3\n\
         ── web/src/util.ts:1-3  lines 1-3\n\
         1 export function log(message: string): void {\n\
         2   console.log(message);\n\
         3 }\n\
         === show web/src/util.ts:5-5\n\
         ── web/src/util.ts:5-5  lines 5-5\n\
         5 export function Sealed() {\n\
         === show web/src/util.ts:6-6\n\
         ── web/src/util.ts:6-6  lines 6-6\n\
         6   return (target: Function) => {\n"
    );
}

// Section F: `defines` keeps only the subject's names when a subject is
// found, and the heritage is read by its last identifier.
#[test]
fn spec6_f_heritage_last_identifier() {
    let dir = std::env::temp_dir().join(format!("gx-spec6-heritage-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.ts"),
        "namespace ns { export class Base { run(): void {} } }\n\
         class A extends ns.Base { run(): void {} extra(): void {} }\n\
         interface I<T> { go(): void; }\n\
         class B implements ns.I<number> { go(): void {} }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("b.cs"),
        "class C : Lib.Base<int>, global::IThing { void Run() {} }\n\
         record R(int X) : Base(X);\n",
    )
    .unwrap();
    let out = gx_in(&dir, &["impls", "Base"], None);
    let out = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out,
        "class Base  a.ts:1-1\n\
         \x20 required: (none)\n\
         \x20 provided: run\n\
         3 impls of Base (3 production, 0 test) · searched 2 code files\n\
         \x20 a.ts:2-2  class A\n\
         \x20     defines: run\n\
         \x20     inherits default: (none)\n\
         \x20 b.cs:1-1  class C\n\
         \x20     defines: (none)\n\
         \x20     inherits default: run\n\
         \x20 b.cs:2-2  record R\n\
         \x20     defines: (none)\n\
         \x20     inherits default: run\n"
    );
    let out = gx_in(&dir, &["impls", "IThing"], None);
    let out = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        out,
        "1 impls of IThing (1 production, 0 test) · searched 2 code files\n\
         \x20 b.cs:1-1  class C\n\
         \x20     defines: Run\n"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

// After review of spec 0006: the long form of `defines:` names the kind
// of the subject, the first word of its label.
#[test]
fn spec6_f_long_defines_names_the_subject() {
    let dir = std::env::temp_dir().join(format!("gx-spec6-long-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let names: Vec<String> = (1..=13).map(|i| format!("m{i:02}")).collect();
    let sigs: String = names.iter().map(|n| format!("  {n}(): void;\n")).collect();
    let bodies: String = names
        .iter()
        .map(|n| format!("  {n}(): void {{}}\n"))
        .collect();
    std::fs::write(
        dir.join("a.ts"),
        format!("interface Big {{\n{sigs}}}\n\nclass Full implements Big {{\n{bodies}}}\n"),
    )
    .unwrap();
    let out = gx_in(&dir, &["impls", "Big"], None);
    let out = String::from_utf8(out.stdout).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        out,
        format!(
            "interface Big  a.ts:1-15\n\
             \x20 required: {}\n\
             \x20 provided: (none)\n\
             1 impls of Big (1 production, 0 test) · searched 1 TypeScript files\n\
             \x20 a.ts:17-31  class Full\n\
             \x20     defines: 13 methods (all of the interface)\n",
            names.join(", ")
        )
    );
}

// Spec 0007: the same answers, sooner.

/// A tree of many files, so that every thread gets several: Rust, TypeScript
/// and C# files that define, call and implement the same names, a file
/// declared `#[cfg(test)] mod`, a test directory and a file that is not
/// text. Written under the target directory, in `name`.
fn many_files(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::create_dir_all(dir.join("web")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"many\"\n").unwrap();
    let mut lib = String::from("#[cfg(test)]\nmod helpers;\n");
    for i in 0..40 {
        lib.push_str(&format!("mod m{i:02};\n"));
        let body: String = (0..i % 7)
            .map(|k| format!("    if x > {k} {{\n        return step(x - {k});\n    }}\n"))
            .collect();
        std::fs::write(
            dir.join("src").join(format!("m{i:02}.rs")),
            format!(
                "use crate::Shape;\n\n\
                 pub enum Mode{i} {{ A, B }}\n\n\
                 pub struct S{i};\n\n\
                 impl Shape for S{i} {{\n    fn area(&self) -> u32 {{ step({i}) }}\n}}\n\n\
                 pub fn step(x: u32) -> u32 {{\n{body}    // TODO step {i}\n    x + 1\n}}\n\n\
                 pub fn run_{i}(m: Mode{i}) -> u32 {{\n    match m {{\n        Mode{i}::A => step(1),\n        _ => 0,\n    }}\n}}\n\n\
                 #[cfg(test)]\nmod tests {{\n    #[test]\n    fn t() {{ assert_eq!(super::step({i}), {i} + 1); }}\n}}\n"
            ),
        )
        .unwrap();
    }
    lib.push_str("pub trait Shape {\n    fn area(&self) -> u32;\n    fn name(&self) -> &str { \"shape\" }\n}\n");
    std::fs::write(dir.join("src/lib.rs"), lib).unwrap();
    std::fs::write(
        dir.join("src/helpers.rs"),
        "pub fn sample() -> u32 { crate::m01::step(2) }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("tests/it.rs"),
        "#[test]\nfn it() { many::m02::step(3); }\n",
    )
    .unwrap();
    for i in 0..20 {
        std::fs::write(
            dir.join("web").join(format!("w{i:02}.ts")),
            format!(
                "export interface Shape {{ area(): number; }}\n\
                 export class W{i} implements Shape {{\n  area(): number {{ return step({i}); }}\n}}\n\
                 function step(x: number): number {{\n  if (x > 3) {{ return 0; }}\n  return x + 1; // TODO web {i}\n}}\n"
            ),
        )
        .unwrap();
        std::fs::write(
            dir.join("web").join(format!("c{i:02}.cs")),
            format!(
                "class C{i} : Shape {{\n  int Area() {{ return Step({i}); }}\n  int Step(int x) {{ if (x > 2) return 0; return x; }}\n}}\n"
            ),
        )
        .unwrap();
    }
    std::fs::write(dir.join("web/blob.bin"), b"step\0step\n").unwrap();
    dir
}

/// Commands that read many files, with most options that change what is
/// read, matched, parsed or printed.
const MANY_COMMANDS: &[&[&str]] = &[
    &["search", "step"],
    &["search", "step", "--all", "--why"],
    &["search", "step", "--budget", "2000"],
    &["search", "TODO"],
    &["search", "TODO", "--brief"],
    &["search", "-e", "step", "-e", "area", "-e", "Mode3"],
    &["search", "-e", "Mode17", "-e", "run_17"],
    &["search", "Mode[0-9]::A"],
    &["search", "Mode1?[0-9]::A"],
    &[
        "search",
        "-e",
        "Mode[0-9]::A",
        "-e",
        "Mode1[0-9]::A",
        "-e",
        "step",
    ],
    &["search", "step", "-C", "2", "--no-tests"],
    &["search", "step", "--tests-only"],
    &["search", "step", "-l"],
    &["search", "step", "-v", "--budget", "3000"],
    &["search", "step", "--not", "return"],
    &["search", "step", "--plain"],
    &["search", "step", "--plain", "--no-tests", "-A", "1"],
    &["search", "st(ep", "web"],
    &["search", "nothing\\|step"],
    &[
        "search",
        "-e",
        "st(ep",
        "-e",
        "Mode2::A",
        "-e",
        "run_1\\|run_2",
        "-e",
        "nothing",
    ],
    &["search", "-e", "st(ep", "-e", "run_1\\|run_2", "--plain"],
    &["search", "-e", "(S1", "-e", "zzz", "-v", "src/m01.rs"],
    &["search", "-w", "x", "-k", "ref"],
    &["callers", "step"],
    &["callers", "step", "--depth", "3", "--budget", "100000"],
    &["callers", "area", "--no-tests"],
    &["def", "step", "Shape", "S7", "nothing"],
    &["def", "Shape::area"],
    &["impls", "Shape"],
    &["impls", "Shape", "web"],
    &["matches", "Mode5"],
    &[
        "outline",
        "src/m05.rs",
        "web/w03.ts",
        "web/c04.cs",
        "src/lib.rs",
    ],
    &["show", "run_9"],
    &[
        "show",
        "run_3",
        "step",
        "S7",
        "Shape::area",
        "Mode1",
        "src/x.rs",
    ],
    &["show", "Mode1", "Mode2", "Mode3", "src/m01.rs:2-3"],
    &["show", "step"],
    &["show", "src/m01.rs:1-5", "web/w01.ts", "src/m01.rs:7-9"],
    &["files"],
    &["files", "web", "--include", "*.ts"],
    &[
        "search",
        "step",
        "src",
        "+",
        "callers",
        "run_3",
        "+",
        "def",
        "Mode3",
        "+",
        "impls",
        "Shape",
        "+",
        "outline",
        "src/m00.rs",
    ],
];

// "Code organisation and tests", item 4: on a tree of many files, every
// command gives the same standard output, standard error and exit status
// with GX_THREADS unset, 1, 2 and 7 (each run of `gx_in` checks it; every
// other test of this file runs through `gx_in` too).
#[test]
fn spec7_many_files_same_output_for_every_thread_count() {
    let dir = many_files("gx-spec7-many");
    for args in MANY_COMMANDS {
        let out = gx_in(&dir, args, None);
        assert!(
            !out.stdout.is_empty(),
            "`gx {}` printed nothing",
            args.join(" ")
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// Item 4, on real code: gx's own source.
#[test]
fn spec7_own_source_same_output_for_every_thread_count() {
    let dir = root();
    for args in [
        &["search", "parsed", "src"][..],
        &["search", "fn ", "src", "--budget", "20000"],
        &["search", "Kind::Def", "src"],
        &["callers", "parse", "src", "--depth", "3"],
        &["def", "Sym", "parse", "src"],
        &["impls", "Syntax", "src"],
        &["matches", "Kind", "src"],
        &["outline", "src/main.rs", "src/files.rs"],
        &["files", "src"],
    ] {
        gx_in(&dir, args, None);
    }
}

// Item 5: a value of GX_THREADS that is not a whole number above 0 is
// ignored: the output is that of GX_THREADS unset.
#[test]
fn spec7_bad_thread_counts_are_ignored() {
    let dir = many_files("gx-spec7-bad");
    for args in [
        &["search", "step"][..],
        &["search", "Mode4"],
        &["callers", "step", "--depth", "3"],
        &["def", "step"],
        &["impls", "Shape"],
        &["files"],
    ] {
        let want = gx_once(&dir, args, None, None);
        for bad in ["0", "abc", "", "-1", "2.5", " 2"] {
            let got = gx_once(&dir, args, None, Some(bad));
            assert!(
                got.stdout == want.stdout && got.stderr == want.stderr && got.status == want.status,
                "`gx {}` with GX_THREADS={bad:?} differs from GX_THREADS unset",
                args.join(" ")
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
