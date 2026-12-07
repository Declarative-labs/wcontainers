#!/bin/bash
# Builds the generator, writes a set's crates twice and compares the two, then builds the crates written in a
# workspace of their own (beside copies of the repository crates they name) under the repository's lints.
#   check-output.sh <set> <work folder>      run from the repository's root, inside its `nix develop`
set -uo pipefail
# Any step that fails makes the script exit 1 at its end, after every later step has run and shown its lines.
failed=0
set_name=$1
work=$2
repository=$PWD
generator=$repository/tools/api-crate-generator
step() { echo; echo "=== $*"; }

step "versions"
rustc --version; cargo --version; cut -d" " -f1-3 /proc/loadavg

step "the generator: build, every warning shown, and its own tests"
winmd=$("$generator/fetch-metadata.sh" "$work/metadata") || { echo "metadata: status $?"; exit 1; }
(cd "$generator" && CARGO_TARGET_DIR=$work/generator cargo build --release 2>&1 | grep -E '^(warning|error)|-->' ; s=${PIPESTATUS[0]}; echo "build status $s"; exit "$s") || failed=1
# The unit tests and the census; the written sets' tests need the C headers and registries, and run where those are.
(cd "$generator" && CARGO_TARGET_DIR=$work/generator cargo test --release --bins --test windows 2>&1 | grep -E '^test |test result|panicked'; s=${PIPESTATUS[0]}; echo "test status $s"; exit "$s") || failed=1
binary=$work/generator/release/api-crate-generator

step "generate twice"
rm -rf "$work/first" "$work/second"
"$binary" generate "$winmd" "$set_name" "$work/first" > "$work/report.txt"; s=$?; echo "first status $s"; [ "$s" = 0 ] || failed=1
"$binary" generate "$winmd" "$set_name" "$work/second" > /dev/null; s=$?; echo "second status $s"; [ "$s" = 0 ] || failed=1
diff -r "$work/first" "$work/second" > /dev/null && echo "IDENTICAL: the two runs wrote the same files" || { echo "DIFFERENT: the two runs differ"; failed=1; }
find "$work/first" -name '*.rs' | sort | xargs wc -l | tail -1
sed -n '/^CRATE/p;/^ROWS/,/^UNMAPPED/p' "$work/report.txt"
echo "unmapped lines: $(sed -n '/^UNMAPPED/,/^RELIANCES/p' "$work/report.txt" | grep -vc '^UNMAPPED\|^RELIANCES')"
sed -n '/^RELIANCES/,$p' "$work/report.txt" | grep -E '^RELIANCES|^  [A-Za-z]|UNPINNED|MISSING'

step "build the crates written, in a workspace of their own"
build=$work/build
rm -rf "$build"; mkdir -p "$build/crates"
cp -r "$work/first/crates/." "$build/crates/"
# The repository crates the written ones name, and every crate those name by path in turn (the owner's crates change
# what they depend on, so no fixed list is kept here).
wanted="volatile-bytes byte-sink byte-source"
while [ -n "$wanted" ]; do
    next=""
    for crate in $wanted; do
        # The first folder under crates/ only: a path into a crate's own folders names that crate.
        crate=${crate%%/*}
        [ -e "$build/crates/$crate" ] && continue
        cp -r "$repository/crates/$crate" "$build/crates/"
        for manifest in $(find "$repository/crates/$crate" -name Cargo.toml); do
            for path in $(sed -n 's#.*path = "\([^"]*\)".*#\1#p' "$manifest"); do
                named=$(realpath -m "$(dirname "$manifest")/$path")
                case $named in "$repository/crates/"*) next="$next ${named#"$repository/crates/"}" ;; esac
            done
        done
    done
    wanted=$next
done
echo "repository crates copied: $(cd "$build/crates" && for c in *; do [ -e "$work/first/crates/$c" ] || printf '%s ' "$c"; done)"
# The repository's lock, so that the outside crates the copied ones name (vstd and what it brings) are the versions
# the repository builds with.
cp "$repository/Cargo.lock" "$build/"
# The owner's pointer crate is what the direct crates copy bytes with; his other implementations are not needed.
find "$build/crates/volatile-bytes/implementation" -mindepth 1 -maxdepth 1 -not -name pointer -exec rm -rf {} +
mkdir -p "$build/.cargo"; cp "$repository/.cargo/config.toml" "$build/.cargo/"
cp "$repository/rust-toolchain.toml" "$build/"
{
    echo '[workspace]'
    echo 'resolver = "3"'
    # A harness is written beside a slice's glue only, the C caller beside any glue: each glob is a member only when
    # one is there.
    members='"crates/*", "crates/*/conformance", "crates/*/implementation/*"'
    for extra in harness c-caller; do
        # (ls, not compgen: the machine's bash is built without programmable completion, which compgen belongs to.)
        if ls -d "$build"/crates/*/implementation/*/"$extra" > /dev/null 2>&1; then members="$members, \"crates/*/implementation/*/$extra\""; fi
    done
    echo "members = [$members]"
    echo
    sed -n '/^\[workspace.package\]/,/^$/p' "$repository/Cargo.toml"
    echo '[workspace.metadata.reviewable]'
    echo 'prefix = "wcontainers"'
    echo '# The two rule sets that ask a hosted model: no key is on this machine, and nothing of this goes out.'
    echo 'off = ["grammar", "comment-grammar"]'
    echo
    sed -n '/^\[workspace.lints.rust\]/,/^$/p;/^\[workspace.lints.clippy\]/,/^$/p' "$repository/Cargo.toml"
} > "$build/Cargo.toml"
cat "$build/Cargo.toml"
(cd "$build" && CARGO_TARGET_DIR=$work/target cargo check -j "${ARM_JOBS:-12}" --workspace 2>&1 | grep -E '^(warning|error)' | sort | uniq -c | sort -rn | head -40; s=${PIPESTATUS[0]}; echo "check status $s"; exit "$s") || failed=1
(cd "$build" && CARGO_TARGET_DIR=$work/target cargo check -j "${ARM_JOBS:-12}" --workspace --message-format short 2>&1 | grep -E ': (warning|error)' | head -60)
(cd "$build" && CARGO_TARGET_DIR=$work/target cargo clippy -j "${ARM_JOBS:-12}" --workspace -- -D warnings 2>&1 | grep -E '^(warning|error)' | sort | uniq -c | sort -rn | head -30; s=${PIPESTATUS[0]}; echo "clippy status $s"; exit "$s") || failed=1

step "the direct crates' own tests, each under a time limit"
directs=$(cd "$build/crates" && for folder in */implementation/direct; do sed -n 's/^name = "\(.*\)"/-p \1/p' "$folder/Cargo.toml" | head -1; done)
(cd "$build" && CARGO_TARGET_DIR=$work/target timeout 600 cargo test -j "${ARM_JOBS:-12}" --release $directs 2>&1 | grep -E '^test |test result|panicked|error'; s=${PIPESTATUS[0]}; echo "test status $s"; exit "$s") || failed=1

step "unsafe lines per crate written (the root manifest's way: lines naming unsafe, comments included)"
(cd "$work/first/crates" && for crate in $(find . -name Cargo.toml -exec dirname {} \; | sort); do
    echo "$(find "$crate" -name '*.rs' -not -path "$crate/implementation/*" -exec grep -c unsafe /dev/null {} + | awk -F: '{s+=$NF} END {print s+0}') $crate"
done)

if [ -n "${LINTER:-}" ]; then
    step "the linter on the crates written (no rule loosened; the two model rule sets off: no key here)"
    (cd "$build" && "$LINTER" reviewable check > "$work/linter.txt" 2>&1; echo "linter status $?")
    tail -3 "$work/linter.txt"
    echo "findings in the crates written, by rule (the copied repository crates left out):"
    generated=$(cd "$work/first/crates" && ls | paste -sd'|')
    awk -v crates="^ *--> crates/($generated)/" '
        /^error\[reviewable::/ { match($0, /reviewable::[a-z_]+/); rule = substr($0, RSTART + 12, RLENGTH - 12); next }
        rule != "" && /^ *-->/ { if ($0 ~ crates) count[rule]++; rule = "" }
        END { for (r in count) { printf "%7d %s\n", count[r], r; total += count[r] } printf "%7d TOTAL\n", total }' "$work/linter.txt" | sort -rn
fi

step "the script's own status: 1 when any step above failed"
echo "check-output status $failed"
exit "$failed"
