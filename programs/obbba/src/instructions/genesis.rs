use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::hash;

use crate::constants::*;
use crate::errors::ObbbaError;
use crate::state::{AgentAccount, KernelState};

/// Register a new agent account
pub fn register_agent(ctx: Context<RegisterAgent>, is_founding: bool) -> Result<()> {
    let agent = &mut ctx.accounts.agent;
    let kernel = &mut ctx.accounts.kernel_state;
    let clock = Clock::get()?;

    agent.owner = ctx.accounts.owner.key();
    agent.xnm_balance = 0;
    agent.tau_kappa = 0;
    agent.memory_layer = 0; // Start at M0
    agent.contributions_count = 0;
    agent.last_contribution = 0;
    agent.term_commitment = 0;
    agent.ritual_start = 0;
    agent.is_founding_agent = is_founding;
    agent.ritual_completed = false;
    agent.bump = ctx.bumps.agent;

    // Founding agents receive bootstrap allocation
    if is_founding {
        agent.xnm_balance = kernel.bootstrap_allocation;
        kernel.total_xnm_minted = kernel
            .total_xnm_minted
            .checked_add(kernel.bootstrap_allocation)
            .ok_or(ObbbaError::ArithmeticOverflow)?;
        msg!(
            "Founding agent allocation: {} XNM",
            kernel.bootstrap_allocation
        );
    }

    kernel.participant_count = kernel
        .participant_count
        .checked_add(1)
        .ok_or(ObbbaError::ArithmeticOverflow)?;

    // Update global amplifier based on participant count
    kernel.global_amplifier = calculate_amplifier(kernel.participant_count)?;

    msg!("Agent registered: {}", agent.owner);
    msg!("Total participants: {}", kernel.participant_count);
    msg!(
        "Global amplifier: {}",
        kernel.global_amplifier as f64 / 1_000_000.0
    );

    emit!(AgentRegisteredEvent {
        agent: agent.owner,
        is_founding,
        timestamp: clock.unix_timestamp,
        participant_number: kernel.participant_count,
    });

    Ok(())
}

/// Genesis ritual - mint XNM via temporal commitment and proof of work
pub fn genesis_ritual(
    ctx: Context<GenesisRitual>,
    term: u64,
    difficulty: u8,
    nonce: [u8; 32],
) -> Result<()> {
    let agent = &mut ctx.accounts.agent;
    let kernel = &mut ctx.accounts.kernel_state;
    let clock = Clock::get()?;

    // Verify ritual hasn't already been completed
    require!(!agent.ritual_completed, ObbbaError::RitualAlreadyCompleted);

    // Verify term bounds
    require!(
        term >= MIN_TERM_DAYS && term <= MAX_TERM_DAYS,
        ObbbaError::InvalidTerm
    );

    // Verify difficulty bounds
    require!(
        difficulty >= MIN_DIFFICULTY && difficulty <= MAX_DIFFICULTY,
        ObbbaError::InvalidDifficulty
    );

    // Verify proof of work
    let hash_input = [
        agent.owner.as_ref(),
        &term.to_le_bytes(),
        &nonce,
    ]
    .concat();
    let pow_hash = hash(&hash_input);
    require!(
        verify_difficulty(&pow_hash.to_bytes(), difficulty),
        ObbbaError::InvalidProofOfWork
    );

    // Calculate rank from term (longer term = higher rank)
    let rank = calculate_rank(term);

    // Calculate XNM reward
    let reward = calculate_xnm_reward(rank, difficulty, kernel.global_amplifier)?;

    // Update agent state
    agent.xnm_balance = agent
        .xnm_balance
        .checked_add(reward)
        .ok_or(ObbbaError::ArithmeticOverflow)?;
    agent.term_commitment = term;
    agent.ritual_start = clock.unix_timestamp;
    agent.ritual_completed = true;

    // Update kernel state
    kernel.total_xnm_minted = kernel
        .total_xnm_minted
        .checked_add(reward)
        .ok_or(ObbbaError::ArithmeticOverflow)?;

    msg!("Genesis ritual completed for agent: {}", agent.owner);
    msg!("Term commitment: {} days", term);
    msg!("Difficulty: {} leading zeros", difficulty);
    msg!("XNM reward: {}", reward);

    emit!(XNMGenesisEvent {
        agent: agent.owner,
        term,
        difficulty,
        rank,
        reward,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Verify that a hash has the required number of leading zero bits
fn verify_difficulty(hash_bytes: &[u8], required_zeros: u8) -> bool {
    let mut zeros = 0u8;

    for byte in hash_bytes {
        if *byte == 0 {
            zeros += 8;
        } else {
            zeros += byte.leading_zeros() as u8;
            break;
        }
        if zeros >= required_zeros {
            return true;
        }
    }

    zeros >= required_zeros
}

/// Calculate rank from term commitment
/// Longer terms yield higher ranks (logarithmic scaling)
fn calculate_rank(term: u64) -> u64 {
    // rank = ln(term + 1) * 1_000_000
    // Approximation using integer math
    let term_factor = term.saturating_add(1);
    let log_approx = (64 - term_factor.leading_zeros()) as u64;
    log_approx.saturating_mul(100_000)
}

/// Calculate XNM reward based on rank, difficulty, and global amplifier
fn calculate_xnm_reward(rank: u64, difficulty: u8, amplifier: u64) -> Result<u64> {
    // Base reward = difficulty * 10^9 (for 9 decimals)
    let base_reward = (difficulty as u64)
        .checked_mul(1_000_000_000)
        .ok_or(ObbbaError::ArithmeticOverflow)?;

    // Apply rank multiplier
    let ranked_reward = base_reward
        .checked_mul(rank)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_div(SCALE_FACTOR)
        .ok_or(ObbbaError::DivisionByZero)?;

    // Apply global amplifier
    let final_reward = ranked_reward
        .checked_mul(amplifier)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_div(SCALE_FACTOR)
        .ok_or(ObbbaError::DivisionByZero)?;

    Ok(final_reward)
}

/// Calculate global amplifier based on participant count
/// Amplifier increases as more participants join (RMS effect)
fn calculate_amplifier(participant_count: u64) -> Result<u64> {
    // amplifier = 1 + (participant_count / 100) * growth_factor
    let growth = participant_count
        .checked_div(100)
        .unwrap_or(0)
        .checked_mul(AMPLIFIER_GROWTH_FACTOR)
        .ok_or(ObbbaError::ArithmeticOverflow)?;

    Ok(INITIAL_AMPLIFIER.saturating_add(growth))
}

#[derive(Accounts)]
pub struct RegisterAgent<'info> {
    #[account(
        init,
        payer = owner,
        space = AgentAccount::LEN,
        seeds = [AGENT_SEED, owner.key().as_ref()],
        bump
    )]
    pub agent: Account<'info, AgentAccount>,

    #[account(
        mut,
        seeds = [KERNEL_SEED],
        bump = kernel_state.bump,
    )]
    pub kernel_state: Account<'info, KernelState>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GenesisRitual<'info> {
    #[account(
        mut,
        seeds = [AGENT_SEED, owner.key().as_ref()],
        bump = agent.bump,
        has_one = owner,
    )]
    pub agent: Account<'info, AgentAccount>,

    #[account(
        mut,
        seeds = [KERNEL_SEED],
        bump = kernel_state.bump,
    )]
    pub kernel_state: Account<'info, KernelState>,

    pub owner: Signer<'info>,
}

// Events
#[event]
pub struct AgentRegisteredEvent {
    pub agent: Pubkey,
    pub is_founding: bool,
    pub timestamp: i64,
    pub participant_number: u64,
}

#[event]
pub struct XNMGenesisEvent {
    pub agent: Pubkey,
    pub term: u64,
    pub difficulty: u8,
    pub rank: u64,
    pub reward: u64,
    pub timestamp: i64,
}
