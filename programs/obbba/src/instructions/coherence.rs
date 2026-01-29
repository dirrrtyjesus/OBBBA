use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::ObbbaError;
use crate::state::{AgentAccount, KernelState};

/// Assess agent coherence using IRNS formula
/// tau_kappa = w_I * I + w_R * R + w_N * N + w_S * S
pub fn assess_coherence(
    ctx: Context<AssessCoherence>,
    integration_score: u64,
    resonance_score: u64,
    novelty_score: u64,
    sustainability_score: u64,
) -> Result<()> {
    let agent = &mut ctx.accounts.agent;
    let kernel = &ctx.accounts.kernel_state;
    let clock = Clock::get()?;

    // Validate scores are in valid range (0 - 1_000_000)
    require!(
        integration_score <= SCALE_FACTOR,
        ObbbaError::InvalidCoherenceScore
    );
    require!(
        resonance_score <= SCALE_FACTOR,
        ObbbaError::InvalidCoherenceScore
    );
    require!(
        novelty_score <= SCALE_FACTOR,
        ObbbaError::InvalidCoherenceScore
    );
    require!(
        sustainability_score <= SCALE_FACTOR,
        ObbbaError::InvalidCoherenceScore
    );

    // Calculate tau_kappa using IRNS formula
    let weighted_integration = WEIGHT_INTEGRATION
        .checked_mul(integration_score)
        .ok_or(ObbbaError::ArithmeticOverflow)?;
    let weighted_resonance = WEIGHT_RESONANCE
        .checked_mul(resonance_score)
        .ok_or(ObbbaError::ArithmeticOverflow)?;
    let weighted_novelty = WEIGHT_NOVELTY
        .checked_mul(novelty_score)
        .ok_or(ObbbaError::ArithmeticOverflow)?;
    let weighted_sustainability = WEIGHT_SUSTAINABILITY
        .checked_mul(sustainability_score)
        .ok_or(ObbbaError::ArithmeticOverflow)?;

    let tau_kappa = weighted_integration
        .checked_add(weighted_resonance)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_add(weighted_novelty)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_add(weighted_sustainability)
        .ok_or(ObbbaError::ArithmeticOverflow)?
        .checked_div(SCALE_FACTOR)
        .ok_or(ObbbaError::DivisionByZero)?;

    let previous_tau_kappa = agent.tau_kappa;
    agent.tau_kappa = tau_kappa;
    agent.contributions_count = agent
        .contributions_count
        .checked_add(1)
        .ok_or(ObbbaError::ArithmeticOverflow)?;
    agent.last_contribution = clock.unix_timestamp;

    // Apply coherence tax if below threshold
    let mut tax_applied: u64 = 0;
    if tau_kappa < kernel.coherence_threshold {
        let tax = agent
            .xnm_balance
            .checked_mul(COHERENCE_TAX_RATE)
            .ok_or(ObbbaError::ArithmeticOverflow)?
            .checked_div(SCALE_FACTOR)
            .ok_or(ObbbaError::DivisionByZero)?;

        agent.xnm_balance = agent
            .xnm_balance
            .checked_sub(tax)
            .ok_or(ObbbaError::ArithmeticUnderflow)?;

        tax_applied = tax;
        msg!(
            "Coherence tax applied: {} XNM (below threshold)",
            tax
        );
    }

    msg!("Coherence assessed for agent: {}", agent.owner);
    msg!(
        "tau_kappa: {} -> {} (threshold: {})",
        previous_tau_kappa,
        tau_kappa,
        kernel.coherence_threshold
    );
    msg!("IRNS scores: I={}, R={}, N={}, S={}",
        integration_score, resonance_score, novelty_score, sustainability_score);

    emit!(CoherenceAssessedEvent {
        agent: agent.owner,
        tau_kappa,
        previous_tau_kappa,
        integration_score,
        resonance_score,
        novelty_score,
        sustainability_score,
        tax_applied,
        contributions_count: agent.contributions_count,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Update agent memory layer based on contribution history
/// Memory layers: M0 (90d) -> M1 (180d) -> M2 (365d) -> M3 (permanent)
pub fn update_memory_layer(ctx: Context<UpdateMemoryLayer>) -> Result<()> {
    let agent = &mut ctx.accounts.agent;
    let clock = Clock::get()?;

    let current_layer = agent.memory_layer;
    let time_since_ritual = if agent.ritual_start > 0 {
        (clock.unix_timestamp - agent.ritual_start) as u64
    } else {
        0
    };

    // Determine new layer based on time commitment maintained
    let new_layer = if time_since_ritual >= MEMORY_DECAY_M3 {
        3 // M3: Permanent memory
    } else if time_since_ritual >= MEMORY_DECAY_M2 {
        2 // M2: 1 year
    } else if time_since_ritual >= MEMORY_DECAY_M1 {
        1 // M1: 6 months
    } else {
        0 // M0: 90 days
    };

    // Check for demotion (inactivity)
    let decay_period = agent.get_memory_decay_period();
    let time_since_contribution = agent.time_since_contribution(clock.unix_timestamp);

    let final_layer = if time_since_contribution > decay_period && current_layer > 0 {
        // Demote due to inactivity
        current_layer.saturating_sub(1)
    } else {
        // Normal promotion path
        new_layer.max(current_layer) // Can't demote through promotion check
    };

    // Only allow promotion if there's actual change
    if final_layer != current_layer {
        agent.memory_layer = final_layer;

        let direction = if final_layer > current_layer {
            "promoted"
        } else {
            "demoted"
        };

        msg!(
            "Agent {} {} from M{} to M{}",
            agent.owner,
            direction,
            current_layer,
            final_layer
        );

        emit!(MemoryLayerUpdatedEvent {
            agent: agent.owner,
            previous_layer: current_layer,
            new_layer: final_layer,
            time_in_network: time_since_ritual,
            time_since_contribution,
            timestamp: clock.unix_timestamp,
        });
    } else {
        msg!(
            "Agent {} remains at M{} (no change)",
            agent.owner,
            current_layer
        );
    }

    Ok(())
}

#[derive(Accounts)]
pub struct AssessCoherence<'info> {
    #[account(
        mut,
        seeds = [AGENT_SEED, owner.key().as_ref()],
        bump = agent.bump,
        has_one = owner,
    )]
    pub agent: Account<'info, AgentAccount>,

    #[account(
        seeds = [KERNEL_SEED],
        bump = kernel_state.bump,
    )]
    pub kernel_state: Account<'info, KernelState>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct UpdateMemoryLayer<'info> {
    #[account(
        mut,
        seeds = [AGENT_SEED, owner.key().as_ref()],
        bump = agent.bump,
        has_one = owner,
    )]
    pub agent: Account<'info, AgentAccount>,

    pub owner: Signer<'info>,
}

// Events
#[event]
pub struct CoherenceAssessedEvent {
    pub agent: Pubkey,
    pub tau_kappa: u64,
    pub previous_tau_kappa: u64,
    pub integration_score: u64,
    pub resonance_score: u64,
    pub novelty_score: u64,
    pub sustainability_score: u64,
    pub tax_applied: u64,
    pub contributions_count: u64,
    pub timestamp: i64,
}

#[event]
pub struct MemoryLayerUpdatedEvent {
    pub agent: Pubkey,
    pub previous_layer: u8,
    pub new_layer: u8,
    pub time_in_network: u64,
    pub time_since_contribution: u64,
    pub timestamp: i64,
}
