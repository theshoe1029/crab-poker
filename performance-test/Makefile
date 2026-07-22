# Build the ported eq_calc calculators.
# Pure Python needs no build step (run with python3 eq_calc.py).

CC        ?= cc
CFLAGS    ?= -O3 -std=c11
CXX       ?= c++
CXXFLAGS  ?= -O3 -std=c++17
RUSTC     ?= rustc
CYTHON    ?= cython
RUSTFLAGS ?= -C opt-level=3 -C codegen-units=1 -C debuginfo=0 -C panic=abort -C strip=symbols -C target-cpu=native
PYCFLAGS  := $(shell python3-config --embed --cflags)
PYLDFLAGS := $(shell python3-config --embed --ldflags)

all: eq_calc_c eq_calc_cpp eq_calc_go eq_calc_rust eq_calc_cy

eq_calc_c: eq_calc.c
	$(CC) $(CFLAGS) -o $@ $<

eq_calc_cpp: eq_calc.cpp
	$(CXX) $(CXXFLAGS) -o $@ $<

eq_calc_go: eq_calc.go
	go build -o $@ $<

# Single-file Rust port (std only, no Cargo / external crates), mirroring the
# C++/Go ports. A standalone equivalent of crab-poker's eq_calc.
eq_calc_rust: eq_calc.rs
	$(RUSTC) $(RUSTFLAGS) -o $@ $<

# Cython port: --embed turns the .pyx into a C file with a main(), which is then
# compiled against libpython into a standalone executable like the other ports.
eq_calc_cy: eq_calc.pyx
	$(CYTHON) --embed -3 -o eq_calc_cy.c eq_calc.pyx
	$(CC) -O3 $(PYCFLAGS) -o $@ eq_calc_cy.c $(PYLDFLAGS)

clean:
	rm -f eq_calc_c eq_calc_cpp eq_calc_go eq_calc_rust eq_calc_cy.c

.PHONY: all clean
