use anchor_lang::prelude::*;

/// AttestationRecord - Oracle-verified data from xqe_attestor
/// Seeds: ["attestation", oracle_pubkey]
#[account]
#[derive(Default)]
pub struct AttestationRecord {
    /// Time coefficient from oracle (scaled by 1_000_000)
    pub time_coefficient: u64,

    /// Genesis intent hash (32 bytes)
    pub genesis_intent: [u8; 32],

    /// Timestamp when attestation was verified
    pub verified_at: i64,

    /// Oracle's public key that signed this attestation
    pub oracle_pubkey: Pubkey,

    /// Number of times this attestation has been refreshed
    pub refresh_count: u64,

    /// Whether this attestation is currently active
    pub is_active: bool,

    /// PDA bump seed
    pub bump: u8,
}

impl AttestationRecord {
    pub const LEN: usize = 8   // discriminator
        + 8   // time_coefficient
        + 32  // genesis_intent
        + 8   // verified_at
        + 32  // oracle_pubkey
        + 8   // refresh_count
        + 1   // is_active
        + 1;  // bump

    /// Maximum age for attestation validity (1 hour)
    pub const MAX_AGE_SECONDS: i64 = 3600;

    /// Check if attestation is still valid (not expired)
    pub fn is_valid(&self, current_time: i64) -> bool {
        self.is_active && (current_time - self.verified_at) < Self::MAX_AGE_SECONDS
    }

    /// Get the age of this attestation in seconds
    pub fn age(&self, current_time: i64) -> i64 {
        current_time - self.verified_at
    }
}

/// XQEAttestation - Data structure for CPI to xqe_attestor
/// Matches the format expected by the attestor program
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct XQEAttestation {
    /// Time coefficient (scaled by 1_000_000)
    pub time_coefficient: u64,

    /// Genesis intent hash
    pub genesis_intent: [u8; 32],

    /// Ed25519 signature from oracle
    pub agency_signature: [u8; 64],
}

impl XQEAttestation {
    pub const LEN: usize = 8 + 32 + 64;
}
