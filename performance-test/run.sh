#!/bin/bash
# Benchmark crab-poker's eq_calc across single-file Rust, C, C++, Go, and Python ports.
#
# Runs each of four PLO scenarios ITERS times (default 10) per language,
# printing the computed equities and the average wall-clock time per run.
#
#   ITERS=10 ./run.sh          # default
#   ITERS=2  ./run.sh          # quicker (Python is ~100-200x slower than C++)
set -euo pipefail
cd "$(dirname "$0")"

ITERS="${ITERS:-10}"

# Build the compiled calculators if needed.
make all >/dev/null

# Scenarios: name, then the hands (space-separated, quoted as one arg group).
# Each hand uses no duplicate cards across the whole scenario.
run_scenario() {
  local name="$1"; shift
  local hands=("$@")

  echo "=============================================================="
  echo "$name  (hands: ${hands[*]})  x${ITERS} runs"
  echo "--------------------------------------------------------------"

  hyperfine "./eq_calc_rust ${hands[*]}" --warmup 3
  hyperfine  "./eq_calc_c ${hands[*]}" --warmup 3
  hyperfine  "./eq_calc_cpp ${hands[*]}" --warmup 3
  hyperfine  "./eq_calc_go ${hands[*]}" --warmup 3
  hyperfine "./eq_calc_cy ${hands[*]}" --warmup 3
  # bench "Python" python3 eq_calc.py "${hands[@]}" - python is 100x slower
  echo "--------------------------------------------------------------"
}

run_scenario "4-card PLO, 1v1"   "AsAhKsKh"     "QcQdJcJd"
run_scenario "4-card PLO, 3-way" "AsAhKsKh"     "QcQdJcJd"   "Tc9d8h7s"
run_scenario "5-card PLO, 1v1"   "AsAhKsKhQs"   "JcJdTc9d8h"
run_scenario "5-card PLO, 3-way" "AsAhKsKhQs"   "JcJdTc9d8h" "7c6d5h4s3c"
