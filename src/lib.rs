use borsh::{BorshDeserialize, BorshSerialize};
mod instructions;
use instructions::CounterInstructions;
use solana_program::account_info::{AccountInfo, next_account_info};
use solana_program::entrypoint;
use solana_program::entrypoint::ProgramResult;
use solana_program::msg;
use solana_program::program_error::ProgramError;
use solana_program::pubkey::Pubkey;

#[derive(Debug, BorshSerialize, BorshDeserialize)]
pub struct CounterAccount {
    pub counter: u32,
}

entrypoint!(process_instruction);

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instructions_data: &[u8],
) -> ProgramResult {
    msg!("Counter program entry point");

    let instruction: CounterInstructions = CounterInstructions::unpack(instructions_data)?;

    let accounts_iter = &mut accounts.iter();
    let account = next_account_info(accounts_iter)?;

    let mut counter_account = CounterAccount::try_from_slice(&account.data.borrow())?;

    match instruction {
        CounterInstructions::Increment(increment_by) => {
            counter_account.counter += increment_by;
        }
        CounterInstructions::Decrement(decrement_by) => {
            if counter_account.counter >= decrement_by {
                counter_account.counter -= decrement_by;
            } else {
                return Err(ProgramError::InvalidInstructionData);
            }
        }
        CounterInstructions::Reset => {
            counter_account.counter = 0;
        }
        CounterInstructions::Update(args) => {
            counter_account.counter = args.value;
        }
    }

    counter_account.serialize(&mut &mut account.data.borrow_mut()[..])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_program::{clock::Epoch, pubkey::Pubkey};
    use std::mem;

    #[test]
    fn test_counter() {
        let program_id = Pubkey::default();
        let key = Pubkey::default();
        let mut lamports = 0;
        let mut data = vec![0; mem::size_of::<u32>()];
        let owner = Pubkey::default();

        let account = AccountInfo::new(
            &key,
            false,
            true,
            &mut lamports,
            &mut data,
            &owner,
            false,
            Epoch::default(),
        );

        let accounts = vec![account];

        // Test Increment by 5
        let mut increment_instruction_data: Vec<u8> = vec![0];
        increment_instruction_data.extend_from_slice(&5u32.to_le_bytes());

        process_instruction(&program_id, &accounts, &increment_instruction_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            5
        );

        // Test Increment by 3 more
        let mut increment_instruction_data2: Vec<u8> = vec![0];
        increment_instruction_data2.extend_from_slice(&3u32.to_le_bytes());

        process_instruction(&program_id, &accounts, &increment_instruction_data2).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            8
        );

        // Test Decrement by 2
        let mut decrement_instruction_data: Vec<u8> = vec![1];
        decrement_instruction_data.extend_from_slice(&2u32.to_le_bytes());

        process_instruction(&program_id, &accounts, &decrement_instruction_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            6
        );

        // Test Update to 33
        let mut update_instruction_data: Vec<u8> = vec![2];
        let update_value = 33u32;
        update_instruction_data.extend_from_slice(&update_value.to_le_bytes());

        process_instruction(&program_id, &accounts, &update_instruction_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            33
        );

        // Test Reset
        let reset_instruction_data: Vec<u8> = vec![3];

        process_instruction(&program_id, &accounts, &reset_instruction_data).unwrap();
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            0
        );

        // Test underflow protection - try to decrement by 5 when counter is 0
        let mut underflow_decrement_data: Vec<u8> = vec![1];
        underflow_decrement_data.extend_from_slice(&5u32.to_le_bytes());

        let result = process_instruction(&program_id, &accounts, &underflow_decrement_data);
        assert!(result.is_err());

        // Counter should still be 0
        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow())
                .unwrap()
                .counter,
            0
        );
    }
}
