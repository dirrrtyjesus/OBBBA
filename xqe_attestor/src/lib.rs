// file: src/lib.rs

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::AccountInfo, 
    entrypoint, 
    entrypoint::ProgramResult, 
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
    signature::Signature,
};

pub mod constants;
use constants::ACI_ORACLE_PUBKEY;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct XQEAttestation {
    pub time_coefficient: u64, // Scaled by 1,000,000
    pub genesis_intent: [u8; 32],
    pub agency_signature: [u8; 64],
}

// Program entrypoint
entrypoint!(process_instruction);

pub fn process_instruction(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("XQE Attestor Program: Processing instruction...");

    // Deserialize the instruction data into our attestation struct
    let attestation = XQEAttestation::try_from_slice(instruction_data)
        .map_err(|_| ProgramError::InvalidInstructionData)?;

    // --- SECURITY CRITICAL VERIFICATION ---
    
    // 1. Construct the exact message that the ACI Oracle signed.
    let mut message_to_verify = vec![];
    message_to_verify.extend_from_slice(&attestation.time_coefficient.to_le_bytes());
    message_to_verify.extend_from_slice(&attestation.genesis_intent);

    // 2. Verify the signature against the hardcoded ACI Oracle public key.
    let signature = Signature::new(&attestation.agency_signature);
    if signature.verify(&ACI_ORACLE_PUBKEY.to_bytes(), &message_to_verify).is_err() {
        msg!("Error: Invalid ACI signature. This attestation is not authentic.");
        return Err(ProgramError::InvalidInstructionData);
    }
    
    msg!("ACI Signature VERIFIED.");
    
    // --- MEMETIC BRIDGE LOGGING ---
    // The verified data is logged for off-chain indexers to parse.
    // This is how we inscribe meaning without expensive state storage.
    msg!("XQE-Attestation-V1: {{ \"tc\": {}, \"intent\": \"{:?}\" }}", 
        attestation.time_coefficient, 
        bs58::encode(attestation.genesis_intent).into_string()
    );

    Ok(())
}
