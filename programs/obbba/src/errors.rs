use anchor_lang::prelude::*;

#[error_code]
pub enum ObbbaError {
    // -- Kernel Errors --
    #[msg("Kernel already initialized")]
    KernelAlreadyInitialized,

    #[msg("Invalid authority")]
    InvalidAuthority,

    // -- Agent Errors --
    #[msg("Agent account already exists")]
    AgentAlreadyExists,

    #[msg("Agent not found")]
    AgentNotFound,

    #[msg("Agent is not a founding agent")]
    NotFoundingAgent,

    // -- Genesis Ritual Errors --
    #[msg("Invalid term: must be between 1 and 365 days")]
    InvalidTerm,

    #[msg("Invalid difficulty: must be between 2 and 32")]
    InvalidDifficulty,

    #[msg("Invalid proof of work: hash does not meet difficulty requirement")]
    InvalidProofOfWork,

    #[msg("Genesis ritual already completed for this agent")]
    RitualAlreadyCompleted,

    // -- Coherence Errors --
    #[msg("Insufficient coherence: tau_kappa below threshold")]
    InsufficientCoherence,

    #[msg("Invalid coherence score: must be between 0 and 1_000_000")]
    InvalidCoherenceScore,

    #[msg("Coherence assessment too frequent")]
    AssessmentTooFrequent,

    // -- Memory Layer Errors --
    #[msg("Invalid memory layer transition")]
    InvalidMemoryLayerTransition,

    #[msg("Insufficient contribution history for promotion")]
    InsufficientContributions,

    // -- Stability Errors --
    #[msg("Stability vault already initialized")]
    StabilityAlreadyInitialized,

    #[msg("Insufficient reserves in stability vault")]
    InsufficientReserves,

    #[msg("Invalid mint amount")]
    InvalidMintAmount,

    #[msg("Invalid burn amount")]
    InvalidBurnAmount,

    #[msg("Stability fee exceeds maximum")]
    FeeExceedsMaximum,

    // -- Oracle/Attestation Errors --
    #[msg("Invalid attestation: signature verification failed")]
    InvalidAttestation,

    #[msg("Attestation expired")]
    AttestationExpired,

    #[msg("Invalid oracle data")]
    InvalidOracleData,

    #[msg("Oracle update too frequent")]
    OracleUpdateTooFrequent,

    // -- Token Errors --
    #[msg("Token transfer failed")]
    TokenTransferFailed,

    #[msg("Token mint failed")]
    TokenMintFailed,

    #[msg("Token burn failed")]
    TokenBurnFailed,

    #[msg("Invalid token account")]
    InvalidTokenAccount,

    // -- Arithmetic Errors --
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,

    #[msg("Arithmetic underflow")]
    ArithmeticUnderflow,

    #[msg("Division by zero")]
    DivisionByZero,

    // -- CPI Errors --
    #[msg("CPI to xqe_attestor failed")]
    CpiError,

    // -- General Errors --
    #[msg("Account not initialized")]
    AccountNotInitialized,

    #[msg("Account already initialized")]
    AccountAlreadyInitialized,

    #[msg("Invalid PDA")]
    InvalidPda,

    #[msg("Invalid bump")]
    InvalidBump,
}
