#!/bin/bash
# Runs the spike's harness, ported, on a slice's crates as check-output.sh built them.
#   run-harness.sh <build folder> <target folder> [tests] [attacks] [asan] [fuzz] [measure]
# Each attack test runs alone under a time limit, in the default build, the small-table build and under
# AddressSanitizer; FUZZ_RUNS lists "mode:seed:calls" runs, each one process under AddressSanitizer.
# Exits 1 when any test, build or run failed, or when a step ran no test at all (a build that made nothing to run).
set -u
build=$1 target=$2; shift 2
steps=${*:-tests attacks asan}
here=$(cd "$(dirname "$0")" && pwd)
cd "$build"
step() { echo; echo "=== $*"; }
# The runs made and those that failed, over every step.
runs=0 failures=0
failed() { failures=$((failures + 1)); echo "FAILED: $*"; }
has() { case " $steps " in *" $1 "*) return 0 ;; esac; return 1; }
package=(-p wcontainers-direct3d-11-direct-harness)
filter='^ATTACK|^CHECK2|^FUZZ|^test |test result|panicked|error|SUMMARY|ERROR: AddressSanitizer|WRITE of|READ of|SEGV|signal|Abort|abort|heap-buffer|allocation-size|assertion|left:|right:'
each_attack() {
    local ran=0
    for test in attack_c attack_table check2_c game undo; do
        for name in $(CARGO_TARGET_DIR=$target cargo test --release "$@" --test $test -- --list 2>/dev/null | sed -n 's/: test$//p'); do
            CARGO_TARGET_DIR=$target timeout 300 cargo test --release "$@" --test $test -- --exact "$name" --test-threads=1 --nocapture 2>&1 |
                grep -E "$filter" | grep -vE '^test result|running' | head -8
            local status=${PIPESTATUS[0]}
            echo "  $test $name: status $status"
            ran=$((ran + 1))
            [ "$status" = 0 ] || failed "$test $name"
        done
    done
    runs=$((runs + ran))
    [ "$ran" -gt 0 ] || failed "no test of the harness ran"
}
if has tests || has attacks; then
    for feature in "" small-table; do
        step "every test of the harness, each alone under a time limit; ${feature:-default}"
        each_attack "${package[@]}" ${feature:+--features $feature}
    done
fi
# The machine's own target, which the sanitizer build names, and the variable that gives its C compiler.
host=$(rustc -vV | sed -n 's/^host: //p')
cc_variable=CC_${host//-/_}
asan_env() {
    export RUSTC_BOOTSTRAP=1 STAND_INS_ASAN=1 "$cc_variable=$here/harness/stand-ins/zigcc"
    export ASAN_OPTIONS=detect_leaks=0:abort_on_error=1:halt_on_error=1:allocator_may_return_null=1
    # The repository's own flags (.cargo/config.toml), which RUSTFLAGS replaces, and the sanitizer.
    export RUSTFLAGS="-Zcrate-attr=feature(register_tool) -Zcrate-attr=register_tool(reviewable) -Zsanitizer=address -C force-frame-pointers=yes -C link-arg=-latomic"
}
if has asan; then
    asan_env
    asan=("${package[@]}" --target "$host")
    target_plain=$target; target=$target/asan
    step "asan build"
    CARGO_TARGET_DIR=$target cargo test --release "${asan[@]}" --tests --no-run 2>&1 | grep -E '^(error|warning)|-->|Finished' | head -20
    [ "${PIPESTATUS[0]}" = 0 ] || failed "the asan build"
    step "asan: is the C instrumented? (asan symbols in the stand-ins' objects)"
    nm "$(find $target -name 'libstand_ins.a' | head -1)" 2>/dev/null | grep -c '__asan_report'
    step "asan: every test of the harness"
    each_attack "${asan[@]}"
    target=$target_plain
    unset RUSTC_BOOTSTRAP STAND_INS_ASAN "$cc_variable" RUSTFLAGS
fi
if has fuzz; then
    asan_env
    asan=("${package[@]}" --target "$host")
    CARGO_TARGET_DIR=$target/asan cargo test --release "${asan[@]}" --test fuzz --no-run 2>&1 | tail -1
    binary=$(CARGO_TARGET_DIR=$target/asan cargo test --release "${asan[@]}" --test fuzz --no-run --message-format=json 2>/dev/null | grep -o '"executable":"[^"]*fuzz-[^"]*"' | cut -d'"' -f4 | tail -1)
    [ -n "$binary" ] || failed "the fuzz build made no binary"
    for run in ${FUZZ_RUNS:-liar-correct:1:100000}; do
        IFS=: read -r mode seed calls <<<"$run"
        step "fuzz under AddressSanitizer: $mode, seed $seed, $calls calls"
        log=$target/fuzz-$mode-$seed.log
        FUZZ_MODE=$mode FUZZ_SEED=$seed FUZZ_CALLS=$calls FUZZ_THREADS=${FUZZ_THREADS:-8} timeout 3600 "$binary" --ignored --exact fuzz --nocapture >$log 2>&1
        status=$?
        grep -E '^FUZZ' $log
        [ $status = 0 ] || { echo "--- the run's last lines"; grep -v 'the liar panics\|^note: run with' $log | tail -40; }
        echo "status $status"
        runs=$((runs + 1))
        [ "$status" = 0 ] || failed "fuzz $run"
    done
fi
if has measure; then
    # The cost table (the spike's measure test, ported), pinned to one core (MEASURE_CORE, default 92); the load printed.
    core=${MEASURE_CORE:-92}
    step "measure, pinned to core $core, load $(cut -d' ' -f1-3 /proc/loadavg)"
    CARGO_TARGET_DIR=$target cargo test --release "${package[@]}" --test measure --no-run 2>&1 | tail -1
    CARGO_TARGET_DIR=$target taskset -c "$core" cargo test --release "${package[@]}" --test measure -- --ignored --nocapture --test-threads=1 2>&1 |
        grep -E '^\||^load|test result|panicked'
    status=${PIPESTATUS[0]}
    echo "status $status"
    runs=$((runs + 1))
    [ "$status" = 0 ] || failed "measure"
fi
echo
echo "run-harness: $runs runs, $failures failed"
[ "$failures" = 0 ]
