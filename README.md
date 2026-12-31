<div align="center">
  <img src="assets/hero-banner.png" alt="blood-evm v0.2.0 — Zero-capability Cancun Ethereum Virtual Machine, all 10 precompiles (BN254 + BLS12-381 KZG), MPT state root, and 0-import WASM engine in pure Blood" width="100%" />
</div>

<p align="center">
  <strong>Zero-capability (<code>caps: []</code>) Cancun Ethereum Virtual Machine — all 10 precompiles (BN254 + EIP-4844 KZG), MPT state root, 665 KiB CLI verifier, and 165 KiB 0-import WebAssembly engine in pure <a href="https://github.com/anomalyco/blood">Blood</a>.</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/core-caps%3A%20%5B%5D-dc2626?style=flat-square" alt="caps: [] core" />
  <a href="#verification--performance-scorecard"><img src="https://img.shields.io/badge/EEST%20v5.4.0%20Cancun-16%2C847%2F16%2C847%20PASS-238636?style=flat-square" alt="16,847/16,847 Official EEST v5.4.0 Cancun GeneralStateTests Passed" /></a>
  <a href="#verification--performance-scorecard"><img src="https://img.shields.io/badge/ETH%20VMTests-61%2F61%20PASS-238636?style=flat-square" alt="61/61 Official Ethereum VMTests Passed" /></a>
  <a href="#precompile-support-matrix"><img src="https://img.shields.io/badge/Cancun%20Precompiles-10%2F10%20(BN254%2BKZG)-238636?style=flat-square" alt="10/10 Cancun Precompiles Implemented" /></a>
  <a href="#0-import-webassembly"><img src="https://img.shields.io/badge/WASM-165%20KiB%20%C2%B7%200%20imports-161b22?style=flat-square" alt="165 KiB 0-import WASM" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#benchmarks-vs-rust-revm-v1970">revm Benchmarks</a> ·
  <a href="#quickstart">Quickstart (EEST &amp; CLI)</a> ·
  <a href="#0-import-webassembly">0-Import WASM</a> ·
  <a href="#precompile-support-matrix">10/10 Precompiles</a> ·
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="https://github.com/blood-finance">Blood Finance Org</a>
</p>

<p align="center">
  <img src="assets/demo.gif" alt="Live terminal demo: 16,847/16,847 official EEST v5.4.0 Cancun GeneralStateTests, 61/61 VMTests, 8-workload revm v19.7.0 parity including BN254 & KZG, and 165 KiB 0-import WASM" width="100%" />
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production mainnet nodes or real-money custody — use synthetic data and test vectors only.

## Benchmarks vs Rust `revm v19.7.0`

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/revm-bench-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/revm-bench-light.svg" />
    <img src="assets/revm-bench-dark.svg" alt="blood-evm v0.2.0 -O3 vs Rust revm v19.7.0 -O3 Cancun benchmarks across 8 short, heavy, and precompile workloads on Apple M4 Max" width="100%" />
  </picture>
</p>

Every workload executes **identical Cancun EVM bytecode** and asserts bit-for-bit parity on `tx_gas`, `exec_gas`, and output bytes before timing (Apple M4 Max, `macos-arm64`, reproducible via `./bench/compare/run.sh`):

### Short Cancun Micro-Txs (5 workloads)

| Workload | `blood-evm` (`-O3`, `lto=full`) | `revm v19.7.0` (`-O3`, `lto=fat`, `cpu=native`) | Ratio (`b/r`) | `tx_gas` | `exec_gas` | Parity |
| :--- | ---: | ---: | ---: | ---: | ---: | :---: |
| `fib_100` (100-iter stack/`ADD` loop) | **4,710 ns** | 4,970 ns | **0.95x** | `26,549` | `5,549` | MATCH |
| `mulmod_64` (64× 256-bit `MULMOD` + `ADDMOD`) | 7,422 ns | **5,933 ns** | 1.25x | `26,810` | `5,810` | MATCH |
| `keccak_32x64b` (32× chained `KECCAK256` 64B) | **6,865 ns** | 7,817 ns | **0.88x** | `24,544` | `3,544` | MATCH |
| `cancun_storage_mcopy` (`SSTORE`/`SLOAD` + `TSTORE` + `MCOPY`) | **4,790 ns** | 7,665 ns | **0.62x** | `120,710` | `99,710` | MATCH |
| `nested_call_16x` (16× nested `CALL` + `SSTORE` + `LOG1`) | **5,116 ns** | 10,092 ns | **0.51x** | `68,014` | `47,014` | MATCH |

### Heavy Compute & Cryptographic Precompiles (3 workloads)

| Workload | `blood-evm` (`-O3`, `lto=full`) | `revm v19.7.0` (`-O3`, `lto=fat`, `cpu=native`) | Ratio (`b/r`) | `tx_gas` | `exec_gas` | Parity |
| :--- | ---: | ---: | ---: | ---: | ---: | :---: |
| `fib_50000` (50,000-iter loop · 750k opcodes) | 1.63 ms (`1,631,820 ns`) | **1.41 ms** (`1,405,494 ns`) | 1.16x | `2,771,049` | `2,750,049` | MATCH |
| `bn254_ecpairing_2p` (`STATICCALL 0x08` · 2-pair BN254) | **448.5 µs** (`448,481 ns`) | 1,249.3 µs (`1,249,277 ns`) | **0.36x** | `134,210` | `113,210` | MATCH |
| `kzg_point_eval` (`STATICCALL 0x0a` · mainnet EIP-4844 KZG) | 935.8 µs (`935,833 ns`) | **649.4 µs** (`649,350 ns`) | 1.44x | `71,177` | `50,177` | MATCH |

<details>
<summary><strong>Honest benchmark methodology &amp; trade-offs</strong></summary>

- **Fair hoisting on both sides:** Rust `revm v19.7.0` pins `.with_spec_id(SpecId::CANCUN)`, pre-analyzes bytecode via `to_analysed(...)`, builds `Evm` once **outside** the timed loop (`evm.transact()` does not commit back to `InMemoryDB`), warms up KZG trusted-setup initialization before timing, and compiles with `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `RUSTFLAGS="-C target-cpu=native"`. `blood-evm` pre-loads accounts & `JUMPDEST` bitmaps outside the timed loop (`evm.transact_readonly()`) and compiles with `--release --opt 3 --lto full`.
- **Where `blood-evm` wins:** Pure-Blood Montgomery BN254 optimal Ate pairing (`bn254_ecpairing_2p`) runs **2.79x faster** than `revm`'s `substrate-bn` (`448.5 µs` vs `1,249.3 µs`). Lightweight frame & journal state makes `nested_call_16x` (**1.97x faster**) and `cancun_storage_mcopy` (**1.60x faster**) significantly faster on micro-txs.
- **Where `revm` / C `blst` wins (reported honestly):**
  - `fib_50000` removes fixed tx setup overhead to isolate raw 750,000-opcode loop throughput: `revm` is **16% faster** (`1.41 ms` vs `1.63 ms`, though `blood-evm` still sustains **~1.69 Ggas/s**).
  - `mulmod_64`: `revm`/`ruint` is **25% faster** on 256-bit modular multiplication loops.
  - `kzg_point_eval`: `revm` delegates `0x0a` to `c-kzg-4844` / `blst` (hand-tuned ARM64 C/assembly, `649.4 µs`). Pure, zero-FFI, `caps: []` Blood BLS12-381 (`bls12_381.blood`) verifies the exact same mainnet KZG proof in **`935.8 µs`** (**1.44x** of C/asm `blst`, with zero C dependencies and full 0-import WASM portability).
- **Binary footprint:** `blood-evm` native CLI binary is **665.4 KiB** (`681,354` bytes) vs `rust_revm` release benchmark binary **2.95 MiB** (`3,088,768` bytes — **4.5x smaller**).
- **Scope note:** `revm` is a full production Ethereum execution library supporting all forks (Frontier through Prague/Osaka), EIP-7702, and custom handler hooks; `blood-evm` implements Cancun, Constantinople, and Frontier (all 10 Cancun precompiles + MPT state root) as a zero-capability (`caps: []`) Blood library.

</details>

## Quickstart

### Use in your Blood project

Add the `caps: []` `blood_evm` library to your `package.blood`:

```blood
deps: [
    Dep {
        name: "blood_evm"
        source: .Git {
            url: "https://github.com/blood-finance/blood-evm"
            tag: "v0.2.0"
        }
        caps: []
    }
]
```

```sh
blood pkg lock && blood map blood_evm
```

### 1. Reproduce `16,847 / 16,847` official Ethereum `execution-spec-tests v5.4.0` Cancun StateTests (~2s)

```sh
git clone https://github.com/blood-finance/blood-evm && cd blood-evm
blood build blood_evm_cli.main --release --opt 3 --lto full -o ./blood-evm

# Download & extract official Ethereum Foundation Cancun GeneralStateTests (EEST v5.4.0)
curl -fsSL -o /tmp/fixtures_stable.tar.gz \
  https://github.com/ethereum/execution-spec-tests/releases/download/v5.4.0/fixtures_stable.tar.gz
mkdir -p /tmp/eest-v5.4.0 && tar -xzf /tmp/fixtures_stable.tar.gz -C /tmp/eest-v5.4.0

# Verify all 16,847 Cancun GeneralStateTests (full post-state MPT root + RLP-Keccak logs hash)
./blood-evm verify-state-tests /tmp/eest-v5.4.0/fixtures/state_tests
# -> 16847 / 16847 official Ethereum Cancun GeneralStateTests PASSED (0 failed, 2681 files, 2291 ms)
```

### 2. Verify all 61 official Ethereum VMTests & trace Cancun bytecode

```sh
# Verify all 61 official ethereum/legacytests VMTests bundled in vectors/
./blood-evm verify-vectors vectors/

# Execute & opcode-trace Cancun Fibonacci(100)
./blood-evm run 6000600160645b80156018576001900391810190916006565b505060005260206000f3 --trace
```

### 3. Embed the `caps: []` EVM library in Blood

```blood
namespace demo

pub fn run_cancun_demo() -> u64 {
    let evm = blood_evm.Evm.new(blood_evm.SpecId.Cancun)
    let code = blood_evm.hex_decode("602a5f5260205ff3") ?? Vec.new<u8>() // PUSH1 42, PUSH0, MSTORE, RETURN(0,32)
    let res = blood_evm.run_bytecode(blood_evm.SpecId.Cancun, code, [], 100_000)
    res.gas_used
}
```

> Star `blood-evm` if zero-capability, deterministic EVM execution in Blood interests you.

## 0-Import WebAssembly

The `wasm/` workspace package compiles the exact same `caps: []` Cancun EVM core — including **all 10 Cancun precompiles** (pure-Blood BN254 pairing + pure-Blood BLS12-381 EIP-4844 KZG!) — to a **165.3 KiB (`169,223` bytes)** standalone WebAssembly binary with **zero host imports** (`WebAssembly.Module.imports(mod) === []`):

```sh
BLOOD_WASM_LD=/path/to/wasm-ld \
  blood build blood_evm_wasm --target wasm32-unknown-unknown --emit cdylib --opt z --lto full -o wasm/blood-evm.wasm
```

```js
// Run in Node.js or any browser with an empty import object {}
const mod = new WebAssembly.Module(fs.readFileSync("wasm/blood-evm.wasm"));
console.log(WebAssembly.Module.imports(mod)); // []  <-- ZERO HOST IMPORTS
const inst = new WebAssembly.Instance(mod, {});
inst.exports.__wasm_call_ctors?.();
console.log(inst.exports.evm_run_cancun_fib(100n).toString(16)); // 33db76a7c594bfc3
```

`evm_exec_bytecode` executes arbitrary Cancun bytecode (including `STATICCALL` to BN254 `0x06–0x08` and EIP-4844 KZG `0x0a`), returns explicit status codes (`0 = Success`, `1 = Revert`, `2 = Halt`), writes `gas_used` and `out_len` via out-params, and caps `gas_limit` at `30,000,000` to prevent linear-memory OOM traps.

## Architecture & Capability Boundary

```text
blood-evm v0.2.0 workspace (Blood 0.0.28 · zero floats · zero FFI)
├─ blood_evm (root package · caps: [])           ← compile-time proof: zero .Net, .Fs, .Env, .Clock, .Process
│  ├─ interpreter.blood   140+ opcodes, fixed [U256; 1024] stack, precomputed JUMPDEST bitmap, STATICCALL guard
│  ├─ evm.blood           execute_frame + full Cancun transact() (EIP-1559/2930/3607/2681/684/4844/7610)
│  ├─ state.blood         WorldState, EIP-1153 TLOAD/TSTORE, EIP-2929 warm sets, EIP-6780/161, full Journal rollback
│  ├─ mpt.blood           Ethereum Yellow Paper Appendix D Merkle Patricia Trie (account + storage state roots)
│  ├─ gas.blood           Exact Frontier / Constantinople / Cancun gas schedules (EIP-150/2200/2929/3529/3860/5656)
│  ├─ precompiles.blood   All 10 Cancun precompiles (0x01–0x0a) in pure Blood — zero fail-closed gaps
│  ├─ bn254.blood         Pure-Blood alt_bn128 Montgomery F_p/F_p2/F_p12, G1/G2 subgroup check, optimal Ate pairing
│  ├─ bls12_381.blood     Pure-Blood BLS12-381 F_q/F_q2/F_q12, G1/G2 decompression, optimal Ate pairing, EIP-4844 KZG
│  ├─ secp256k1.blood     Pure-Blood F_p / Jacobian curve recovery (Shamir dual scalar mul)
│  ├─ crypto.blood        Keccak-256, SHA-256, pure-Blood RIPEMD-160, EIP-152 BLAKE2f
│  └─ deps (caps: [])     blood_u256 (exact U256/U512 Knuth D) · blood-finance/blood-eth-abi (RLP)
├─ cli/ (blood_evm_cli · caps: [.Stdio, .Env, .Fs]) ← 665 KiB native CLI (zero .Net!)
└─ wasm/ (blood_evm_wasm · caps: [])                ← 165 KiB 0-import wasm32-unknown-unknown cdylib
```

### Precompile Support Matrix

All **10 / 10 Cancun precompiles (`0x01`–`0x0a`)** are implemented in pure, zero-FFI, `caps: []` Blood:

| Address | Precompile | Status | Gas Schedule |
| :--- | :--- | :--- | :--- |
| `0x01` | `ecRecover` | **Implemented** (pure-Blood `secp256k1`) | `3,000` |
| `0x02` | `SHA2-256` | **Implemented** (`std.crypto.sha256`) | `60 + 12 * words` |
| `0x03` | `RIPEMD-160` | **Implemented** (pure-Blood Dobbertin-verified) | `600 + 120 * words` |
| `0x04` | `Identity` | **Implemented** | `15 + 3 * words` |
| `0x05` | `ModExp` | **Implemented** (word-wise Knuth D, checked-`U256` gas) | EIP-2565 (Cancun) / EIP-198 (Constantinople) |
| `0x06` | `ecAdd` | **Implemented** (pure-Blood BN254 G1 addition) | `150` (Cancun / EIP-1108) / `500` (Byzantium) |
| `0x07` | `ecMul` | **Implemented** (pure-Blood BN254 G1 scalar mul) | `6,000` (Cancun / EIP-1108) / `40,000` (Byzantium) |
| `0x08` | `ecPairing` | **Implemented** (pure-Blood BN254 Ate pairing + G2 subgroup check) | `45,000 + 34,000 * k` (Cancun / EIP-1108) |
| `0x09` | `BLAKE2f` | **Implemented** (pure-Blood EIP-152) | `rounds` |
| `0x0a` | `pointEvaluation` | **Implemented** (pure-Blood BLS12-381 EIP-4844 KZG + mainnet trusted setup) | `50,000` |

## Verification & Performance Scorecard

Verified on Apple M4 Max (`macos-arm64`, Blood `0.0.28 #43475fb3`):

| Axis | Verified Status (`v0.2.0` · `Blood 0.0.28 #43475fb3`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | Root `blood_evm` & `wasm/`: **`caps: []`** · `cli/`: `caps: [.Stdio, .Env, .Fs]` (zero `.Net`) · zero floats · zero FFI |
| **Official EEST Cancun StateTests** | **`16,847 / 16,847` official `ethereum/execution-spec-tests v5.4.0` Cancun GeneralStateTests PASSED** (`0` failed, `2,681` files, **`2.29s`** / `2,291 ms`, full MPT state root + logs hash) |
| **Official Ethereum VMTests** | **`61 / 61` official `ethereum/legacytests` VMTests PASSED** (exact gas, output, storage, balance, nonce, code, RLP-Keccak logs hash) |
| **Cancun Precompiles** | **10 / 10 implemented** in pure Blood (`0x01`–`0x0a`, including BN254 `ecAdd`/`ecMul`/`ecPairing` + BLS12-381 EIP-4844 KZG) |
| **Rust `revm v19.7.0` Parity** | **8 / 8** Cancun workloads (5 short + 3 heavy/precompile) match `revm v19.7.0` bit-for-bit on `tx_gas`, `exec_gas`, and output |
| **Checks & Sanitizers** | `blood check --all-errors` · **`0` lint findings** · **63 / 63** workspace tests across default, `-O3` native, `--guard=underflow`, and `--asan` |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (`7,998` random-bytecode gas/stack cases + `10,946` `STATICCALL` write-impossibility cases = **18,944** EVM fuzz cases) |
| **Binary & WASM Footprint** | Native CLI (`--release --opt 3 --lto full`): **665.4 KiB** (`681,354` B) · 0-import WASM (`--opt z --lto full`): **165.3 KiB** (`169,223` B, `imports = []`) |

```sh
blood check --all-errors
blood lint
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
./bench/compare/run.sh
```

## Contributing & Security

See [AGENTS.md](AGENTS.md) (for coding agents & fast repo orientation), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md). Concrete failing bytecode / Ethereum state-test JSON reproducers are the highest-value contribution.

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
