#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Env, Address, BytesN};
use soroban_sdk::token::Client as TokenClient;

#[test]
fn test_initialize_and_submit() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, ShadowBounty);
    let client = ShadowBountyClient::new(&env, &contract_id);

    let enterprise = Address::generate(&env);
    let auditor = Address::generate(&env);
    
    // In a real test, we would deploy a proper mock token, 
    // but here we just generate a mock address to represent it.
    let token = Address::generate(&env);
    let amount = 100_000_000; // 100 tokens with 7 decimals

    client.initialize(&enterprise, &auditor, &token, &amount);

    let researcher = Address::generate(&env);
    let hash_bytes: [u8; 32] = [1; 32];
    let hash = BytesN::from_array(&env, &hash_bytes);

    client.submit_report(&researcher, &hash);
}

#[test]
#[should_panic(expected = "report already submitted")]
fn test_double_submission_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, ShadowBounty);
    let client = ShadowBountyClient::new(&env, &contract_id);

    let enterprise = Address::generate(&env);
    let auditor = Address::generate(&env);
    let token = Address::generate(&env);
    
    client.initialize(&enterprise, &auditor, &token, &100_000_000);

    let researcher = Address::generate(&env);
    let hash = BytesN::from_array(&env, &[2; 32]);

    client.submit_report(&researcher, &hash);
    client.submit_report(&researcher, &hash); // Should panic
}
