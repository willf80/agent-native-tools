# How often are names not enough?

Two scripts behind [`docs/design/semantic.md`](../../../docs/design/semantic.md). They parse the benchmark repositories with tree-sitter (Python bindings) and read no benchmark question, so the Rust implementer may read them.

| File | What it counts |
|---|---|
| `tiers.py <repo>` | Call sites by how they can be attributed to one definition: unique name, owner named in the call, or neither |
| `receivers.py <repo>` | For method calls with a shared name, whether the receiver's type is written nearby and has such a method |

Run on helix `1a3fdfd`, nushell `85a3d9a` and zed `a36d485`.
