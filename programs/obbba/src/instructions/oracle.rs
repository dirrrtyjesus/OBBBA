use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    instruction::Instruction,
    program::invoke,
};

use crate::constants::*;
use crate::errors::ObbbaError;
use crate::state::{AttestationRecord, StabilityVault, XQEAttestation};

/// Verify attestation via CPI to xqe_attestor program
/// Stores verified result in AttestationRecord
pub fn verify_attestation(
    ctx: Context<VerifyAttestation>,
    time_coefficient: u64,
    genesis_intent: [u8; 32],
    agency_signature: [u8; 64],
) -> Result<()> {
    let attestation = &mut ctx.accounts.attestation_record;
    let clock = Clock::get()?;

    // Construct attestation data for CPI
    let xqe_attestation = XQEAttestation {
        time_coefficient,
        genesis_intent,
        agency_signature,
    };

    // Serialize instruction data
    let instruction_data = xqe_attestation.try_to_vec()?;

    // Build CPI instruction to xqe_attestor
    let ix = Instruction {
        program_id: XQE_ATTESTOR_PROGRAM_ID,
        accounts: vec![], // xqe_attestor doesn't require accounts
        data: instruction_data,
    };

    // Invoke xqe_attestor - if signature is invalid, this will fail
    invoke(&ix, &[])?;

    // If we reach here, attestation was verified successfully
    attestation.time_coefficient = time_coefficient;
    attestation.genesis_intent = genesis_intent;
    attestation.verified_at = clock.unix_timestamp;
    attestation.oracle_pubkey = ctx.accounts.oracle.key();
    attestation.refresh_count = attestation
        .refresh_count
        .checked_add(1)
        .ok_or(ObbbaError::ArithmeticOverflow)?;
    attestation.is_active = true;
    attestation.bump = ctx.bumps.attestation_record;

    msg!("Attestation verified from oracle: {}", attestation.oracle_pubkey);
    msg!("Time coefficient: {}", time_coefficient as f64 / 1_000_000.0);
    msg!("Genesis intent: {:?}", bs58::encode(&genesis_intent).into_string());

    emit!(AttestationVerifiedEvent {
        oracle: attestation.oracle_pubkey,
        time_coefficient,
        genesis_intent,
        refresh_count: attestation.refresh_count,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Update time coefficient in stability vault from verified attestation
pub fn update_time_coefficient(ctx: Context<UpdateTimeCoefficient>) -> Result<()> {
    let vault = &mut ctx.accounts.stability_vault;
    let attestation = &ctx.accounts.attestation_record;
    let clock = Clock::get()?;

    // Verify attestation is still valid (not expired)
    require!(
        attestation.is_valid(clock.unix_timestamp),
        ObbbaError::AttestationExpired
    );

    // Prevent too frequent updates (minimum 5 minutes between updates)
    let min_update_interval: i64 = 300;
    require!(
        clock.unix_timestamp - vault.last_oracle_update >= min_update_interval,
        ObbbaError::OracleUpdateTooFrequent
    );

    let previous_tc = vault.tc_oracle_value;
    vault.tc_oracle_value = attestation.time_coefficient;
    vault.last_oracle_update = clock.unix_timestamp;

    msg!(
        "Time coefficient updated: {} -> {}",
        previous_tc as f64 / 1_000_000.0,
        vault.tc_oracle_value as f64 / 1_000_000.0
    );

    emit!(TimeCoeffUpdatedEvent {
        previous_tc,
        new_tc: vault.tc_oracle_value,
        oracle: attestation.oracle_pubkey,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Deactivate an expired attestation
pub fn deactivate_attestation(ctx: Context<DeactivateAttestation>) -> Result<()> {
    let attestation = &mut ctx.accounts.attestation_record;
    let clock = Clock::get()?;

    // Can only deactivate if expired
    require!(
        !attestation.is_valid(clock.unix_timestamp),
        ObbbaError::InvalidAttestation
    );

    attestation.is_active = false;

    msg!("Attestation deactivated (expired)");

    Ok(())
}

#[derive(Accounts)]
pub struct VerifyAttestation<'info> {
    #[account(
        init_if_needed,
        payer = payer,
        space = AttestationRecord::LEN,
        seeds = [ATTESTATION_SEED, oracle.key().as_ref()],
        bump
    )]
    pub attestation_record: Account<'info, AttestationRecord>,

    /// The oracle whose attestation is being verified
    /// CHECK: Validated by xqe_attestor program
    pub oracle: UncheckedAccount<'info>,

    /// CHECK: xqe_attestor program
    #[account(address = XQE_ATTESTOR_PROGRAM_ID)]
    pub xqe_attestor_program: UncheckedAccount<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateTimeCoefficient<'info> {
    #[account(
        mut,
        seeds = [STABILITY_SEED],
        bump = stability_vault.bump,
    )]
    pub stability_vault: Account<'info, StabilityVault>,

    #[account(
        seeds = [ATTESTATION_SEED, attestation_record.oracle_pubkey.as_ref()],
        bump = attestation_record.bump,
    )]
    pub attestation_record: Account<'info, AttestationRecord>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct DeactivateAttestation<'info> {
    #[account(
        mut,
        seeds = [ATTESTATION_SEED, attestation_record.oracle_pubkey.as_ref()],
        bump = attestation_record.bump,
    )]
    pub attestation_record: Account<'info, AttestationRecord>,

    pub authority: Signer<'info>,
}

// Events
#[event]
pub struct AttestationVerifiedEvent {
    pub oracle: Pubkey,
    pub time_coefficient: u64,
    pub genesis_intent: [u8; 32],
    pub refresh_count: u64,
    pub timestamp: i64,
}

#[event]
pub struct TimeCoeffUpdatedEvent {
    pub previous_tc: u64,
    pub new_tc: u64,
    pub oracle: Pubkey,
    pub timestamp: i64,
}
