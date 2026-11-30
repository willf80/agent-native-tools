#!/bin/sh
# Build gx and show what it answers on a project of yours. It only reads the project.
#
#   scripts/tour.sh /path/to/your/project [a function or class name]
#
# Needs a Rust toolchain (https://rustup.rs). Rust, TypeScript, JavaScript and C# files are read
# with their structure; any other text file can be searched and shown.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
project=${1:?usage: scripts/tour.sh /path/to/your/project [name]}
name=${2:-}
(cd "$here/gx" && cargo build --release --quiet)
gx="$here/gx/target/release/gx"
cd "$project"
echo "== gx files   (first lines)"
"$gx" files | head -12
if [ -z "$name" ]; then
    echo
    echo "Give a function or class name as second argument to see search, def, callers and impls."
    echo "The binary is $gx ; run '$gx help' for the commands."
    exit 0
fi
for c in "search $name --budget 1500" "def $name" "callers $name --budget 1500" "impls $name --budget 1500"; do
    echo
    echo "== gx $c"
    # shellcheck disable=SC2086
    "$gx" $c || true
done
