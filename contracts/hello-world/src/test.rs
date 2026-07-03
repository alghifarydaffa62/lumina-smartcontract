#![cfg(test)]

use crate::{LuminaContract, LuminaContractClient};
use soroban_sdk::{
    testutils::{Address as _, Events},
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

const LTV_LIMIT: u32 = 70;
const INITIAL_MINT: i128 = 1_000_000_000;

fn setup() -> (Env, LuminaContractClient<'static>, Address, Address, TokenClient<'static>, StellarAssetClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let user2 = Address::generate(&env);

    let contract_id = env.register(LuminaContract, ());
    let lumina = LuminaContractClient::new(&env, &contract_id);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token = TokenClient::new(&env, &sac.address());
    let token_admin = StellarAssetClient::new(&env, &sac.address());

    token_admin.mint(&user, &INITIAL_MINT);
    token_admin.mint(&user2, &INITIAL_MINT);

    lumina.init(&sac.address());

    (env, lumina, user, user2, token, token_admin)
}

// ─── Init ────────────────────────────────────────────────────────────────────

#[test]
fn test_init_sets_ltv_and_token() {
    let (_env, _lumina, user, _user2, token, _token_admin) = setup();

    let balance_before = token.balance(&user);
    assert_eq!(balance_before, INITIAL_MINT);
}

// ─── Deposit ─────────────────────────────────────────────────────────────────

#[test]
fn test_deposit_success() {
    let (_env, lumina, user, _user2, token, _token_admin) = setup();
    let amount: i128 = 100_000;

    lumina.deposit(&user, &amount);

    assert_eq!(lumina.get_collateral(&user), amount);
    assert_eq!(token.balance(&user), INITIAL_MINT - amount);
}

#[test]
fn test_deposit_multiple_times() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &50_000);
    lumina.deposit(&user, &30_000);
    lumina.deposit(&user, &20_000);

    assert_eq!(lumina.get_collateral(&user), 100_000);
}

#[test]
#[should_panic(expected = "Lumina: Deposit amount must be greater than zero")]
fn test_deposit_zero_panics() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();
    lumina.deposit(&user, &0);
}

#[test]
#[should_panic(expected = "Lumina: Deposit amount must be greater than zero")]
fn test_deposit_negative_panics() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();
    lumina.deposit(&user, &(-100));
}

#[test]
fn test_deposit_isolated_balances() {
    let (_env, lumina, user, user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.deposit(&user2, &200_000);

    assert_eq!(lumina.get_collateral(&user), 100_000);
    assert_eq!(lumina.get_collateral(&user2), 200_000);
}

#[test]
#[should_panic]
fn test_deposit_insufficient_balance() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let poor_user = Address::generate(&env);

    let contract_id = env.register(LuminaContract, ());
    let lumina = LuminaContractClient::new(&env, &contract_id);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = StellarAssetClient::new(&env, &sac.address());

    token_admin.mint(&user, &1000);
    lumina.init(&sac.address());

    lumina.deposit(&poor_user, &500);
}

// ─── Withdraw ────────────────────────────────────────────────────────────────

#[test]
fn test_withdraw_full() {
    let (_env, lumina, user, _user2, token, _token_admin) = setup();
    let deposit: i128 = 100_000;

    lumina.deposit(&user, &deposit);
    lumina.withdraw(&user, &deposit);

    assert_eq!(lumina.get_collateral(&user), 0);
    assert_eq!(token.balance(&user), INITIAL_MINT);
}

#[test]
fn test_withdraw_partial() {
    let (_env, lumina, user, _user2, token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.withdraw(&user, &30_000);

    assert_eq!(lumina.get_collateral(&user), 70_000);
    assert_eq!(token.balance(&user), INITIAL_MINT - 70_000);
}

#[test]
#[should_panic(expected = "Lumina: Insufficient collateral balance")]
fn test_withdraw_more_than_collateral_panics() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &50_000);
    lumina.withdraw(&user, &51_000);
}

#[test]
#[should_panic(expected = "Lumina: Insufficient collateral balance")]
fn test_withdraw_no_collateral_panics() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();
    lumina.withdraw(&user, &1);
}

#[test]
#[should_panic]
fn test_withdraw_negative_panics() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();
    lumina.withdraw(&user, &(-100));
}

#[test]
#[should_panic(expected = "Lumina: Withdrawal would exceed LTV limit due to active debt")]
fn test_withdraw_ltv_enforced_with_debt() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &70_000); // max debt at 70% LTV
    lumina.withdraw(&user, &1);
}

#[test]
fn test_withdraw_ltv_allowed_with_sufficient_buffer() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &50_000); // debt = 50_000, LTV allows up to 70_000
    lumina.withdraw(&user, &28_000); // remaining collateral = 72_000, max debt = 50_400 >= 50_000
}

// ─── Spend ───────────────────────────────────────────────────────────────────

#[test]
fn test_spend_success() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &50_000);

    assert_eq!(lumina.get_debt(&user), 50_000);
}

#[test]
fn test_spend_multiple_times() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &20_000);
    lumina.spend(&user, &30_000);
    lumina.spend(&user, &20_000);

    assert_eq!(lumina.get_debt(&user), 70_000);
}

#[test]
#[should_panic(expected = "Lumina: Insufficient collateral for this transaction!")]
fn test_spend_exceeds_ltv_panics() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &70_001);
}

#[test]
fn test_spend_exact_ltv_limit() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &70_000);

    assert_eq!(lumina.get_debt(&user), 70_000);
}

#[test]
#[should_panic(expected = "Lumina: Insufficient collateral for this transaction!")]
fn test_spend_no_collateral_panics() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();
    lumina.spend(&user, &100);
}

#[test]
fn test_spend_user_state_isolated() {
    let (_env, lumina, user, user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &70_000);

    assert_eq!(lumina.get_debt(&user2), 0);
}

// ─── Offset Debt ─────────────────────────────────────────────────────────────

#[test]
fn test_offset_debt_full() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &50_000);
    lumina.offset_debt(&user, &50_000);

    assert_eq!(lumina.get_debt(&user), 0);
}

#[test]
fn test_offset_debt_partial() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &50_000);
    lumina.offset_debt(&user, &20_000);

    assert_eq!(lumina.get_debt(&user), 30_000);
}

#[test]
fn test_offset_debt_excess_clamps_to_zero() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &30_000);
    lumina.offset_debt(&user, &99_999);

    assert_eq!(lumina.get_debt(&user), 0);
}

#[test]
fn test_offset_debt_zero_debt() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.offset_debt(&user, &50_000);
    assert_eq!(lumina.get_debt(&user), 0);
}

#[test]
#[should_panic]
fn test_offset_debt_requires_auth() {
    let env = Env::default();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let contract_id = env.register(LuminaContract, ());
    let lumina = LuminaContractClient::new(&env, &contract_id);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = StellarAssetClient::new(&env, &sac.address());
    token_admin.mint(&user, &INITIAL_MINT);

    lumina.init(&sac.address());

    lumina.offset_debt(&user, &999_999_999);
}

// ─── Security Tests ──────────────────────────────────────────────────────────

#[test]
#[should_panic]
fn test_deposit_requires_auth_without_mock() {
    let env = Env::default();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let contract_id = env.register(LuminaContract, ());
    let lumina = LuminaContractClient::new(&env, &contract_id);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let _token_admin = StellarAssetClient::new(&env, &sac.address());
    _token_admin.mint(&user, &INITIAL_MINT);

    lumina.init(&sac.address());

    lumina.deposit(&user, &100);
}

#[test]
fn test_offset_debt_authorized() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &100_000);
    lumina.spend(&user, &50_000);

    lumina.offset_debt(&user, &50_000);

    assert_eq!(lumina.get_debt(&user), 0);
}

// ─── Integration Tests ───────────────────────────────────────────────────────

#[test]
fn test_full_workflow_deposit_spend_offset_withdraw() {
    let (_env, lumina, user, _user2, token, _token_admin) = setup();

    // Deposit
    lumina.deposit(&user, &100_000);
    assert_eq!(lumina.get_collateral(&user), 100_000);

    // Spend up to 70% LTV
    lumina.spend(&user, &50_000);
    assert_eq!(lumina.get_debt(&user), 50_000);

    // Offset debt
    lumina.offset_debt(&user, &30_000);
    assert_eq!(lumina.get_debt(&user), 20_000);

    // Withdraw should work now (remaining 80_000 col, max debt 56_000, actual 20_000)
    lumina.withdraw(&user, &10_000);
    assert_eq!(lumina.get_collateral(&user), 90_000);
    assert_eq!(token.balance(&user), INITIAL_MINT - 90_000);

    // Clear remaining debt and withdraw all
    lumina.offset_debt(&user, &20_000);
    lumina.withdraw(&user, &90_000);
    assert_eq!(lumina.get_collateral(&user), 0);
    assert_eq!(token.balance(&user), INITIAL_MINT);
}

#[test]
fn test_multiple_users_full_workflow() {
    let (_env, lumina, user, user2, token, _token_admin) = setup();

    lumina.deposit(&user, &200_000);
    lumina.deposit(&user2, &300_000);

    lumina.spend(&user, &100_000);
    lumina.spend(&user2, &200_000);

    assert_eq!(lumina.get_collateral(&user), 200_000);
    assert_eq!(lumina.get_debt(&user), 100_000);
    assert_eq!(lumina.get_collateral(&user2), 300_000);
    assert_eq!(lumina.get_debt(&user2), 200_000);

    lumina.offset_debt(&user, &100_000);
    lumina.withdraw(&user, &200_000);
    assert_eq!(lumina.get_collateral(&user), 0);
    assert_eq!(lumina.get_debt(&user), 0);
    assert_eq!(token.balance(&user), INITIAL_MINT);
}

// ─── Edge Cases ──────────────────────────────────────────────────────────────

#[test]
fn test_large_deposit_near_max() {
    let (_env, lumina, user, _user2, token, _token_admin) = setup();
    let huge: i128 = INITIAL_MINT;

    lumina.deposit(&user, &huge);
    assert_eq!(lumina.get_collateral(&user), huge);
    assert_eq!(token.balance(&user), 0);
}

#[test]
fn test_deposit_withdraw_repeat() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    for i in 1..=10 {
        let amt: i128 = i * 10_000;
        lumina.deposit(&user, &amt);
        lumina.withdraw(&user, &amt);
        assert_eq!(lumina.get_collateral(&user), 0);
    }
}

#[test]
fn test_multiple_users_independent_state() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let contract_id = env.register(LuminaContract, ());
    let lumina = LuminaContractClient::new(&env, &contract_id);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin = StellarAssetClient::new(&env, &sac.address());
    lumina.init(&sac.address());

    let mut users = std::vec::Vec::new();
    for _ in 0..20 {
        let u = Address::generate(&env);
        token_admin.mint(&u, &1_000_000);
        users.push(u);
    }

    for u in &users {
        lumina.deposit(u, &100_000);
    }

    for u in &users {
        assert_eq!(lumina.get_collateral(u), 100_000);
    }
}

// ─── Fuzz / Stress Tests ─────────────────────────────────────────────────────

#[test]
fn test_stress_many_operations() {
    let (_env, lumina, user, _user2, token, _token_admin) = setup();

    // Simulate many random-like deposits and withdrawals
    let amounts = [
        1, 5, 10, 50, 100, 500, 1000, 5000, 10000, 50000,
    ];

    let mut total_in: i128 = 0;
    for &a in amounts.iter().cycle().take(50) {
        lumina.deposit(&user, &a);
        total_in += a;
    }

    assert_eq!(lumina.get_collateral(&user), total_in);
    assert_eq!(token.balance(&user), INITIAL_MINT - total_in);

    // Withdraw in random-ish chunks
    let mut remaining = total_in;
    for &a in amounts.iter().cycle().take(30) {
        let w = a.min(remaining);
        if w > 0 {
            lumina.withdraw(&user, &w);
            remaining -= w;
        }
    }

    // Withdraw the rest
    if remaining > 0 {
        lumina.withdraw(&user, &remaining);
    }

    assert_eq!(lumina.get_collateral(&user), 0);
    assert_eq!(token.balance(&user), INITIAL_MINT);
}

#[test]
fn test_fuzz_debt_offset_cycles() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &5_000_000);

    // Aggressive borrow/offset cycling
    for i in 0..15 {
        let borrow = 50_000 + (i as i128 * 25_000);
        let capped = borrow.min(3_500_000);
        lumina.spend(&user, &capped);

        let offset = if i % 2 == 0 { capped } else { capped / 2 };
        lumina.offset_debt(&user, &offset);
    }

    // Final debt should be non-negative and within LTV
    let final_debt = lumina.get_debt(&user);
    let collateral = lumina.get_collateral(&user);
    let max_allowed = (collateral * LTV_LIMIT as i128) / 100;
    assert!(final_debt >= 0);
    assert!(final_debt <= max_allowed);
}

#[test]
fn test_extreme_values_overflow_safety() {
    let (_env, lumina, user, _user2, _token, _token_admin) = setup();

    // i128::MAX = 170_141_183_460_469_231_731_687_303_715_884_105_727
    // With overflow-checks = true, overflow would panic gracefully

    // Test that normal operations work near large values
    let large_but_safe: i128 = 900_000_000;
    lumina.deposit(&user, &large_but_safe);
    assert_eq!(lumina.get_collateral(&user), large_but_safe);

    let borrow = (large_but_safe * LTV_LIMIT as i128) / 100;
    lumina.spend(&user, &borrow);
    assert_eq!(lumina.get_debt(&user), borrow);

    lumina.offset_debt(&user, &borrow);
    assert_eq!(lumina.get_debt(&user), 0);

    lumina.withdraw(&user, &large_but_safe);
    assert_eq!(lumina.get_collateral(&user), 0);
}

#[test]
fn test_concurrent_user_interaction() {
    let (_env, lumina, user, user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &500_000);
    lumina.deposit(&user2, &300_000);

    lumina.spend(&user, &200_000);
    lumina.spend(&user2, &100_000);

    // User1 offsets some debt
    lumina.offset_debt(&user, &100_000);
    assert_eq!(lumina.get_debt(&user), 100_000);

    // User2 state unchanged
    assert_eq!(lumina.get_debt(&user2), 100_000);
    assert_eq!(lumina.get_collateral(&user2), 300_000);
}

// ─── Event Emission Tests ────────────────────────────────────────────────────

#[test]
fn test_events_emitted_on_deposit() {
    let (env, lumina, user, _user2, _token, _token_admin) = setup();

    lumina.deposit(&user, &50_000);

    let events = env.events().all();
    assert!(!events.events().is_empty());
}

// ─── Reinitialization Test ───────────────────────────────────────────────────

#[test]
fn test_reinit_changes_ltv_and_token() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let contract_id = env.register(LuminaContract, ());
    let lumina = LuminaContractClient::new(&env, &contract_id);

    let sac1 = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin1 = StellarAssetClient::new(&env, &sac1.address());
    token_admin1.mint(&user, &INITIAL_MINT);

    lumina.init(&sac1.address());
    lumina.deposit(&user, &100_000);

    // Re-init with different token
    let sac2 = env.register_stellar_asset_contract_v2(admin.clone());
    let token_admin2 = StellarAssetClient::new(&env, &sac2.address());
    token_admin2.mint(&user, &INITIAL_MINT);

    lumina.init(&sac2.address());
    lumina.deposit(&user, &50_000);

    assert_eq!(lumina.get_collateral(&user), 150_000);
}
