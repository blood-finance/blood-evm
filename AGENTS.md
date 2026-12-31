# `blood-evm` — Agent & Contributor Guide

Pure-Blood Cancun Ethereum Virtual Machine (`v0.2.0`, `caps: []` core, all 10 precompiles, `16,847/16,847` official EEST v5.4.0 Cancun StateTests, 165 KiB 0-import WASM, verified on Blood `0.0.28`).

## 1. Fast Orientation
```sh
blood map .                  # Core VM public API map
blood show blood_evm.Evm     # Entry points & state types
```

## 2. File Map
- `types.blood` — `Address`, `TxEnv`, `BlockEnv`, `ExecResult`, `Log`, `Error`.
- `state.blood` — Accounts, transient storage (EIP-1153), warm/cold access sets (EIP-2929), nested call snapshots & rollback journal.
- `gas.blood` — Cancun opcode, memory expansion, stipend, and refund gas schedules.
- `interpreter.blood` — Complete Cancun bytecode execution loop and call/create frame stack.
- `evm.blood` — Transaction validation, EIP-1559/EIP-4844 fee accounting, execution entry points.
- `precompiles.blood`, `crypto.blood`, `secp256k1.blood`, `bn254.blood`, `bls12_381.blood` — All 10 Cancun precompiles in pure Blood (zero C bindings).
- `mpt.blood` — Merkle Patricia Trie state-root / receipts-root calculation.
- `evm_tests.blood`, `bn254_tests.blood`, `kzg_tests.blood`, `mpt_tests.blood`, `bench_tests.blood` — Unit, crypto, fuzz, and benchmark suites.
- `cli/`, `wasm/` — Separate workspace crates for the EEST CLI runner and 0-import WASM export (`WebAssembly.Module.imports(mod) === []`).

## 3. Hard Invariants
- **Core `caps: []` & zero C FFI:** Keep root `package.blood` at `caps: []` with zero host-service `needs {}` and zero floats.
- **0-import WASM:** Do not introduce imports into the `wasm/` build (`wasm/verify.mjs` asserts `imports.length === 0`).
- **Spec conformance:** Any opcode, gas, state, or precompile change must keep official Cancun EEST vectors green.
- **Keep `bench_*` in `bench_tests.blood`** and keep `blood lint` at `0` findings (`{"lexicon": true}`).

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 85
```
