use anchor_lang::prelude::*;

/// KernelState - Global PDA storing XQE cosmological constants
/// Seeds: ["kernel"]
#[account]
#[derive(Default)]
pub struct KernelState {
    /// Program authority (can update parameters)
    pub authority: Pubkey,

    /// Total XNM tokens minted across all agents
    pub total_xnm_minted: u64,

    /// Dynamic reward multiplier (scaled by 1_000_000)
    /// Increases with network participation
    pub global_amplifier: u64,

    /// Coherence threshold beta = 0.60 (scaled by 1_000_000)
    pub coherence_threshold: u64,

    /// Memory decay M0: 90 days in seconds
    pub memory_decay_m0: u64,

    /// Memory decay M1: 180 days in seconds
    pub memory_decay_m1: u64,

    /// Bootstrap allocation epsilon: XNM per founding agent
    pub bootstrap_allocation: u64,

    /// Total number of registered participants
    pub participant_count: u64,

    /// Timestamp when kernel was initialized
    pub genesis_timestamp: i64,

    /// PDA bump seed
    pub bump: u8,
}

impl KernelState {
    pub const LEN: usize = 8  // discriminator
        + 32  // authority
        + 8   // total_xnm_minted
        + 8   // global_amplifier
        + 8   // coherence_threshold
        + 8   // memory_decay_m0
        + 8   // memory_decay_m1
        + 8   // bootstrap_allocation
        + 8   // participant_count
        + 8   // genesis_timestamp
        + 1;  // bump
}
