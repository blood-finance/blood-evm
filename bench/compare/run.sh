#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
TMP_BLOOD_BIN="/tmp/blood-evm-bench-$$"
TMP_BLOOD_OUT="/tmp/blood-evm-bench-out-$$.txt"
TMP_REVM_OUT="/tmp/revm-bench-out-$$.txt"
trap 'rm -f "${TMP_BLOOD_BIN}" "${TMP_BLOOD_OUT}" "${TMP_REVM_OUT}"' EXIT

export PATH="${HOME}/.blood/bin:${HOME}/.cargo/bin:${PATH}"
BLOOD_BIN="${BLOOD_BIN:-$(command -v blood)}"

echo "=== Building blood-evm CLI (--release --opt 3 --lto full) ==="
(cd "${REPO_ROOT}/cli" && "${BLOOD_BIN}" build --release --opt 3 --lto full -o "${TMP_BLOOD_BIN}")

echo "=== Building rust_revm (SpecId::CANCUN, lto=fat, codegen-units=1, target-cpu=native) ==="
(cd "${SCRIPT_DIR}/rust_revm" && RUSTFLAGS="-C target-cpu=native" cargo build --release --quiet)

echo ""
echo "=== Running blood-evm bench (pre-loaded WorldState + pre-analyzed JUMPDESTs) ==="
"${TMP_BLOOD_BIN}" bench | tee "${TMP_BLOOD_OUT}"

echo ""
echo "=== Running rust_revm bench (hoisted Evm + SpecId::CANCUN + to_analysed) ==="
(cd "${SCRIPT_DIR}/rust_revm" && RUSTFLAGS="-C target-cpu=native" cargo run --release --quiet) | tee "${TMP_REVM_OUT}"

echo ""
echo "=== Apples-to-Apples Cancun Parity & Latency Comparison ==="
python3 - "${TMP_BLOOD_OUT}" "${TMP_REVM_OUT}" <<'PYEOF'
import re, sys

def parse(path):
    rows = {}
    pat = re.compile(r"^BENCH\s+(\S+)\s+(\d+)\s+ns\s+\|\s+tx_gas=(\d+)\s+exec_gas=(\d+)\s+out=(0x[0-9a-fA-F]*)")
    with open(path) as f:
        for line in f:
            m = pat.match(line.strip())
            if m:
                rows[m.group(1)] = {
                    "ns": int(m.group(2)),
                    "tx_gas": int(m.group(3)),
                    "exec_gas": int(m.group(4)),
                    "out": m.group(5).lower(),
                }
    return rows

b = parse(sys.argv[1])
r = parse(sys.argv[2])
short_order = ["fib_100", "mulmod_64", "keccak_32x64b", "cancun_storage_mcopy", "nested_call_16x"]
heavy_order = ["fib_50000", "bn254_ecpairing_2p", "kzg_point_eval"]
order = short_order + heavy_order
assert set(order) == set(b.keys()) == set(r.keys()), f"workload mismatch: blood={b.keys()} revm={r.keys()}"

print(f"{'Workload':<22} {'blood-evm (ns)':>15} {'revm v19 (ns)':>15} {'ratio (b/r)':>12} {'tx_gas':>10} {'parity':>8}")
print("-" * 88)
all_ok = True
for group_label, group in [("Short Cancun Micro-Txs", short_order), ("Heavy Compute & Precompiles", heavy_order)]:
    print(f"# {group_label}")
    for name in group:
        bv, rv = b[name], r[name]
        ok = (bv["tx_gas"] == rv["tx_gas"] and bv["exec_gas"] == rv["exec_gas"] and bv["out"] == rv["out"])
        all_ok = all_ok and ok
        ratio = bv["ns"] / rv["ns"] if rv["ns"] > 0 else float("inf")
        print(f"{name:<22} {bv['ns']:>15} {rv['ns']:>15} {ratio:>11.2f}x {bv['tx_gas']:>10} {'MATCH' if ok else 'DIFF':>8}")
        if not ok:
            print(f"  MISMATCH {name}: blood={bv} revm={rv}", file=sys.stderr)

if not all_ok:
    sys.exit(1)
print("\nALL 8 CANCUN WORKLOADS BIT-FOR-BIT IDENTICAL (tx_gas, exec_gas, output).")
PYEOF
