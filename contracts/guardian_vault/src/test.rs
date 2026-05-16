#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Env};

#[test]
fn test_init() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, GuardianVault);
    let client = GuardianVaultClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let guardian_1 = Address::generate(&env);
    let guardians = Vec::from_array(&env, [guardian_1]);

    client.init(&owner, &guardians);
    assert!(!client.is_frozen());
}

#[test]
fn guardian_can_freeze_and_quorum_can_unfreeze() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, GuardianVault);
    let client = GuardianVaultClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let guardian_1 = Address::generate(&env);
    let guardian_2 = Address::generate(&env);
    let guardian_3 = Address::generate(&env);
    let guardians = Vec::from_array(
        &env,
        [
            guardian_1.clone(),
            guardian_2.clone(),
            guardian_3.clone(),
        ],
    );

    client.init(&owner, &guardians);
    client.freeze(&guardian_1);
    assert!(client.is_frozen());

    client.unfreeze(&guardian_1);
    assert!(client.is_frozen());

    client.unfreeze(&guardian_2);
    assert!(!client.is_frozen());
}

#[test]
#[should_panic(expected = "vault is frozen")]
fn spend_is_rejected_while_frozen() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, GuardianVault);
    let client = GuardianVaultClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let destination = Address::generate(&env);
    let guardian_1 = Address::generate(&env);
    let guardians = Vec::from_array(&env, [guardian_1.clone()]);

    client.init(&owner, &guardians);
    client.freeze(&guardian_1);
    client.spend(&owner, &destination, &100);
}
