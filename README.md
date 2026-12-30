<div align="center">
  <img src="assets/hero-banner.png" alt="blood-evm — Zero-capability Cancun Ethereum Virtual Machine, CLI tracer, and 0-import WASM engine in pure Blood" width="100%" />
</div>

<p align="center">
  <strong>Zero-capability (<code>caps: []</code>) Cancun Ethereum Virtual Machine, 423 KB CLI tracer, and 112 KB 0-import WebAssembly engine in pure <a href="https://github.com/anomalyco/blood">Blood</a>.</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/core-caps%3A%20%5B%5D-dc2626?style=flat-square" alt="caps: [] core" />
  <a href="#verification--performance-scorecard"><img src="https://img.shields.io/badge/ETH%20VMTests-61%2F61%20PASS-238636?style=flat-square" alt="61/61 Official Ethereum VMTests Passed" /></a>
  <a href="https://github.com/jackrdye/blood-mutants"><img src="https://img.shields.io/badge/mutants-86.98%25-238636?style=flat-square" alt="Mutation kill rate 86.98%" /></a>
  <a href="#0-import-webassembly"><img src="https://img.shields.io/badge/WASM-112%20KB%20%C2%B7%200%20imports-161b22?style=flat-square" alt="112 KB 0-import WASM" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#benchmarks-vs-rust-revm-v1970">revm Benchmarks</a> ·
  <a href="#quickstart">Quickstart</a> ·
  <a href="#0-import-webassembly">0-Import WASM</a> ·
  <a href="#architecture--capability-boundary">Architecture</a> ·
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="https://github.com/blood-finance">Blood Finance Org</a>
</p>

<p align="center">
  <img src="assets/demo.gif" alt="Live terminal demo: 61/61 official Ethereum VMTests, opcode tracer, revm v19.7.0 Cancun benchmark parity, and 0-import WASM" width="100%" />
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production mainnet nodes or real-money custody — use synthetic data and test vectors only.

## Benchmarks vs Rust `revm v19.7.0`

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/revm-bench-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/revm-bench-light.svg" />
    <img src="assets/revm-bench-dark.svg" alt="blood-evm -O3 vs Rust revm v19.7.0 -O3 Cancun benchmarks on Apple M4 Max" width="100%" />
  </picture>
</p>

Every workload executes **identical Cancun EVM bytecode** and asserts bit-for-bit parity on `tx_gas`, `exec_gas`, and 32-byte `out` before timing (Apple M4 Max, `macos-arm64`, reproducible via `./bench/compare/run.sh`):

| Workload | `blood-evm` (`-O3`, `lto=full`) | `revm v19.7.0` (`-O3`, `lto=fat`, `cpu=native`) | Ratio (`b/r`) | `tx_gas` | `exec_gas` | Parity |
| :--- | ---: | ---: | ---: | ---: | ---: | :---: |
| `fib_100` (100-iter stack/ADD loop) | **3,911 ns** | 4,824 ns | **0.81x** | `26,549` | `5,549` | MATCH |
| `mulmod_64` (64× 256-bit `MULMOD` + `ADDMOD`) | 6,976 ns | **6,482 ns** | 1.08x | `26,810` | `5,810` | MATCH |
| `keccak_32x64b` (32× chained `KECCAK256` 64B) | **7,015 ns** | 8,542 ns | **0.82x** | `24,544` | `3,544` | MATCH |
| `cancun_storage_mcopy` (`SSTORE`/`SLOAD` + `TSTORE` + `MCOPY`) | **4,865 ns** | 8,562 ns | **0.57x** | `120,710` | `99,710` | MATCH |
| `nested_call_16x` (16× nested `CALL` + `SSTORE` + `LOG1`) | **10,804 ns** | 10,950 ns | **0.99x** | `68,014` | `47,014` | MATCH |

<details>
<summary><strong>Honest benchmark methodology &amp; caveats</strong></summary>

- **Fair hoisting on both sides:** Rust `revm v19.7.0` pins `.with_spec_id(SpecId::CANCUN)`, pre-analyzes bytecode via `to_analysed(...)`, builds `Evm` once **outside** the timed loop (`evm.transact()` does not commit back to `InMemoryDB`), and compiles with `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `RUSTFLAGS="-C target-cpu=native"`. `blood-evm` pre-loads accounts & `JUMPDEST` bitmaps outside the timed loop (`evm.transact_readonly()`) and compiles with `--release --opt 3 --lto full`.
- **Binary footprint:** `blood-evm` native CLI binary is **423 KiB** (`433,446` bytes) vs `rust_revm` release benchmark binary **3.80 MiB** (`3,980,336` bytes — **9.2x smaller**).
- **Important scope caveat:** `revm` is a full production Ethereum execution library supporting all forks (Frontier through Prague/Osaka), EIP-4844 KZG, BN254 pairing, EIP-7702, and full handler hooks; `blood-evm` is a compact Cancun/Constantinople/Frontier subset with precompiles `0x01..0x05` + `0x09` implemented and `0x06..0x08`/`0x0a` failing closed. On 256-bit `MULMOD` heavy loops (`mulmod_64`), `revm`/`ruint` is ~8% faster.

</details>

## Quickstart

### 1. Run all 61 official Ethereum Foundation VMTests & trace bytecode via CLI

```sh
git clone https://github.com/blood-finance/blood-evm && cd blood-evm
blood build blood_evm_cli.main --release --opt 3 --lto full -o ./blood-evm

# Verify all 61 official ethereum/legacytests Constantinople VMTests
./blood-evm verify-vectors vectors/

# Execute & opcode-trace Cancun Fibonacci(100)
./blood-evm run 6000600160645b80156018576001900391810190916006565b505060005260206000f3 --trace
```

### 2. Embed the `caps: []` EVM library in Blood

```blood
namespace demo

pub fn run_cancun_demo() -> u64 {
    let evm = blood_evm.Evm.new(blood_evm.SpecId.Cancun)
    let code = blood_evm.hex_decode("602a5f5260205ff3") ?? Vec.new<u8>() // PUSH1 42, PUSH0, MSTORE, RETURN(0,32)
    let res = evm.run_bytecode(code.as_slice(), Vec.new<u8>().as_slice(), 100_000)
    res.gas_used
}
```

> Star `blood-evm` if zero-capability, deterministic EVM execution in Blood interests you.

## 0-Import WebAssembly

The `wasm/` workspace package compiles the exact same `caps: []` Cancun EVM core to a **112.4 KiB (`115,100` bytes)** standalone WebAssembly binary with **zero host imports** (`WebAssembly.Module.imports(mod) === []`):

```sh
BLOOD_WASM_LD=/path/to/wasm-ld \
  blood build blood_evm_wasm --target wasm32-unknown-unknown --emit cdylib --opt z --lto full -o blood-evm.wasm
```

```js
// Run in Node.js or any browser with an empty import object {}
const mod = new WebAssembly.Module(fs.readFileSync("blood-evm.wasm"));
console.log(WebAssembly.Module.imports(mod)); // []  <-- ZERO HOST IMPORTS
const inst = new WebAssembly.Instance(mod, {});
inst.exports.__wasm_call_ctors?.();
console.log(inst.exports.evm_run_cancun_fib(100n).toString(16)); // 33db76a7c594bfc3
```

`evm_exec_bytecode` returns explicit status codes (`0 = Success`, `1 = Revert`, `2 = Halt`), writes `gas_used` and `out_len` via out-params, and caps `gas_limit` at `30,000,000` to prevent linear-memory OOM traps.

## Architecture & Capability Boundary

```text
blood-evm workspace (Blood 0.0.28 · zero floats · zero FFI)
├─ blood_evm (root package · caps: [])           ← compile-time proof: zero .Net, .Fs, .Env, .Clock, .Process
│  ├─ interpreter.blood   140+ opcodes, fixed [U256; 1024] stack, precomputed JUMPDEST bitmap, STATICCALL guard
│  ├─ evm.blood           execute_frame + full Cancun transact() (EIP-1559/2930/3607/2681/684/7610)
│  ├─ state.blood         WorldState, EIP-1153 TLOAD/TSTORE, EIP-2929 warm sets, EIP-6780/161, full Journal rollback
│  ├─ gas.blood           Exact Frontier / Constantinople / Cancun gas schedules (EIP-150/2200/2929/3529/3860/5656)
│  ├─ precompiles.blood   0x01 ecRecover · 0x02 SHA256 · 0x03 RIPEMD160 · 0x04 Identity · 0x05 ModExp (Knuth D) · 0x09 BLAKE2f
│  ├─ secp256k1.blood     Pure-Blood F_p / Jacobian curve recovery (Shamir dual scalar mul)
│  ├─ crypto.blood        Keccak-256, SHA-256, pure-Blood RIPEMD-160, EIP-152 BLAKE2f
│  └─ deps (caps: [])     blood_u256 (exact U256/U512 Knuth D) · blood-finance/blood-eth-abi (RLP)
├─ cli/ (blood_evm_cli · caps: [.Stdio, .Env, .Fs]) ← 423 KiB native CLI (zero .Net!)
└─ wasm/ (blood_evm_wasm · caps: [])                ← 112 KiB 0-import wasm32-unknown-unknown cdylib
```

### Precompile Support Matrix

| Address | Precompile | Status | Gas Schedule |
| :--- | :--- | :--- | :--- |
| `0x01` | `ecRecover` | Implemented (pure-Blood `secp256k1`) | `3,000` |
| `0x02` | `SHA2-256` | Implemented (`std.crypto.sha256`) | `60 + 12 * words` |
| `0x03` | `RIPEMD-160` | Implemented (pure-Blood Dobbertin-verified) | `600 + 120 * words` |
| `0x04` | `Identity` | Implemented | `15 + 3 * words` |
| `0x05` | `ModExp` | Implemented (word-wise Knuth D, checked-`U256` gas) | EIP-2565 (Cancun) / EIP-198 (Constantinople) |
| `0x09` | `BLAKE2f` | Implemented (pure-Blood EIP-152) | `rounds` |
| `0x06`–`0x08`, `0x0a` | BN254 (`ecAdd`/`ecMul`/`ecPairing`) & KZG | **Fail-closed** (`PrecompileError`, never silent EOA success) | Consumes forwarded gas |

## Verification & Performance Scorecard

Verified on Apple M4 Max (`macos-arm64`, Blood `0.0.28 #43475fb3`):

| Axis | Verified Status (`Blood 0.0.28 #43475fb3`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | Root `blood_evm` & `wasm/`: **`caps: []`** · `cli/`: `caps: [.Stdio, .Env, .Fs]` (zero `.Net`) · zero floats · zero FFI |
| **Official Ethereum Vectors** | **`61 / 61` official `ethereum/legacytests` VMTests PASSED** (exact gas, output, storage, balance, nonce, code, RLP-Keccak logs hash) |
| **Rust `revm` Parity** | **5 / 5** Cancun workloads match `revm v19.7.0` bit-for-bit on `tx_gas`, `exec_gas`, and 32-byte `out` |
| **Checks & Sanitizers** | `blood check --all-errors` · **`0` lint findings** · **35/35** workspace tests across default, `-O3` native, `--guard=underflow`, and `--asan` (plus 9/9 in [`blood-u256`](https://github.com/jackrdye/blood-u256)) |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (`6,765` random-bytecode gas/stack cases + `11,521` `STATICCALL` write-impossibility cases = **18,286** EVM fuzz cases) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **85.64%** core (**829 / 968** killed, **0 unviable**; **86.98%** / `1,022 / 1,175` including `blood-u256`; `evm.blood` 100%, `state.blood` 100%, `types.blood` 100%, `interpreter.blood` 93.15%) |
| **Binary & WASM Footprint** | Native CLI (`--release --opt 3 --lto full`): **423 KiB** · 0-import WASM (`--opt z --lto full`): **112.4 KiB** (`imports = []`) |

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

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md). Concrete failing bytecode / Ethereum state-test JSON reproducers are the highest-value contribution.

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
