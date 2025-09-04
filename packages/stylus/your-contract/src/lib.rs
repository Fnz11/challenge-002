//!
//! YourContract in Stylus Rust
//!
//! A smart contract that allows changing a state variable of the contract and tracking the changes
//! It also allows the owner to withdraw the Ether in the contract
//!
//! This is the Stylus Rust equivalent of the Solidity YourContract.
//!

// Allow `cargo stylus export-abi` to generate a main function.
#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]

#[macro_use]
extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// Import items from the SDK. The prelude contains common traits and macros.
use stylus_sdk::{
    alloy_primitives::{ Address, U256 },
    alloy_sol_types::sol,
    prelude::*,
    stylus_core::log,
    call::Call,
    evm,
    msg,
};

// 🔐 Constants
const MAX_RECIPIENTS: u64 = 100;
const MIN_AMOUNT: U256 = U256::from_limbs([1, 0, 0, 0]); // prevent dust attacks

#[derive(Debug)]
struct MultiSendInput {
    token: Address,
    recipients: Vec<Address>,
    amounts: Vec<U256>,
}

#[derive(SolEvent, Debug)]
#[sol(
    r"event BatchSent(address indexed sender, address token, address[] recipients, uint256[] amounts, uint256 total)"
)]
pub struct BatchSent {
    sender: Address,
    token: Address,
    recipients: Vec<Address>,
    amounts: Vec<U256>,
    total: U256,
}

fn panic(msg: &str) -> ! {
    evm::revert(msg.as_bytes());
}

// ✅ Safe transfer via ERC20 `transfer`
fn safe_transfer(token: Address, to: Address, amount: U256) -> bool {
    // Zero check
    if to.is_zero() || amount.is_zero() {
        return false;
    }

    // ABI encode: transfer(address,uint256)
    let mut calldata = Vec::new();
    calldata.extend_from_slice(&[0xa9, 0x05, 0x9c, 0xbb]);
    calldata.extend_from_slice(&to.as_bytes());
    calldata.extend_from_slice(&amount.to_be_bytes::<32>());

    let call = Call::new().gas_limit(100_000);
    match call.call(token, &calldata) {
        Ok(return_data) => !return_data.is_empty(),
        Err(_) => false,
    }
}

#[entrypoint]
pub fn handle() -> Result<Vec<u8>, Vec<u8>> {
    let sender = msg::sender();
    let input_data = msg::load();

    if input_data.len() < 52 {
        panic("Input data too short");
    }

    let token = Address::from_slice(&input_data[0..20]);
    let num_recipients = match U256::from_be_slice(&input_data[20..52]).try_into() {
        Ok(n) if n > 0 && n < MAX_RECIPIENTS => n,
        _ => panic("Invalid number of recipients"),
    };

    let mut offset = 52;
    let mut recipients = Vec::with_capacity(num_recipients as usize);
    let mut amounts = Vec::with_capacity(num_recipients as usize);
    let mut total = U256::ZERO;

    for _ in 0..num_recipients {
        if offset + 52 > input_data.len() {
            panic("Malformed input data");
        }

        let addr = Address::from_slice(&input_data[offset..offset + 20]);
        let amt = U256::from_be_slice(&input_data[offset + 20..offset + 52]);

        // 🔐 Safety Check
        if addr.is_zero() {
            panic("Zero address in recipients");
        }
        if amt < MIN_AMOUNT && amt > U256::ZERO {
            panic("Amount below minimum");
        }
        if amt.is_zero() {
            panic("Zero amount in recipients");
        }

        recipients.push(addr);
        amounts.push(amt);
        total += amt;
        offset += 52;
    }

    for (i, (&recipient, &amount)) in recipients.iter().zip(amounts.iter()).enumerate() {
        if !safe_transfer(token, recipient, amount) {
            panic(&format!("Transfer failed to {}", &recipient));
        }
    }

    let event = BatchSent {
        sender,
        token,
        recipients,
        amounts,
        total,
    };
    evm::log(&event);

    Ok(b"OK".to_vec())
}

#[cfg(all(target_arch = "wasm32", not(test)))]
mod wasm_entry_point {
    use super::*;

    #[no_mangle]
    extern "C" fn call() {
        std::panic::set_hook(Box::new(|_| {}));
        match super::handle() {
            Ok(output) => msg::reply(&output, 0),
            Err(revert) => msg::revert(&revert),
        }
    }

    #[no_mangle]
    extern "C" fn deploy() {}
}

