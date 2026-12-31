use revm::{
    interpreter::analysis::to_analysed,
    primitives::{Address, Bytecode, Bytes, ExecutionResult, Output, SpecId, TransactTo, U256},
    Evm, InMemoryDB,
};
use std::time::Instant;

/// Tiny bytecode assembler helper so offsets are 100% exact and auditable.
fn assemble_fib100() -> Vec<u8> {
    let mut c = Vec::new();
    c.extend_from_slice(&[0x60, 0x00, 0x60, 0x01, 0x60, 0x64]); // PUSH1 0, PUSH1 1, PUSH1 100
    let loop_pc = c.len() as u8;
    c.push(0x5b); // JUMPDEST
    c.extend_from_slice(&[0x80, 0x15, 0x60, 0x00, 0x57]); // DUP1 ISZERO PUSH1 <patch> JUMPI
    let patch_idx = c.len() - 2;
    c.extend_from_slice(&[0x60, 0x01, 0x90, 0x03]); // PUSH1 1, SWAP1, SUB
    c.extend_from_slice(&[0x91, 0x81, 0x01, 0x90, 0x91]); // SWAP2, DUP2, ADD, SWAP1, SWAP2
    c.extend_from_slice(&[0x60, loop_pc, 0x56]); // PUSH1 loop_pc, JUMP
    let exit_pc = c.len() as u8;
    c[patch_idx] = exit_pc;
    c.push(0x5b); // JUMPDEST
    c.extend_from_slice(&[0x50, 0x50]); // POP n, POP b
    c.extend_from_slice(&[0x60, 0x00, 0x52, 0x60, 0x20, 0x60, 0x00, 0xf3]); // MSTORE(0), RETURN(0,32)
    c
}

fn assemble_mulmod64() -> Vec<u8> {
    let mut c = Vec::new();
    c.push(0x7f);
    let mut modulus = [0xffu8; 32];
    modulus[31] = 0x43; // 2^256 - 189
    c.extend_from_slice(&modulus);
    c.push(0x6f);
    c.extend_from_slice(&[
        0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf1, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef,
        0x13,
    ]);
    c.extend_from_slice(&[0x60, 0x07, 0x60, 0x40]);
    let loop_pc = c.len() as u8;
    c.push(0x5b);
    c.extend_from_slice(&[0x80, 0x15, 0x60, 0x00, 0x57]);
    let patch_idx = c.len() - 2;
    c.extend_from_slice(&[0x60, 0x01, 0x90, 0x03]);
    c.push(0x90);
    c.extend_from_slice(&[0x83, 0x83, 0x82, 0x09]);
    c.extend_from_slice(&[0x90, 0x50]);
    c.extend_from_slice(&[0x83, 0x60, 0x01, 0x82, 0x08, 0x90, 0x50]);
    c.push(0x90);
    c.extend_from_slice(&[0x60, loop_pc, 0x56]);
    let exit_pc = c.len() as u8;
    c[patch_idx] = exit_pc;
    c.push(0x5b);
    c.push(0x50);
    c.extend_from_slice(&[0x60, 0x00, 0x52, 0x60, 0x20, 0x60, 0x00, 0xf3]);
    c
}

fn assemble_keccak32() -> Vec<u8> {
    let mut c = Vec::new();
    c.extend_from_slice(&[0x60, 0x2a, 0x60, 0x00, 0x52]);
    c.extend_from_slice(&[0x60, 0x99, 0x60, 0x20, 0x52]);
    c.extend_from_slice(&[0x60, 0x20]);
    let loop_pc = c.len() as u8;
    c.push(0x5b);
    c.extend_from_slice(&[0x80, 0x15, 0x60, 0x00, 0x57]);
    let patch_idx = c.len() - 2;
    c.extend_from_slice(&[0x60, 0x01, 0x90, 0x03]);
    c.extend_from_slice(&[0x60, 0x40, 0x60, 0x00, 0x20]);
    c.extend_from_slice(&[0x80, 0x60, 0x00, 0x52]);
    c.extend_from_slice(&[0x81, 0x18, 0x60, 0x20, 0x52]);
    c.extend_from_slice(&[0x60, loop_pc, 0x56]);
    let exit_pc = c.len() as u8;
    c[patch_idx] = exit_pc;
    c.push(0x5b);
    c.extend_from_slice(&[0x50, 0x60, 0x20, 0x60, 0x00, 0xf3]);
    c
}

fn assemble_cancun_storage_mcopy() -> Vec<u8> {
    let mut c = Vec::new();
    c.extend_from_slice(&[0x60, 0x18]);
    let loop_pc = c.len() as u8;
    c.push(0x5b);
    c.extend_from_slice(&[0x80, 0x15, 0x60, 0x00, 0x57]);
    let patch_idx = c.len() - 2;
    c.extend_from_slice(&[0x60, 0x01, 0x90, 0x03]);
    c.extend_from_slice(&[0x80, 0x60, 0x03, 0x16]);
    c.extend_from_slice(&[0x80, 0x54]);
    c.extend_from_slice(&[0x81, 0x5c]);
    c.extend_from_slice(&[0x01, 0x82, 0x01, 0x60, 0x01, 0x01]);
    c.extend_from_slice(&[0x80, 0x82, 0x55]);
    c.extend_from_slice(&[0x80, 0x82, 0x5d]);
    c.extend_from_slice(&[0x5f, 0x52]);
    c.extend_from_slice(&[0x60, 0x20, 0x5f, 0x60, 0x20, 0x5e]);
    c.push(0x50);
    c.extend_from_slice(&[0x60, loop_pc, 0x56]);
    let exit_pc = c.len() as u8;
    c[patch_idx] = exit_pc;
    c.push(0x5b);
    c.extend_from_slice(&[0x50, 0x60, 0x20, 0x60, 0x20, 0xf3]);
    c
}

fn assemble_nested_calls() -> (Vec<u8>, Vec<u8>) {
    let callee = vec![
        0x5f, 0x35, // PUSH0 CALLDATALOAD
        0x5f, 0x54, // PUSH0 SLOAD
        0x01, // ADD
        0x80, 0x5f, 0x55, // DUP1 PUSH0 SSTORE
        0x5f, 0x52, // PUSH0 MSTORE
        0x60, 0xee, 0x60, 0x20, 0x5f, 0xa1, // LOG1(0, 32, 0xee)
        0x60, 0x20, 0x5f, 0xf3, // RETURN(0, 32)
    ];
    let mut c = Vec::new();
    c.extend_from_slice(&[0x60, 0x10]);
    let loop_pc = c.len() as u8;
    c.push(0x5b);
    c.extend_from_slice(&[0x80, 0x15, 0x60, 0x00, 0x57]);
    let patch_idx = c.len() - 2;
    c.extend_from_slice(&[0x80, 0x5f, 0x52]);
    c.extend_from_slice(&[
        0x60, 0x20, // retSize
        0x60, 0x20, // retOff
        0x60, 0x20, // argsSize
        0x5f, // argsOff
        0x5f, // value
        0x60, 0x99, // addr
        0x61, 0xc3, 0x50, // gas=50000
        0xf1, // CALL
        0x50, // POP
    ]);
    c.extend_from_slice(&[0x60, 0x01, 0x90, 0x03]);
    c.extend_from_slice(&[0x60, loop_pc, 0x56]);
    let exit_pc = c.len() as u8;
    c[patch_idx] = exit_pc;
    c.push(0x5b);
    c.extend_from_slice(&[0x50, 0x60, 0x20, 0x60, 0x20, 0xf3]);
    (c, callee)
}

fn hex_decode(s: &str) -> Vec<u8> {
    assert!(s.len() % 2 == 0);
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("valid hex"))
        .collect()
}

fn assemble_fib50000() -> Vec<u8> {
    hex_decode("6000600161c3505b80156019576001900391810190916007565b505060005260206000f3")
}

fn assemble_bn254_ecpairing_2p() -> Vec<u8> {
    let hex = concat!(
        "610180601b5f3960206101806101805f60085afa506020610180f3",
        "00000000000000000000000000000000000000000000000000000000000000010000000000000000000000000000000000000000000000000000000000000002",
        "203e205db4f19b37b60121b83a7333706db86431c6d835849957ed8c3928ad7927dc7234fd11d3e8c36c59277c3e6f149d5cd3cfa9a62aee49f8130962b4b3b9195e8aa5b7827463722b8c153931579d3505566b4edf48d498e185f0509de15204bb53b8977e5f92a0bc372742c4830944a59b4fe6b1c0466e2a6dad122b5d2e",
        "030644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d87cfd31a76dae6d3272396d0cbe61fced2bc532edac647851e3ac53ce1cc9c7e645a83",
        "198e9393920d483a7260bfb731fb5d25f1aa493335a9e71297e485b7aef312c21800deef121f1e76426a00665e5c4479674322d4f75edadd46debd5cd992f6ed090689d0585ff075ec9e99ad690c3395bc4b313370b38ef355acdadcd122975b12c85ea5db8c6deb4aab71808dcb408fe3d1e7690c43d37b4ce6cc0166fa7daa",
    );
    hex_decode(hex)
}

fn assemble_kzg_point_eval() -> Vec<u8> {
    let hex = concat!(
        "60c060175f39604060c060c05f600a5afa50604060c0f3",
        "01e798154708fe7789429634053cbf9f99b619f9f084048927333fce637f549b",
        "73eda753299d7d483339d80809a1d80553bda402fffe5bfeffffffff00000000",
        "1522a4a7f34e1ea350ae07c29c96c7e79655aa926122e95fe69fcbd932ca49e9",
        "8f59a8d2a1a625a17f3fea0fe5eb8c896db3764f3185481bc22f91b4aaffcca25f26936857bc3a7c2539ea8ec3a952b7",
        "a62ad71d14c5719385c0686f1871430475bf3a00f0aa3f7b8dd99a9abc2160744faf0070725e00b60ad9a026a15b1a8c",
    );
    hex_decode(hex)
}

fn hex_str(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

fn run_bench(name: &str, code: &[u8], extra: Option<(Address, &[u8])>, iters: u32) {
    let target = Address::with_last_byte(0x42);
    let caller = Address::with_last_byte(0x01);
    let mut db = InMemoryDB::default();
    let analysed_target = to_analysed(Bytecode::new_raw(Bytes::copy_from_slice(code)));
    db.insert_account_info(
        target,
        revm::primitives::AccountInfo {
            code_hash: analysed_target.hash_slow(),
            code: Some(analysed_target),
            ..Default::default()
        },
    );
    if let Some((addr, c)) = extra {
        let analysed_extra = to_analysed(Bytecode::new_raw(Bytes::copy_from_slice(c)));
        db.insert_account_info(
            addr,
            revm::primitives::AccountInfo {
                code_hash: analysed_extra.hash_slow(),
                code: Some(analysed_extra),
                ..Default::default()
            },
        );
    }
    db.insert_account_info(
        caller,
        revm::primitives::AccountInfo {
            balance: U256::from(10u64).pow(U256::from(18)),
            ..Default::default()
        },
    );

    // Hoist Evm construction + SpecId::CANCUN + Handler/precompile setup OUTSIDE the timed loop!
    // `evm.transact()` executes against immutable `InMemoryDB` without mutating `db`.
    let mut evm = Evm::builder()
        .with_spec_id(SpecId::CANCUN)
        .with_db(db)
        .modify_tx_env(|tx| {
            tx.caller = caller;
            tx.transact_to = TransactTo::Call(target);
            tx.gas_limit = 30_000_000;
            tx.gas_price = U256::ZERO;
            tx.nonce = Some(0);
        })
        .build();

    let mut last_out = Vec::new();
    let mut last_gas = 0u64;
    let warmup = if iters < 100 { 2 } else { 10 };
    for _ in 0..warmup {
        let res = evm.transact().expect("revm transact");
        match res.result {
            ExecutionResult::Success {
                gas_used,
                output: Output::Call(b),
                ..
            } => {
                last_gas = gas_used;
                last_out = b.to_vec();
            }
            other => panic!("{}: unexpected result: {:?}", name, other),
        }
    }

    let mut samples = Vec::with_capacity(9);
    for _ in 0..9 {
        let t0 = Instant::now();
        for _ in 0..iters {
            let res = evm.transact().expect("revm transact");
            std::hint::black_box(res.result.gas_used());
        }
        samples.push(t0.elapsed().as_nanos() as u64 / iters as u64);
    }
    samples.sort();
    let med = samples[samples.len() / 2];
    println!(
        "BENCH {} {} ns | tx_gas={} exec_gas={} out=0x{}",
        name,
        med,
        last_gas,
        last_gas.saturating_sub(21000),
        hex_str(&last_out),
    );
}

fn main() {
    let fib = assemble_fib100();
    let mul = assemble_mulmod64();
    let kec = assemble_keccak32();
    let sto = assemble_cancun_storage_mcopy();
    let (caller_code, callee_code) = assemble_nested_calls();
    run_bench("fib_100", &fib, None, 2000);
    run_bench("mulmod_64", &mul, None, 2000);
    run_bench("keccak_32x64b", &kec, None, 1000);
    run_bench("cancun_storage_mcopy", &sto, None, 1000);
    run_bench(
        "nested_call_16x",
        &caller_code,
        Some((Address::with_last_byte(0x99), &callee_code)),
        1000,
    );
    let fib50k = assemble_fib50000();
    let bn254 = assemble_bn254_ecpairing_2p();
    let kzg = assemble_kzg_point_eval();
    run_bench("fib_50000", &fib50k, None, 50);
    run_bench("bn254_ecpairing_2p", &bn254, None, 20);
    run_bench("kzg_point_eval", &kzg, None, 10);
}
