#![no_std]
#[cfg(test)]
extern crate std;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
pub enum DataKey {
    Collateral(Address), 
    Debt(Address),       
    LtvLimit,            
    CollateralToken,     
}

#[contract]
pub struct LuminaContract;

#[contractimpl]
impl LuminaContract {
    pub fn init(env: Env, token_address: Address) {
        env.storage().instance().set(&DataKey::LtvLimit, &70_u32);
        env.storage().instance().set(&DataKey::CollateralToken, &token_address);
    }

    pub fn deposit(env: Env, user: Address, amount: i128) {
        user.require_auth(); 

        if amount <= 0 {
            panic!("Lumina: Deposit amount must be greater than zero");
        }

        let token_address: Address = env.storage().instance().get(&DataKey::CollateralToken).unwrap();
        let token_client = token::Client::new(&env, &token_address);
        
        token_client.transfer(&user, &env.current_contract_address(), &amount);

        let key = DataKey::Collateral(user.clone());
        let mut balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        balance += amount;
        env.storage().persistent().set(&key, &balance);
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) {
        user.require_auth();

        let col_key = DataKey::Collateral(user.clone());
        let mut collateral: i128 = env.storage().persistent().get(&col_key).unwrap_or(0);

        let debt_key = DataKey::Debt(user.clone());
        let current_debt: i128 = env.storage().persistent().get(&debt_key).unwrap_or(0);

        if amount > collateral {
            panic!("Lumina: Insufficient collateral balance");
        }

        let ltv: u32 = env.storage().instance().get(&DataKey::LtvLimit).unwrap_or(70);
        let remaining_collateral = collateral - amount;
        let max_allowed_debt = (remaining_collateral * (ltv as i128)) / 100;

        if current_debt > max_allowed_debt {
            panic!("Lumina: Withdrawal would exceed LTV limit due to active debt");
        }

        collateral -= amount;
        env.storage().persistent().set(&col_key, &collateral);

        let token_address: Address = env.storage().instance().get(&DataKey::CollateralToken).unwrap();
        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&env.current_contract_address(), &user, &amount);
    }

    pub fn spend(env: Env, user: Address, amount: i128) {
        user.require_auth();
        
        let col_key = DataKey::Collateral(user.clone());
        let collateral: i128 = env.storage().persistent().get(&col_key).unwrap_or(0);

        let debt_key = DataKey::Debt(user.clone());
        let mut current_debt: i128 = env.storage().persistent().get(&debt_key).unwrap_or(0);

        let ltv: u32 = env.storage().instance().get(&DataKey::LtvLimit).unwrap_or(70);

        let max_debt = (collateral * (ltv as i128)) / 100;

        if current_debt + amount > max_debt {
            panic!("Lumina: Insufficient collateral for this transaction!");
        }

        current_debt += amount;
        env.storage().persistent().set(&debt_key, &current_debt);
    }

    pub fn offset_debt(env: Env, user: Address, yield_amount: i128) {
        user.require_auth();

        let debt_key = DataKey::Debt(user.clone());
        let mut current_debt: i128 = env.storage().persistent().get(&debt_key).unwrap_or(0);

        if current_debt <= yield_amount {
            current_debt = 0;
        } else {
            current_debt -= yield_amount;
        }

        env.storage().persistent().set(&debt_key, &current_debt);
    }

    pub fn get_collateral(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&DataKey::Collateral(user)).unwrap_or(0)
    }

    pub fn get_debt(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&DataKey::Debt(user)).unwrap_or(0)
    }
}