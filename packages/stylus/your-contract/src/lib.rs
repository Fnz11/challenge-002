#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]

#[macro_use]
extern crate alloc;

use alloc::vec::Vec;

use stylus_sdk::{
    alloy_primitives::{ Address, U256 },
    alloy_sol_types::sol,
    prelude::*,
};

// Define event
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
    pub fn transfer_batch(
        &mut self,
        token: Address,
        recipients: Vec<Address>,
        amounts: Vec<U256>
    ) -> Result<(), Vec<u8>> {
        if recipients.is_empty() {
            return Err(b"No recipients".to_vec());
        }
        if recipients.len() != amounts.len() {
            return Err(b"Length mismatch".to_vec());
        }
        if recipients.len() > 100 {
            return Err(b"Too many recipients".to_vec());
        }

        let mut total = U256::ZERO;
        let sender = self.vm().msg_sender();

        for (i, (&recipient, &amount)) in recipients.iter().zip(amounts.iter()).enumerate() {
            if recipient.is_zero() {
                return Err(format!("Zero address at {}", i).into());
            }
            if amount.is_zero() {
                return Err(format!("Zero amount at {}", i).into());
            }

            // ABI encode transferFrom(from, to, amount)
            let mut calldata = Vec::new();
            calldata.extend_from_slice(&[0x23, 0xb8, 0x72, 0xdd]); // transferFrom selector (correct one)
            // from address (sender) - padded to 32 bytes
            calldata.extend_from_slice(&[0u8; 12]);
            calldata.extend_from_slice(sender.as_slice());
            // to address (recipient) - padded to 32 bytes
            calldata.extend_from_slice(&[0u8; 12]);
            calldata.extend_from_slice(recipient.as_slice());
            // amount - 32 bytes
            calldata.extend_from_slice(&amount.to_be_bytes::<32>());

            // Make external call using direct method to avoid borrowing issues
            // We'll use unsafe raw call approach to make the transferFrom call
            let vm = self.vm();
            let mut return_size = 0usize;
            
            let call_result = unsafe {
                vm.call_contract(
                    token.as_ptr(),
                    calldata.as_ptr(),
                    calldata.len(),
                    core::ptr::null_mut(),
                    0u64,
                    &mut return_size,
                )
            };

            // Check if call succeeded
            if call_result != 0 {
                return Err(format!("Transfer to {} failed with code {}", recipient, call_result).into());
            }

            // If there's return data, check it indicates success
            if return_size > 0 {
                let mut return_data = vec![0u8; return_size];
                unsafe {
                    vm.call_contract(
                        token.as_ptr(),
                        calldata.as_ptr(),
                        calldata.len(),
                        return_data.as_mut_ptr(),
                        return_size as u64,
                        &mut return_size,
                    );
                }
                
                // Check return data indicates success (32 bytes with last byte = 1)
                if return_data.len() == 32 {
                    let success = return_data.iter().take(31).all(|&b| b == 0) && return_data[31] == 1;
                    if !success {
                        return Err(format!("Transfer to {} returned false", recipient).into());
                    }
                }
            }

            total += amount;
        }

        // Emit event using the proper log function
        log(self.vm(), BatchSent {
            sender,
            token,
            recipients,
            amounts,
            total,
        });

        Ok(())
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
