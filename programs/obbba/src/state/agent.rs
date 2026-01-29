use anchor_lang::prelude::*;

/// AgentAccount - Per-user PDA tracking coherence and XNM holdings
/// Seeds: ["agent", owner.key()]
#[account]
#[derive(Default)]
pub struct AgentAccount {
    /// Owner's wallet pubkey
    pub owner: Pubkey,

    /// XNM token balance (virtual, with 9 decimals)
    pub xnm_balance: u64,

    /// tau_kappa coherence score (scaled 0-1_000_000)
    pub tau_kappa: u64,

    /// Memory layer: M0=0, M1=1, M2=2, M3=3
    pub memory_layer: u8,

    /// Total number of contributions/assessments
    pub contributions_count: u64,

    /// Timestamp of last contribution
    pub last_contribution: i64,

    /// Genesis ritual term commitment (days)
    pub term_commitment: u64,

    /// Timestamp when ritual started
    pub ritual_start: i64,

    /// Whether this agent received founding allocation
    pub is_founding_agent: bool,

    /// Whether genesis ritual has been completed
    pub ritual_completed: bool,

    /// PDA bump seed
    pub bump: u8,
}

impl AgentAccount {
    pub const LEN: usize = 8   // discriminator
        + 32  // owner
        + 8   // xnm_balance
        + 8   // tau_kappa
        + 1   // memory_layer
        + 8   // contributions_count
        + 8   // last_contribution
        + 8   // term_commitment
        + 8   // ritual_start
        + 1   // is_founding_agent
        + 1   // ritual_completed
        + 1;  // bump

    /// Check if agent is above coherence threshold
    pub fn is_coherent(&self, threshold: u64) -> bool {
        self.tau_kappa >= threshold
    }

    /// Calculate time since last contribution in seconds
    pub fn time_since_contribution(&self, current_time: i64) -> u64 {
        if self.last_contribution == 0 {
            return u64::MAX;
        }
        (current_time - self.last_contribution) as u64
    }

    /// Get memory decay period based on current layer
    pub fn get_memory_decay_period(&self) -> u64 {
        match self.memory_layer {
            0 => crate::constants::MEMORY_DECAY_M0,
            1 => crate::constants::MEMORY_DECAY_M1,
            2 => crate::constants::MEMORY_DECAY_M2,
            _ => crate::constants::MEMORY_DECAY_M3,
        }
    }
}
