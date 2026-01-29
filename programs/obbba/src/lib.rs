use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("9jQALMtwAoYnuXkXJZDMe2XaihZMC5gJz1S4RJ8nHEtm");

/// OBBBA Program - Coherence-driven stablecoin system integrating XQE principles
/// with sovereign-backed USD stablecoin infrastructure.
///
/// Architecture:
/// - KernelState: Global XQE cosmological constants
/// - AgentAccount: Per-user coherence and XNM tracking
/// - StabilityVault: USD-OBBBA backing and reserves
/// - AttestationRecord: Oracle-verified data from xqe_attestor
#[program]
pub mod obbba {
    use super::*;

    // =========================================================================
    // Kernel Instructions
    // =========================================================================

    /// Initialize the XQE Kernel with cosmological constants from THE_FIRST_MOVEMENT.
    /// Sets up global state including coherence threshold (beta), memory decay periods,
    /// and bootstrap allocation (epsilon).
    pub fn initialize_kernel(ctx: Context<InitializeKernel>) -> Result<()> {
        instructions::initialize::initialize_kernel(ctx)
    }

    // =========================================================================
    // Stability Instructions (Priority)
    // =========================================================================

    /// Initialize the Stability Vault for USD-OBBBA.
    /// Sets up the backing reserve structure and collateralization ratio.
    pub fn initialize_stability(
        ctx: Context<InitializeStability>,
        collateral_ratio: u64,
    ) -> Result<()> {
        instructions::initialize::initialize_stability(ctx, collateral_ratio)
    }

    /// Mint USD-OBBBA tokens - gated by coherence threshold.
    /// Only agents with tau_kappa >= beta can mint stablecoins.
    /// Dynamic fee applied based on agent coherence level.
    pub fn mint_stable(ctx: Context<MintStable>, amount: u64) -> Result<()> {
        instructions::stability::mint_stable(ctx, amount)
    }

    /// Burn USD-OBBBA tokens and redeem backing reserves.
    /// Returns proportional share of vault reserves to burner.
    pub fn burn_stable(ctx: Context<BurnStable>, amount: u64) -> Result<()> {
        instructions::stability::burn_stable(ctx, amount)
    }

    /// Update stability fee based on oracle time coefficient.
    /// Higher TC = lower fee (favorable conditions).
    pub fn update_stability_fee(ctx: Context<UpdateStabilityFee>) -> Result<()> {
        instructions::stability::update_stability_fee(ctx)
    }

    /// Deposit reserves into the stability vault.
    /// Increases backing for USD-OBBBA minting.
    pub fn deposit_reserves(ctx: Context<DepositReserves>, amount: u64) -> Result<()> {
        instructions::stability::deposit_reserves(ctx, amount)
    }

    /// Toggle minting pause (authority only).
    /// Emergency circuit breaker for stability vault.
    pub fn toggle_minting(ctx: Context<ToggleMinting>, paused: bool) -> Result<()> {
        instructions::stability::toggle_minting(ctx, paused)
    }

    // =========================================================================
    // Agent & Coherence Instructions
    // =========================================================================

    /// Register a new agent account.
    /// Founding agents receive bootstrap allocation (epsilon = 1000 XNM).
    pub fn register_agent(ctx: Context<RegisterAgent>, is_founding: bool) -> Result<()> {
        instructions::genesis::register_agent(ctx, is_founding)
    }

    /// Assess agent coherence using IRNS formula.
    /// tau_kappa = w_I * I + w_R * R + w_N * N + w_S * S
    /// Coherence tax (10%) applied if below threshold.
    pub fn assess_coherence(
        ctx: Context<AssessCoherence>,
        integration_score: u64,
        resonance_score: u64,
        novelty_score: u64,
        sustainability_score: u64,
    ) -> Result<()> {
        instructions::coherence::assess_coherence(
            ctx,
            integration_score,
            resonance_score,
            novelty_score,
            sustainability_score,
        )
    }

    /// Update agent memory layer based on contribution history.
    /// Memory layers: M0 (90d) -> M1 (180d) -> M2 (365d) -> M3 (permanent)
    /// Promotion through sustained participation, demotion through inactivity.
    pub fn update_memory_layer(ctx: Context<UpdateMemoryLayer>) -> Result<()> {
        instructions::coherence::update_memory_layer(ctx)
    }

    // =========================================================================
    // Genesis Ritual Instructions
    // =========================================================================

    /// Genesis ritual - mint XNM via temporal commitment and proof of work.
    /// Longer term commitment + higher difficulty = more XNM reward.
    /// Implements the founding mint mechanism from XNMk.ic.
    pub fn genesis_ritual(
        ctx: Context<GenesisRitual>,
        term: u64,
        difficulty: u8,
        nonce: [u8; 32],
    ) -> Result<()> {
        instructions::genesis::genesis_ritual(ctx, term, difficulty, nonce)
    }

    // =========================================================================
    // Oracle Integration Instructions
    // =========================================================================

    /// Verify attestation via CPI to xqe_attestor program.
    /// Stores verified time coefficient and genesis intent.
    pub fn verify_attestation(
        ctx: Context<VerifyAttestation>,
        time_coefficient: u64,
        genesis_intent: [u8; 32],
        agency_signature: [u8; 64],
    ) -> Result<()> {
        instructions::oracle::verify_attestation(
            ctx,
            time_coefficient,
            genesis_intent,
            agency_signature,
        )
    }

    /// Update time coefficient in stability vault from verified attestation.
    /// Feeds oracle data into stability fee calculations.
    pub fn update_time_coefficient(ctx: Context<UpdateTimeCoefficient>) -> Result<()> {
        instructions::oracle::update_time_coefficient(ctx)
    }

    /// Deactivate an expired attestation.
    /// Cleanup for stale oracle data.
    pub fn deactivate_attestation(ctx: Context<DeactivateAttestation>) -> Result<()> {
        instructions::oracle::deactivate_attestation(ctx)
    }
}
