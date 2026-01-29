use anchor_lang::prelude::*;

/// StabilityVault - USD-OBBBA backing and reserve management
/// Seeds: ["stability"]
#[account]
#[derive(Default)]
pub struct StabilityVault {
    /// Vault authority (can manage reserves)
    pub authority: Pubkey,

    /// USD-OBBBA token mint address
    pub usd_obbba_mint: Pubkey,

    /// Total backing reserves (in lamports or base token units)
    pub total_reserves: u64,

    /// Total USD-OBBBA tokens in circulation
    pub total_supply: u64,

    /// Dynamic stability fee based on tau_kappa (scaled by 1_000_000)
    pub stability_fee: u64,

    /// Time coefficient from oracle (scaled by 1_000_000)
    pub tc_oracle_value: u64,

    /// Timestamp of last oracle update
    pub last_oracle_update: i64,

    /// Reserve token mint (e.g., USDC, SOL)
    pub reserve_mint: Pubkey,

    /// Reserve token account (vault's ATA)
    pub reserve_account: Pubkey,

    /// Collateralization ratio (scaled by 1_000_000, e.g., 1_500_000 = 150%)
    pub collateral_ratio: u64,

    /// Whether minting is currently paused
    pub minting_paused: bool,

    /// PDA bump seed
    pub bump: u8,
}

impl StabilityVault {
    pub const LEN: usize = 8   // discriminator
        + 32  // authority
        + 32  // usd_obbba_mint
        + 8   // total_reserves
        + 8   // total_supply
        + 8   // stability_fee
        + 8   // tc_oracle_value
        + 8   // last_oracle_update
        + 32  // reserve_mint
        + 32  // reserve_account
        + 8   // collateral_ratio
        + 1   // minting_paused
        + 1;  // bump

    /// Calculate backing ratio (reserves / supply)
    pub fn backing_ratio(&self) -> Option<u64> {
        if self.total_supply == 0 {
            return Some(u64::MAX);
        }
        // Returns ratio scaled by 1_000_000
        self.total_reserves
            .checked_mul(1_000_000)?
            .checked_div(self.total_supply)
    }

    /// Check if vault is sufficiently collateralized
    pub fn is_collateralized(&self) -> bool {
        match self.backing_ratio() {
            Some(ratio) => ratio >= self.collateral_ratio,
            None => false,
        }
    }

    /// Calculate stability fee based on coherence
    /// Higher coherence = lower fee
    pub fn calculate_dynamic_fee(&self, agent_tau_kappa: u64) -> u64 {
        let base_fee = crate::constants::BASE_STABILITY_FEE;
        let max_fee = crate::constants::MAX_STABILITY_FEE;

        // If coherence is perfect (1_000_000), fee is at base
        // If coherence is at threshold (600_000), fee is higher
        // Linear interpolation between threshold and perfect
        if agent_tau_kappa >= 1_000_000 {
            return base_fee;
        }

        let coherence_factor = 1_000_000u64.saturating_sub(agent_tau_kappa);
        let fee_range = max_fee.saturating_sub(base_fee);

        base_fee.saturating_add(
            fee_range
                .saturating_mul(coherence_factor)
                .saturating_div(1_000_000),
        )
    }
}
