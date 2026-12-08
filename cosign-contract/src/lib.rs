#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, contracterror, token, Address, Env, Vec, Symbol};

// ---------------------------------------------------------------------------
// TTL constants (in ledgers; Stellar closes ~1 ledger / 5 s)
// ---------------------------------------------------------------------------
/// ~100 days worth of ledgers for instance storage.
const INSTANCE_TTL_LOW: u32 = 720_000;   // bump when below this
const INSTANCE_TTL_HIGH: u32 = 1_440_000; // extend to this

/// ~365 days worth of ledgers for persistent proposal storage.
const PROPOSAL_TTL_LOW: u32 = 2_628_000;
const PROPOSAL_TTL_HIGH: u32 = 5_256_000;

// ---------------------------------------------------------------------------
// Storage keys
// ---------------------------------------------------------------------------
#[contracttype]
pub enum DataKey {
    Config,
    Balances(Address),   // token Address → i128
    Proposal(u32),
    ProposalCount,
}

// ---------------------------------------------------------------------------
// Stored types
// ---------------------------------------------------------------------------
#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub signers: Vec<Address>,
    pub threshold: u32,
    pub delay_seconds: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct Proposal {
    pub token: Address,
    pub to: Address,
    pub amount: i128,
    pub approvals: Vec<Address>,
    pub executed: bool,
    pub cancelled: bool,
    pub threshold_reached_at: Option<u64>,
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------
#[contracterror]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Error {
    AlreadyInitialized  = 1,
    NotInitialized      = 2,
    InvalidThreshold    = 3,
    DuplicateSigner     = 4,
    NotASigner          = 5,
    ProposalNotFound    = 6,
    AlreadyApproved     = 7,
    NotApproved         = 8,
    AlreadyExecuted     = 9,
    AlreadyCancelled    = 10,
    TimelockNotElapsed  = 11,
    ThresholdNotReached = 12,
    InsufficientBalance = 13,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------
#[contract]
pub struct CoSignContract;

#[contractimpl]
impl CoSignContract {
    /// Set up the wallet. Can only be called once.
    pub fn initialize(
        env: Env,
        signers: Vec<Address>,
        threshold: u32,
        delay_seconds: u64,
    ) -> Result<(), Error> {
        // 1. Reject a second initialization.
        if env.storage().instance().has(&DataKey::Config) {
            return Err(Error::AlreadyInitialized);
        }

        // 2. Threshold must be in [1, signers.len()].
        let n = signers.len();
        if threshold == 0 || threshold > n {
            return Err(Error::InvalidThreshold);
        }

        // 3. Reject duplicate signers (O(n²) — signer lists are small).
        for i in 0..n {
            for j in (i + 1)..n {
                if signers.get(i).unwrap() == signers.get(j).unwrap() {
                    return Err(Error::DuplicateSigner);
                }
            }
        }

        // Write config and seed the proposal counter.
        let config = Config { signers, threshold, delay_seconds };
        env.storage().instance().set(&DataKey::Config, &config);
        env.storage().instance().set(&DataKey::ProposalCount, &0u32);

        // Extend instance storage TTL so the contract stays alive.
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_TTL_LOW, INSTANCE_TTL_HIGH);

        Ok(())
    }
}
