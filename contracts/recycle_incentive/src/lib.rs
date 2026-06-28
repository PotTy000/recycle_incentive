#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map, Symbol, Vec};

// Storage keys
const ADMIN: Symbol = symbol_short!("ADMIN");
const RATES: Symbol = symbol_short!("RATES");
const DEPOSITS: Symbol = symbol_short!("DEPOSITS");
const BALANCE: Symbol = symbol_short!("BALANCE");
const REDEEMED: Symbol = symbol_short!("REDEEMED");
const DEPOSIT_CNT: Symbol = symbol_short!("DPCNT");

// Lifecycle status of a single deposit record
const STATUS_PENDING: u32 = 0;
const STATUS_VERIFIED: u32 = 1;
const STATUS_CLAIMED: u32 = 2;

/// Storage helper: a single deposit record identified by (user, deposit_id).
#[derive(Clone)]
pub struct Deposit {
    pub item_type: Symbol,
    pub weight_kg: u32,
    pub location: Symbol,
    pub collector: Option<Address>,
    pub status: u32,
}

#[contract]
pub struct RecycleIncentive;

#[contractimpl]
impl RecycleIncentive {
    /// Initialize the contract with a single admin who can configure material rates.
    /// Must be called once before any other admin-only function is used.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().get::<_, Address>(&ADMIN).is_some() {
            panic!("Already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&RATES, &Map::<Symbol, u32>::new(&env));
        env.storage().instance().set(&BALANCE, &Map::<Address, u32>::new(&env));
        env.storage().instance().set(&REDEEMED, &Map::<Address, u32>::new(&env));
        env.storage().instance().set(&DEPOSIT_CNT, &0u32);
    }

    /// User logs a deposit of a recyclable item at a collection point.
    /// Returns a numeric `deposit_id` that the user must present to the
    /// collector for verification. Weight is in whole kilograms.
    pub fn deposit_item(
        env: Env,
        user: Address,
        item_type: Symbol,
        weight_kg: u32,
        location: Symbol,
    ) -> u32 {
        user.require_auth();
        if weight_kg == 0 {
            panic!("weight_kg must be greater than zero");
        }

        let count: u32 = env
            .storage()
            .instance()
            .get(&DEPOSIT_CNT)
            .unwrap_or(0u32);
        let next_id = count + 1;

        let record = Deposit {
            item_type: item_type.clone(),
            weight_kg,
            location: location.clone(),
            collector: None,
            status: STATUS_PENDING,
        };

        let mut deposits: Map<(Address, u32), Deposit> = env
            .storage()
            .instance()
            .get(&DEPOSITS)
            .unwrap_or(Map::new(&env));
        deposits.set((user.clone(), next_id), record);
        env.storage().instance().set(&DEPOSITS, &deposits);
        env.storage().instance().set(&DEPOSIT_CNT, &next_id);

        next_id
    }

    /// Collector (e.g. recycling facility worker) confirms that the
    /// physical item has been received. Only after this call can the
    /// user claim a reward. Re-verifying an already-verified or
    /// claimed deposit is rejected.
    pub fn verify_deposit(
        env: Env,
        collector: Address,
        user: Address,
        deposit_id: u32,
    ) {
        collector.require_auth();

        let mut deposits: Map<(Address, u32), Deposit> = env
            .storage()
            .instance()
            .get(&DEPOSITS)
            .unwrap_or(Map::new(&env));
        let mut record = deposits
            .get((user.clone(), deposit_id))
            .unwrap_or_else(|| panic!("Deposit not found"));

        match record.status {
            STATUS_PENDING => {}
            STATUS_VERIFIED => panic!("Deposit already verified"),
            STATUS_CLAIMED => panic!("Deposit already claimed"),
            _ => panic!("Unknown deposit status"),
        }

        record.collector = Some(collector);
        record.status = STATUS_VERIFIED;
        deposits.set((user.clone(), deposit_id), record);
        env.storage().instance().set(&DEPOSITS, &deposits);
    }

    /// User claims a token reward for a previously verified deposit.
    /// Returns the number of reward tokens credited to the user's
    /// pending balance. A deposit can only be claimed once.
    pub fn claim_reward(env: Env, user: Address, deposit_id: u32) -> u32 {
        user.require_auth();

        let mut deposits: Map<(Address, u32), Deposit> = env
            .storage()
            .instance()
            .get(&DEPOSITS)
            .unwrap_or(Map::new(&env));
        let mut record = deposits
            .get((user.clone(), deposit_id))
            .unwrap_or_else(|| panic!("Deposit not found"));

        match record.status {
            STATUS_VERIFIED => {}
            STATUS_PENDING => panic!("Deposit not yet verified"),
            STATUS_CLAIMED => panic!("Reward already claimed"),
            _ => panic!("Unknown deposit status"),
        }

        let rates: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&RATES)
            .unwrap_or(Map::new(&env));
        let rate = rates
            .get(record.item_type.clone())
            .unwrap_or_else(|| panic!("No rate configured for this material"));

        let reward = rate * record.weight_kg;

        record.status = STATUS_CLAIMED;
        deposits.set((user.clone(), deposit_id), record);
        env.storage().instance().set(&DEPOSITS, &deposits);

        let mut balances: Map<Address, u32> = env
            .storage()
            .instance()
            .get(&BALANCE)
            .unwrap_or(Map::new(&env));
        let current = balances.get(user.clone()).unwrap_or(0u32);
        balances.set(user.clone(), current + reward);
        env.storage().instance().set(&BALANCE, &balances);

        reward
    }

    /// User redeems `token_amount` from their pending reward balance.
    /// Redeemed tokens are moved into a separate counter so the same
    /// tokens cannot be redeemed twice. The user must have a sufficient
    /// pending balance. This intentionally does not move any real
    /// on-chain asset — it just updates internal accounting.
    pub fn redeem(env: Env, user: Address, token_amount: u32) {
        user.require_auth();
        if token_amount == 0 {
            panic!("redeem amount must be greater than zero");
        }

        let mut balances: Map<Address, u32> = env
            .storage()
            .instance()
            .get(&BALANCE)
            .unwrap_or(Map::new(&env));
        let pending = balances.get(user.clone()).unwrap_or(0u32);
        if token_amount > pending {
            panic!("insufficient pending balance");
        }
        balances.set(user.clone(), pending - token_amount);
        env.storage().instance().set(&BALANCE, &balances);

        let mut redeemed: Map<Address, u32> = env
            .storage()
            .instance()
            .get(&REDEEMED)
            .unwrap_or(Map::new(&env));
        let already = redeemed.get(user.clone()).unwrap_or(0u32);
        redeemed.set(user.clone(), already + token_amount);
        env.storage().instance().set(&REDEEMED, &redeemed);
    }

    /// View: amount of reward tokens the user has accumulated but not
    /// yet redeemed.
    pub fn pending_reward(env: Env, user: Address) -> u32 {
        let balances: Map<Address, u32> = env
            .storage()
            .instance()
            .get(&BALANCE)
            .unwrap_or(Map::new(&env));
        balances.get(user).unwrap_or(0u32)
    }

    /// View: total amount the user has redeemed so far.
    pub fn total_redeemed(env: Env, user: Address) -> u32 {
        let redeemed: Map<Address, u32> = env
            .storage()
            .instance()
            .get(&REDEEMED)
            .unwrap_or(Map::new(&env));
        redeemed.get(user).unwrap_or(0u32)
    }

    /// View: status of a single deposit for a user.
    /// 0 = pending, 1 = verified, 2 = claimed.
    pub fn deposit_status(env: Env, user: Address, deposit_id: u32) -> u32 {
        let deposits: Map<(Address, u32), Deposit> = env
            .storage()
            .instance()
            .get(&DEPOSITS)
            .unwrap_or(Map::new(&env));
        deposits
            .get((user, deposit_id))
            .map(|d| d.status)
            .unwrap_or(0u32)
    }

    /// Admin sets the reward-token rate (tokens per kilogram) for a
    /// given material `item_type`. Replaces any previously configured
    /// rate for that material.
    pub fn set_material_rate(env: Env, admin: Address, item_type: Symbol, rate: u32) {
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&ADMIN)
            .unwrap_or_else(|| panic!("Contract not initialized"));
        if stored_admin != admin {
            panic!("Caller is not the admin");
        }
        admin.require_auth();

        let mut rates: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&RATES)
            .unwrap_or(Map::new(&env));
        rates.set(item_type, rate);
        env.storage().instance().set(&RATES, &rates);
    }

    /// View: returns the configured rate (tokens per kg) for a
    /// material, or 0 if no rate has been set.
    pub fn get_material_rate(env: Env, item_type: Symbol) -> u32 {
        let rates: Map<Symbol, u32> = env
            .storage()
            .instance()
            .get(&RATES)
            .unwrap_or(Map::new(&env));
        rates.get(item_type).unwrap_or(0u32)
    }

    /// View: returns the admin address configured at initialization.
    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&ADMIN)
            .unwrap_or_else(|| panic!("Contract not initialized"))
    }

    /// View: returns all deposit ids recorded for a given user.
    /// Returns a vector of deposit ids in chronological order.
    pub fn list_user_deposits(env: Env, user: Address) -> Vec<u32> {
        let count: u32 = env
            .storage()
            .instance()
            .get(&DEPOSIT_CNT)
            .unwrap_or(0u32);
        let deposits: Map<(Address, u32), Deposit> = env
            .storage()
            .instance()
            .get(&DEPOSITS)
            .unwrap_or(Map::new(&env));
        let mut result: Vec<u32> = Vec::new(&env);
        let mut id: u32 = 1;
        while id <= count {
            if deposits.get((user.clone(), id)).is_some() {
                result.push_back(id);
            }
            id += 1;
        }
        result
    }
}
