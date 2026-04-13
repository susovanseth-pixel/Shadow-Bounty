#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, BytesN, Env};

#[contracttype]
pub enum DataKey {
    Token,
    Enterprise,
    Auditor,
    LastActivity,
    Report(BytesN<32>),
}

// 30 days in seconds
const THIRTY_DAYS: u64 = 30 * 24 * 60 * 60;

#[contract]
pub struct ShadowBounty;

#[contractimpl]
impl ShadowBounty {
    /// Initialize the contract with a token deposit, assigning the auditor and enterprise.
    pub fn initialize(
        env: Env,
        enterprise: Address,
        auditor: Address,
        token: Address,
        amount: i128,
    ) {
        enterprise.require_auth();

        if env.storage().instance().has(&DataKey::Token) {
            panic!("already initialized");
        }

        // Transfer funds from enterprise to this contract
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&enterprise, &env.current_contract_address(), &amount);

        // Store setup info
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Enterprise, &enterprise);
        env.storage().instance().set(&DataKey::Auditor, &auditor);

        // Record initialization as the latest activity
        let current_time = env.ledger().timestamp();
        env.storage().instance().set(&DataKey::LastActivity, &current_time);
    }

    /// Submits a SHA256 hash of a vulnerability report and associates it with the researcher.
    pub fn submit_report(env: Env, researcher: Address, hash: BytesN<32>) {
        researcher.require_auth();

        let report_key = DataKey::Report(hash.clone());
        if env.storage().persistent().has(&report_key) {
            panic!("report already submitted");
        }

        // Save the researcher address linked to their report hash
        env.storage().persistent().set(&report_key, &researcher);

        // Update the last activity timestamp
        let current_time = env.ledger().timestamp();
        env.storage().instance().set(&DataKey::LastActivity, &current_time);
    }

    /// Auditor releases a specific bounty amount to the researcher for a given report hash.
    pub fn approve_payout(env: Env, auditor: Address, hash: BytesN<32>, amount: i128) {
        auditor.require_auth();

        // Verify auditor identity
        let saved_auditor: Address = env.storage().instance().get(&DataKey::Auditor).unwrap();
        if auditor != saved_auditor {
            panic!("not the authorized auditor");
        }

        // Retrieve researcher
        let report_key = DataKey::Report(hash);
        let researcher: Address = env.storage().persistent().get(&report_key).unwrap();

        // Process payout transfer
        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token_client = token::Client::new(&env, &token_addr);

        token_client.transfer(&env.current_contract_address(), &researcher, &amount);

        // Update the last activity timestamp
        let current_time = env.ledger().timestamp();
        env.storage().instance().set(&DataKey::LastActivity, &current_time);
    }

    /// Enterprise can claim any remaining funds if no activity occurred for 30 days.
    pub fn claim_refund(env: Env, enterprise: Address) {
        enterprise.require_auth();

        // Verify enterprise identity
        let saved_enterprise: Address = env.storage().instance().get(&DataKey::Enterprise).unwrap();
        if enterprise != saved_enterprise {
            panic!("not the authorized enterprise");
        }

        let last_activity: u64 = env.storage().instance().get(&DataKey::LastActivity).unwrap();
        let current_time = env.ledger().timestamp();

        // Check the lock-out period
        if current_time < last_activity + THIRTY_DAYS {
            panic!("30-day no-activity window has not passed");
        }

        // Issue full refund of remaining balance
        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token_client = token::Client::new(&env, &token_addr);

        let contract_address = env.current_contract_address();
        let balance = token_client.balance(&contract_address);

        if balance > 0 {
            token_client.transfer(&contract_address, &enterprise, &balance);
        }
    }
}

#[cfg(test)]
mod test;

