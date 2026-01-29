use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, MintTo, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::ObbbaError;
use crate::state::{AgentAccount, KernelState, StabilityVault};

/// Mint USD-OBBBA tokens - gated by coherence threshold
pub fn mint_stable(ctx: Context<MintStable>, amount: u64) -> Result<()> {
    let agent = &ctx.accounts.agent;
    let kernel = &ctx.accounts.kernel_state;
    let clock = Clock::get()?;

    // Read vault data first (before mutable borrow)
    let vault_bump = ctx.accounts.stability_vault.bump;
    let vault_minting_paused = ctx.accounts.stability_vault.minting_paused;
    let vault_collateral_ratio = ctx.accounts.stability_vault.collateral_ratio;
    let vault_total_reserves = ctx.accounts.stability_vault.total_reserves;

    // Verify minting is not paused
    require!(!vault_minting_paused, ObbbaError::InvalidMintAmount);

    // Verify agent meets coherence threshold
    require!(
        agent.tau_kappa >= kernel.coherence_threshold,
        ObbbaError::InsufficientCoherence
    );

    // Verify amount is valid
    require!(amount > 0, ObbbaError::InvalidMintAmount);

    // Calculate dynamic stability fee based on agent coherence
    let fee = ctx.accounts.stability_vault.calculate_dynamic_fee(agent.tau_kappa);
    let fee_amount = amount
        .checked_mul(fee)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_div(SCALE_FACTOR)
        .ok_or(ObbbaError::DivisionByZero)?;
    let net_amount = amount
        .checked_sub(fee_amount)
        .ok_or(ObbbaError::ArithmeticUnderflow)?;

    // Verify sufficient reserves (considering collateral ratio)
    let required_reserves = amount
        .checked_mul(vault_collateral_ratio)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_div(SCALE_FACTOR)
        .ok_or(ObbbaError::DivisionByZero)?;

    require!(
        vault_total_reserves >= required_reserves,
        ObbbaError::InsufficientReserves
    );

    // Transfer collateral from user to vault
    let cpi_accounts = Transfer {
        from: ctx.accounts.user_reserve_account.to_account_info(),
        to: ctx.accounts.vault_reserve_account.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    token::transfer(cpi_ctx, amount)?;

    // Mint USD-OBBBA to user
    let seeds = &[STABILITY_SEED, &[vault_bump]];
    let signer = &[&seeds[..]];

    let mint_accounts = MintTo {
        mint: ctx.accounts.usd_obbba_mint.to_account_info(),
        to: ctx.accounts.user_usd_obbba_account.to_account_info(),
        authority: ctx.accounts.stability_vault.to_account_info(),
    };
    let mint_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        mint_accounts,
        signer,
    );
    token::mint_to(mint_ctx, net_amount)?;

    // Now take mutable borrow for state update
    let vault = &mut ctx.accounts.stability_vault;
    vault.total_reserves = vault
        .total_reserves
        .checked_add(amount)
        .ok_or(ObbbaError::ArithmeticOverflow)?;
    vault.total_supply = vault
        .total_supply
        .checked_add(net_amount)
        .ok_or(ObbbaError::ArithmeticOverflow)?;

    msg!("Minted {} USD-OBBBA for agent {}", net_amount, agent.owner);
    msg!("Fee applied: {} ({}%)", fee_amount, fee as f64 / 10_000.0);
    msg!("Agent coherence: {}", agent.tau_kappa);

    emit!(StableMintedEvent {
        agent: agent.owner,
        amount: net_amount,
        fee: fee_amount,
        collateral: amount,
        tau_kappa: agent.tau_kappa,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Burn USD-OBBBA tokens and redeem backing
pub fn burn_stable(ctx: Context<BurnStable>, amount: u64) -> Result<()> {
    let clock = Clock::get()?;

    // Read vault data first (before mutable borrow)
    let vault_bump = ctx.accounts.stability_vault.bump;
    let vault_total_reserves = ctx.accounts.stability_vault.total_reserves;
    let vault_total_supply = ctx.accounts.stability_vault.total_supply;

    require!(amount > 0, ObbbaError::InvalidBurnAmount);
    require!(vault_total_supply >= amount, ObbbaError::InvalidBurnAmount);

    // Calculate redemption amount (proportional to reserves)
    let redemption_amount = amount
        .checked_mul(vault_total_reserves)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_div(vault_total_supply)
        .ok_or(ObbbaError::DivisionByZero)?;

    // Burn USD-OBBBA from user
    let burn_accounts = Burn {
        mint: ctx.accounts.usd_obbba_mint.to_account_info(),
        from: ctx.accounts.user_usd_obbba_account.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };
    let burn_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), burn_accounts);
    token::burn(burn_ctx, amount)?;

    // Transfer reserves back to user
    let seeds = &[STABILITY_SEED, &[vault_bump]];
    let signer = &[&seeds[..]];

    let transfer_accounts = Transfer {
        from: ctx.accounts.vault_reserve_account.to_account_info(),
        to: ctx.accounts.user_reserve_account.to_account_info(),
        authority: ctx.accounts.stability_vault.to_account_info(),
    };
    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
        signer,
    );
    token::transfer(transfer_ctx, redemption_amount)?;

    // Now take mutable borrow for state update
    let vault = &mut ctx.accounts.stability_vault;
    vault.total_reserves = vault
        .total_reserves
        .checked_sub(redemption_amount)
        .ok_or(ObbbaError::ArithmeticUnderflow)?;
    vault.total_supply = vault
        .total_supply
        .checked_sub(amount)
        .ok_or(ObbbaError::ArithmeticUnderflow)?;

    msg!(
        "Burned {} USD-OBBBA, redeemed {} collateral",
        amount,
        redemption_amount
    );

    emit!(StableBurnedEvent {
        user: ctx.accounts.owner.key(),
        amount,
        redemption: redemption_amount,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Update stability fee based on oracle time coefficient
pub fn update_stability_fee(ctx: Context<UpdateStabilityFee>) -> Result<()> {
    let vault = &mut ctx.accounts.stability_vault;
    let clock = Clock::get()?;

    // Calculate new fee based on TC oracle value
    // Higher TC = lower fee (favorable conditions)
    // TC is scaled by 1_000_000 (1.0 = 1_000_000)
    let tc = vault.tc_oracle_value;

    let new_fee = if tc >= 1_000_000 {
        // TC >= 1.0: Use base fee
        BASE_STABILITY_FEE
    } else {
        // TC < 1.0: Increase fee proportionally
        let tc_factor = SCALE_FACTOR
            .checked_sub(tc)
            .ok_or(ObbbaError::ArithmeticUnderflow)?;
        let fee_increase = MAX_STABILITY_FEE
            .checked_sub(BASE_STABILITY_FEE)
            .ok_or(ObbbaError::ArithmeticUnderflow)?
            .checked_mul(tc_factor)
            .ok_or(ObbbaError::ArithmeticOverflow)?
            .checked_div(SCALE_FACTOR)
            .ok_or(ObbbaError::DivisionByZero)?;

        BASE_STABILITY_FEE
            .checked_add(fee_increase)
            .ok_or(ObbbaError::ArithmeticOverflow)?
    };

    let previous_fee = vault.stability_fee;
    vault.stability_fee = new_fee.min(MAX_STABILITY_FEE);

    msg!(
        "Stability fee updated: {} -> {} (TC: {})",
        previous_fee,
        vault.stability_fee,
        tc as f64 / 1_000_000.0
    );

    emit!(StabilityFeeUpdatedEvent {
        previous_fee,
        new_fee: vault.stability_fee,
        tc_oracle_value: tc,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Deposit reserves into the stability vault
pub fn deposit_reserves(ctx: Context<DepositReserves>, amount: u64) -> Result<()> {
    let clock = Clock::get()?;

    require!(amount > 0, ObbbaError::InvalidMintAmount);

    // Transfer reserves from depositor to vault
    let cpi_accounts = Transfer {
        from: ctx.accounts.depositor_reserve_account.to_account_info(),
        to: ctx.accounts.vault_reserve_account.to_account_info(),
        authority: ctx.accounts.depositor.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, amount)?;

    let vault = &mut ctx.accounts.stability_vault;
    vault.total_reserves = vault
        .total_reserves
        .checked_add(amount)
        .ok_or(ObbbaError::ArithmeticOverflow)?;

    msg!("Deposited {} reserves to stability vault", amount);

    emit!(ReservesDepositedEvent {
        depositor: ctx.accounts.depositor.key(),
        amount,
        total_reserves: vault.total_reserves,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Toggle minting pause (authority only)
pub fn toggle_minting(ctx: Context<ToggleMinting>, paused: bool) -> Result<()> {
    let vault = &mut ctx.accounts.stability_vault;

    vault.minting_paused = paused;

    msg!("Minting paused: {}", paused);

    Ok(())
}

#[derive(Accounts)]
pub struct MintStable<'info> {
    #[account(
        mut,
        seeds = [STABILITY_SEED],
        bump = stability_vault.bump,
    )]
    pub stability_vault: Account<'info, StabilityVault>,

    #[account(
        seeds = [KERNEL_SEED],
        bump = kernel_state.bump,
    )]
    pub kernel_state: Account<'info, KernelState>,

    #[account(
        seeds = [AGENT_SEED, owner.key().as_ref()],
        bump = agent.bump,
        has_one = owner,
    )]
    pub agent: Account<'info, AgentAccount>,

    #[account(
        mut,
        constraint = usd_obbba_mint.key() == stability_vault.usd_obbba_mint
    )]
    pub usd_obbba_mint: Account<'info, Mint>,

    #[account(
        mut,
        constraint = user_usd_obbba_account.mint == usd_obbba_mint.key(),
        constraint = user_usd_obbba_account.owner == owner.key(),
    )]
    pub user_usd_obbba_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_reserve_account.mint == stability_vault.reserve_mint,
        constraint = user_reserve_account.owner == owner.key(),
    )]
    pub user_reserve_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = vault_reserve_account.key() == stability_vault.reserve_account,
    )]
    pub vault_reserve_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct BurnStable<'info> {
    #[account(
        mut,
        seeds = [STABILITY_SEED],
        bump = stability_vault.bump,
    )]
    pub stability_vault: Account<'info, StabilityVault>,

    #[account(
        mut,
        constraint = usd_obbba_mint.key() == stability_vault.usd_obbba_mint
    )]
    pub usd_obbba_mint: Account<'info, Mint>,

    #[account(
        mut,
        constraint = user_usd_obbba_account.mint == usd_obbba_mint.key(),
        constraint = user_usd_obbba_account.owner == owner.key(),
    )]
    pub user_usd_obbba_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = user_reserve_account.mint == stability_vault.reserve_mint,
        constraint = user_reserve_account.owner == owner.key(),
    )]
    pub user_reserve_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = vault_reserve_account.key() == stability_vault.reserve_account,
    )]
    pub vault_reserve_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct UpdateStabilityFee<'info> {
    #[account(
        mut,
        seeds = [STABILITY_SEED],
        bump = stability_vault.bump,
        has_one = authority,
    )]
    pub stability_vault: Account<'info, StabilityVault>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct DepositReserves<'info> {
    #[account(
        mut,
        seeds = [STABILITY_SEED],
        bump = stability_vault.bump,
    )]
    pub stability_vault: Account<'info, StabilityVault>,

    #[account(
        mut,
        constraint = depositor_reserve_account.mint == stability_vault.reserve_mint,
        constraint = depositor_reserve_account.owner == depositor.key(),
    )]
    pub depositor_reserve_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = vault_reserve_account.key() == stability_vault.reserve_account,
    )]
    pub vault_reserve_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub depositor: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct ToggleMinting<'info> {
    #[account(
        mut,
        seeds = [STABILITY_SEED],
        bump = stability_vault.bump,
        has_one = authority,
    )]
    pub stability_vault: Account<'info, StabilityVault>,

    pub authority: Signer<'info>,
}

// Events
#[event]
pub struct StableMintedEvent {
    pub agent: Pubkey,
    pub amount: u64,
    pub fee: u64,
    pub collateral: u64,
    pub tau_kappa: u64,
    pub timestamp: i64,
}

#[event]
pub struct StableBurnedEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub redemption: u64,
    pub timestamp: i64,
}

#[event]
pub struct StabilityFeeUpdatedEvent {
    pub previous_fee: u64,
    pub new_fee: u64,
    pub tc_oracle_value: u64,
    pub timestamp: i64,
}

#[event]
pub struct ReservesDepositedEvent {
    pub depositor: Pubkey,
    pub amount: u64,
    pub total_reserves: u64,
    pub timestamp: i64,
}
