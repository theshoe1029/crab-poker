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

  bench "Rust  " ./eq_calc_rust "${hands[@]}"
  bench "C     " ./eq_calc_c    "${hands[@]}"
  bench "C++   " ./eq_calc_cpp  "${hands[@]}"
  bench "Go    " ./eq_calc_go   "${hands[@]}"
  bench "Cython" ./eq_calc_cy   "${hands[@]}"
  # bench "Python" python3 eq_calc.py "${hands[@]}" - python is 100x slower
  echo
}

# bench <label> <command...> : run command ITERS times, time it, print result.
bench() {
  local label="$1"; shift
  local result=""
  local start end
  start=$(python3 -c 'import time; print(time.time())')
  for ((i = 0; i < ITERS; i++)); do
    result=$("$@")
  done
  end=$(python3 -c 'import time; print(time.time())')
  local avg
  avg=$(python3 -c "print(f'{($end - $start)/$ITERS:.4f}')")
  printf "  %s  avg %8ss/run   %s\n" "$label" "$avg" "$result"
}

run_scenario "4-card PLO, 1v1"   "AsAhKsKh"     "QcQdJcJd"
run_scenario "4-card PLO, 3-way" "AsAhKsKh"     "QcQdJcJd"   "Tc9d8h7s"
run_scenario "5-card PLO, 1v1"   "AsAhKsKhQs"   "JcJdTc9d8h"
run_scenario "5-card PLO, 3-way" "AsAhKsKhQs"   "JcJdTc9d8h" "7c6d5h4s3c"
