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
golden!(
    spec_e_batch,
    "mini",
    2,
    [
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
        "--why"
    ]
);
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
