//! Golden tests: run the built `gx` binary with a fixture directory as the
//! working directory and compare its standard output, byte for byte, with a
//! file under `tests/golden/`. Setting `GX_BLESS=1` rewrites the golden files.

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn check(name: &str, fixture: &str, args: &[&str], exit: i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_gx"))
        .args(args)
        .current_dir(root().join("tests/fixtures").join(fixture))
        .output()
        .expect("run gx");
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
// Ignored: spec 0003, section C makes the segment `bogus` run as
// `show bogus`, which changes this output, while spec 0003 ("Code
// organisation and tests", item 3) says no golden file may change for any
// reason but section A. The golden file keeps the text of spec 0001 with
// only the rows of section A changed, until the research lead decides.
#[test]
#[ignore = "contradiction between spec 0003, section C and item 3; reported"]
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
        2,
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

#[test]
fn help_is_under_1600_bytes() {
    let out = Command::new(env!("CARGO_BIN_EXE_gx"))
        .arg("help")
        .output()
        .expect("run gx");
    assert!(
        out.stdout.len() < 1600,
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
    let out = Command::new(env!("CARGO_BIN_EXE_gx"))
        .args(args)
        .current_dir(root().join("tests/fixtures/flow"))
        .output()
        .expect("run gx");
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

// Acceptance test: a first segment without a command still fails as today.
#[test]
fn spec3_c_first_segment_needs_a_command() {
    let (stdout, code, stderr) = run_flow(&["src/store.rs:36-37"]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    assert!(stderr.starts_with("gx: unknown command: src/store.rs:36-37\n\ngx — code search"));
    let (stdout, code, _) = run_flow(&["src/store.rs:36-37", "+", "show", "src/lib.rs:7-8"]);
    assert_eq!(code, Some(2));
    assert!(
        String::from_utf8(stdout).unwrap().starts_with(
            "=== src/store.rs:36-37\ngx: unknown command: src/store.rs:36-37\n=== show"
        )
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
