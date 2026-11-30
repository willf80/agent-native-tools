# How long does an answer take?

Behind [spec 0007](../../../docs/specs/0007-speed.md). `timing.py <gx> [<gx>...]` runs 24 commands on five repositories, three times each, and prints the median time and whether the builds give the same output. It reads no benchmark question.

Repositories: zed (`a36d485`, 1.9 million lines of Rust), nushell (`85a3d9a`), helix (`1a3fdfd`), angular `packages/` (`63fa515`, 1.1 million lines of TypeScript), jellyfin (`ce2884c`, 376,000 lines of C#). Machine: 2 cores.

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

All 24 outputs are identical between the two builds. With `GX_THREADS=1`: 62.8 s and 60.3 s.

For comparison, on zed: `grep -rnE 'impl .* for' --include=*.rs .` takes about 40 ms, and `gx search … --plain`, which parses nothing, about 0.2 s. What `gx` adds to grep's time is the parsing of the files that hold a hit.
