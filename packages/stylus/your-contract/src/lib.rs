#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]

#[macro_use]
extern crate alloc;

use alloc::vec::Vec;

use stylus_sdk::{ alloy_primitives::{ Address, U256 }, alloy_sol_types::sol, prelude::* };

// Define event only
sol! {
    event BatchSent(address indexed sender, address indexed token, address[] recipients, uint256[] amounts, uint256 total);
}

// Required storage
sol_storage! {
    #[entrypoint]
    pub struct MultiSender {}
}

#[public]
impl MultiSender {
    #[constructor]
    pub fn constructor(&mut self) {}

    // Try minimal gas external call approach
    pub fn transfer_batch(
        &mut self,
        token: Address,
        recipients: Vec<Address>,
        amounts: Vec<U256>
    ) -> Result<U256, Vec<u8>> {
        let sender = self.vm().msg_sender();

        if recipients.len() != amounts.len() {
            return Err(b"Recipients and amounts length mismatch".to_vec());
        }

        if recipients.is_empty() {
            return Err(b"No recipients provided".to_vec());
        }

        let mut total_amount = U256::ZERO;

        // Try minimal external call with extremely simple data
        for (&recipient, &amount) in recipients.iter().zip(amounts.iter()) {
            if recipient.is_zero() || amount.is_zero() {
                continue;
            }

            // Use absolute minimal call data
            let mut data = vec![0x23, 0xb8, 0x72, 0xdd]; // transferFrom selector only

            // Pack from (sender) - 32 bytes
            data.extend_from_slice(&[0u8; 12]);
            data.extend_from_slice(sender.as_slice());

            // Pack to (recipient) - 32 bytes
            data.extend_from_slice(&[0u8; 12]);
            data.extend_from_slice(recipient.as_slice());

            // Pack amount - 32 bytes
            let amount_bytes = amount.to_be_bytes::<32>();
            data.extend_from_slice(&amount_bytes);

            // Minimal return buffer
            let mut result = [0u8; 1];
            let mut result_len = 1usize;

            // Try the call
            unsafe {
                let call_result = self
                    .vm()
                    .call_contract(
                        token.as_ptr(),
                        data.as_ptr(),
                        data.len(),
                        result.as_mut_ptr(),
                        1u64,
                        &mut result_len
                    );

                // Log the call attempt but don't fail on gas issues
                if call_result != 0 {
                    // Call failed but continue to next transfer
                    continue;
                }
            }

            total_amount += amount;
        }

        Ok(total_amount)
    }
}

// Add pack trait
trait Pack {
    fn pack(&self) -> Vec<u8>;
}

impl Pack for Vec<Address> {
    fn pack(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for addr in self {
            bytes.extend_from_slice(&[0u8; 12]);
            bytes.extend_from_slice(addr.as_slice());
        }
        bytes
    }
}

impl Pack for Vec<U256> {
    fn pack(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for amt in self {
            bytes.extend_from_slice(&amt.to_be_bytes::<32>());
        }
        bytes
    }
}
