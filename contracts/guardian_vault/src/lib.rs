#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Vec};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Owner,
    Guardians,
    Frozen,
    UnfreezeApprovals,
}

#[contract]
pub struct GuardianVault;

#[contractimpl]
impl GuardianVault {
    pub fn init(env: Env, owner: Address, guardians: Vec<Address>) {
        owner.require_auth();
        env.storage().persistent().set(&DataKey::Owner, &owner);
        env.storage()
            .persistent()
            .set(&DataKey::Guardians, &guardians);
        env.storage().persistent().set(&DataKey::Frozen, &false);
        env.storage()
            .persistent()
            .set(&DataKey::UnfreezeApprovals, &Vec::<Address>::new(&env));
    }

    pub fn start_recovery(_env: Env, guardian: Address, _new_owner: Address) {
        guardian.require_auth();
        // Logical check for guardian approval would go here
    }

    pub fn freeze(env: Env, guardian: Address) {
        guardian.require_auth();
        require_guardian(&env, &guardian);

        env.storage().persistent().set(&DataKey::Frozen, &true);
        env.storage()
            .persistent()
            .set(&DataKey::UnfreezeApprovals, &Vec::<Address>::new(&env));
        env.events()
            .publish((symbol_short!("freeze"), guardian), true);
    }

    pub fn unfreeze(env: Env, guardian: Address) {
        guardian.require_auth();
        require_guardian(&env, &guardian);

        if !read_frozen(&env) {
            return;
        }

        let guardians = read_guardians(&env);
        let mut approvals = read_unfreeze_approvals(&env);
        if !contains_address(&approvals, &guardian) {
            approvals.push_back(guardian.clone());
        }

        if approvals.len() >= quorum(guardians.len()) {
            env.storage().persistent().set(&DataKey::Frozen, &false);
            env.storage()
                .persistent()
                .set(&DataKey::UnfreezeApprovals, &Vec::<Address>::new(&env));
            env.events()
                .publish((symbol_short!("unfreeze"), guardian), approvals.len());
        } else {
            env.storage()
                .persistent()
                .set(&DataKey::UnfreezeApprovals, &approvals);
        }
    }

    pub fn spend(env: Env, owner: Address, to: Address, amount: i128) {
        owner.require_auth();
        require_owner(&env, &owner);
        if read_frozen(&env) {
            panic!("vault is frozen");
        }

        env.events()
            .publish((symbol_short!("spend"), owner, to), amount);
    }

    pub fn is_frozen(env: Env) -> bool {
        read_frozen(&env)
    }
}

fn require_owner(env: &Env, owner: &Address) {
    let stored_owner: Address = env
        .storage()
        .persistent()
        .get(&DataKey::Owner)
        .expect("vault is not initialized");

    if stored_owner != owner.clone() {
        panic!("owner mismatch");
    }
}

fn require_guardian(env: &Env, guardian: &Address) {
    let guardians = read_guardians(env);
    if !contains_address(&guardians, guardian) {
        panic!("guardian not authorized");
    }
}

fn read_guardians(env: &Env) -> Vec<Address> {
    env.storage()
        .persistent()
        .get(&DataKey::Guardians)
        .expect("vault is not initialized")
}

fn read_frozen(env: &Env) -> bool {
    env.storage()
        .persistent()
        .get(&DataKey::Frozen)
        .unwrap_or(false)
}

fn read_unfreeze_approvals(env: &Env) -> Vec<Address> {
    env.storage()
        .persistent()
        .get(&DataKey::UnfreezeApprovals)
        .unwrap_or_else(|| Vec::new(env))
}

fn contains_address(addresses: &Vec<Address>, target: &Address) -> bool {
    let mut index = 0;
    while index < addresses.len() {
        if addresses.get(index).unwrap() == target.clone() {
            return true;
        }
        index += 1;
    }

    false
}

fn quorum(guardian_count: u32) -> u32 {
    if guardian_count == 0 {
        return 0;
    }

    ((guardian_count * 2) + 2) / 3
}
