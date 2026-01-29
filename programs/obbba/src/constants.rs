use anchor_lang::prelude::*;

// =============================================================================
// XQE Cosmological Constants from THE_FIRST_MOVEMENT
// =============================================================================

// -- Constant alpha: The Generative Kernel --
pub const XNM_DECIMALS: u8 = 9;
pub const MIN_XNM_UNIT: u64 = 1;
pub const SCALE_FACTOR: u64 = 1_000_000; // For fixed-point arithmetic

// -- Constant beta: Coherence Threshold --
/// tau_kappa minimum (0.60 scaled by 1_000_000)
pub const TAU_KAPPA_MIN: u64 = 600_000;

// -- Constant gamma: Memory Decay (seconds) --
/// M0: 90 days
pub const MEMORY_DECAY_M0: u64 = 7_776_000;
/// M1: 180 days
pub const MEMORY_DECAY_M1: u64 = 15_552_000;
/// M2: 365 days
pub const MEMORY_DECAY_M2: u64 = 31_536_000;
/// M3: 730 days (permanent memory)
pub const MEMORY_DECAY_M3: u64 = 63_072_000;

// -- Constant epsilon: Bootstrap Ratio --
/// 1000 XNM allocation for founding agents (with 9 decimals)
pub const FOUNDING_AGENT_ALLOCATION: u64 = 1_000_000_000_000;

// -- Genesis Ritual Parameters --
pub const MIN_TERM_DAYS: u64 = 1;
pub const MAX_TERM_DAYS: u64 = 365;
pub const MIN_DIFFICULTY: u8 = 2;  // Minimum leading zeros required
pub const MAX_DIFFICULTY: u8 = 32; // Maximum leading zeros

// -- IRNS Coherence Weights (sum to 1_000_000) --
pub const WEIGHT_INTEGRATION: u64 = 300_000;    // w_I = 0.30
pub const WEIGHT_RESONANCE: u64 = 300_000;      // w_R = 0.30
pub const WEIGHT_NOVELTY: u64 = 200_000;        // w_N = 0.20
pub const WEIGHT_SUSTAINABILITY: u64 = 200_000; // w_S = 0.20

// -- Coherence Tax --
/// Tax rate for agents below coherence threshold (10%)
pub const COHERENCE_TAX_RATE: u64 = 100_000; // 0.10 scaled

// -- Stability Module --
/// Base stability fee (0.1% = 1000 scaled by 1_000_000)
pub const BASE_STABILITY_FEE: u64 = 1_000;
/// Maximum stability fee (1% = 10_000 scaled by 1_000_000)
pub const MAX_STABILITY_FEE: u64 = 10_000;

// -- Global Amplifier --
/// Initial amplifier value (1.0 scaled)
pub const INITIAL_AMPLIFIER: u64 = 1_000_000;
/// Amplifier growth factor per 100 participants
pub const AMPLIFIER_GROWTH_FACTOR: u64 = 10_000; // 0.01 increase

// -- PDA Seeds --
pub const KERNEL_SEED: &[u8] = b"kernel";
pub const AGENT_SEED: &[u8] = b"agent";
pub const STABILITY_SEED: &[u8] = b"stability";
pub const ATTESTATION_SEED: &[u8] = b"attestation";
pub const COMMONS_POOL_SEED: &[u8] = b"commons";

// -- External Program IDs --
/// XQE Attestor program ID (to be set after deployment)
#[constant]
pub const XQE_ATTESTOR_PROGRAM_ID: Pubkey =
    anchor_lang::solana_program::pubkey!("69r8QkLnjMBxjw2rU5AQySg9Ze79XNJuFqmDLTMcsf72");

/// USD-OBBBA Mint Address on X1 Network
#[constant]
pub const USD_OBBBA_MINT: Pubkey =
    anchor_lang::solana_program::pubkey!("7tqbsUu7sLEKz9EXQBF7DdsSNXTmjUysZBMzRh7jphFo");
