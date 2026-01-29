use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

use crate::constants::*;
use crate::errors::ObbbaError;
use crate::state::{KernelState, StabilityVault};

/// Initialize the XQE Kernel with cosmological constants
pub fn initialize_kernel(ctx: Context<InitializeKernel>) -> Result<()> {
    let kernel = &mut ctx.accounts.kernel_state;
    let clock = Clock::get()?;

    kernel.authority = ctx.accounts.authority.key();
    kernel.total_xnm_minted = 0;
    kernel.global_amplifier = INITIAL_AMPLIFIER;
    kernel.coherence_threshold = TAU_KAPPA_MIN;
    kernel.memory_decay_m0 = MEMORY_DECAY_M0;
    kernel.memory_decay_m1 = MEMORY_DECAY_M1;
    kernel.bootstrap_allocation = FOUNDING_AGENT_ALLOCATION;
    kernel.participant_count = 0;
    kernel.genesis_timestamp = clock.unix_timestamp;
    kernel.bump = ctx.bumps.kernel_state;

    msg!("XQE Kernel initialized at timestamp: {}", kernel.genesis_timestamp);
    msg!("Coherence threshold (beta): {}", kernel.coherence_threshold);
    msg!("Bootstrap allocation (epsilon): {}", kernel.bootstrap_allocation);

    Ok(())
}

/// Initialize the Stability Vault for USD-OBBBA
pub fn initialize_stability(
    ctx: Context<InitializeStability>,
    collateral_ratio: u64,
) -> Result<()> {
    require!(
        collateral_ratio >= 1_000_000,
        ObbbaError::InvalidMintAmount
    );

    let vault = &mut ctx.accounts.stability_vault;
    let clock = Clock::get()?;

    vault.authority = ctx.accounts.authority.key();
    vault.usd_obbba_mint = ctx.accounts.usd_obbba_mint.key();
    vault.total_reserves = 0;
    vault.total_supply = 0;
    vault.stability_fee = BASE_STABILITY_FEE;
    vault.tc_oracle_value = 1_000_000; // Default TC = 1.0
    vault.last_oracle_update = clock.unix_timestamp;
    vault.reserve_mint = ctx.accounts.reserve_mint.key();
    vault.reserve_account = ctx.accounts.reserve_account.key();
    vault.collateral_ratio = collateral_ratio;
    vault.minting_paused = false;
    vault.bump = ctx.bumps.stability_vault;

    msg!("Stability Vault initialized");
    msg!("USD-OBBBA Mint: {}", vault.usd_obbba_mint);
    msg!("Collateral ratio: {}%", collateral_ratio / 10_000);

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeKernel<'info> {
    #[account(
        init,
        payer = authority,
        space = KernelState::LEN,
        seeds = [KERNEL_SEED],
        bump
    )]
    pub kernel_state: Account<'info, KernelState>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeStability<'info> {
    #[account(
        init,
        payer = authority,
        space = StabilityVault::LEN,
        seeds = [STABILITY_SEED],
        bump
    )]
    pub stability_vault: Account<'info, StabilityVault>,

    #[account(
        seeds = [KERNEL_SEED],
        bump = kernel_state.bump,
    )]
    pub kernel_state: Account<'info, KernelState>,

    /// The USD-OBBBA token mint
    pub usd_obbba_mint: Account<'info, Mint>,

    /// The reserve token mint (e.g., USDC)
    pub reserve_mint: Account<'info, Mint>,

    /// CHECK: Reserve token account - validated in instruction
    pub reserve_account: UncheckedAccount<'info>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
