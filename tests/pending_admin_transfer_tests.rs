#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{Contract, ContractClient};

fn setup() -> (Env, ContractClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin);

    (env, client, admin)
}

#[test]
fn test_get_pending_admin_transfer_none_before_proposal() {
    let (_env, client, _admin) = setup();

    assert_eq!(client.get_pending_admin_transfer(), None);
}

#[test]
fn test_get_pending_admin_transfer_returns_proposed_admin() {
    let (env, client, admin) = setup();
    let new_admin = Address::generate(&env);

    client.propose_admin_transfer(&admin, &new_admin);

    assert_eq!(client.get_pending_admin_transfer(), Some(new_admin));
}

#[test]
fn test_get_pending_admin_transfer_none_after_cancel() {
    let (env, client, admin) = setup();
    let new_admin = Address::generate(&env);

    client.propose_admin_transfer(&admin, &new_admin);
    assert_eq!(client.get_pending_admin_transfer(), Some(new_admin.clone()));

    client.cancel_admin_transfer(&admin);

    assert_eq!(client.get_pending_admin_transfer(), None);
}

#[test]
fn test_get_pending_admin_transfer_none_after_accept_and_admin_updated() {
    let (env, client, admin) = setup();
    let new_admin = Address::generate(&env);

    client.propose_admin_transfer(&admin, &new_admin);
    assert_eq!(client.get_pending_admin_transfer(), Some(new_admin.clone()));

    client.accept_admin_transfer(&new_admin);

    assert_eq!(client.get_pending_admin_transfer(), None);
    assert_eq!(client.get_admin(), new_admin);
}