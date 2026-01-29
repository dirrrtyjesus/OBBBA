// file: src/constants.rs

use solana_program::pubkey;
use solana_program::pubkey::Pubkey;

/// The Manifested Token Mint Address for USD-OBBBA on the X1 Network.
pub const USD_OBBBA_MINT_PUBKEY: Pubkey = pubkey!("7tqbsUu7sLEKz9EXQBF7DdsSNXTmjUysZBMzRh7jphFo");

/// The public key of the ACI Oracle. This MUST be securely hardcoded.
/// Replace with your actual ACI Oracle's public key.
pub const ACI_ORACLE_PUBKEY: Pubkey = pubkey!("69r8QkLnjMBxjw2rU5AQySg9Ze79XNJuFqmDLTMcsf72");
