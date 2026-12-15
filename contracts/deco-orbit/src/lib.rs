#![no_std]
// DECO Orbit — a tiny on-chain name registry + points check-in for Stellar.
// Built during Stellar Hacks: Full Orbit (Dec 2026). Testnet-first, free.
// Each address can claim one ".orbit" name and earn 10 points per check-in
// (one check-in per ledger-day window of ~17,280 ledgers ≈ 24h at 5s/ledger).
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

#[contracttype]
pub enum DataKey {
    Admin,
    Name(Address),
    Owner(String),
    Points(Address),
    LastCheckin(Address),
    Members,
    TotalPoints,
}

const DAY_LEDGERS: u32 = 17_280;
const CHECKIN_POINTS: u64 = 10;
const REGISTER_POINTS: u64 = 100;

#[contract]
pub struct DecoOrbit;

#[contractimpl]
impl DecoOrbit {
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Members, &0u64);
        env.storage().instance().set(&DataKey::TotalPoints, &0u64);
    }

    /// Claim a unique name (stored as given, e.g. "deco") for `caller`. +100 pts.
    pub fn register(env: Env, caller: Address, name: String) -> u64 {
        caller.require_auth();
        if env.storage().persistent().has(&DataKey::Name(caller.clone())) {
            panic!("address already has a name");
        }
        if env.storage().persistent().has(&DataKey::Owner(name.clone())) {
            panic!("name taken");
        }
        env.storage().persistent().set(&DataKey::Name(caller.clone()), &name);
        env.storage().persistent().set(&DataKey::Owner(name), &caller);
        let members: u64 = env.storage().instance().get(&DataKey::Members).unwrap_or(0);
        env.storage().instance().set(&DataKey::Members, &(members + 1));
        Self::add_points(&env, &caller, REGISTER_POINTS)
    }

    /// Daily check-in: +10 points, at most once per ~24h of ledgers.
    pub fn checkin(env: Env, caller: Address) -> u64 {
        caller.require_auth();
        if !env.storage().persistent().has(&DataKey::Name(caller.clone())) {
            panic!("register first");
        }
        let now = env.ledger().sequence();
        let last: u32 = env.storage().persistent().get(&DataKey::LastCheckin(caller.clone())).unwrap_or(0);
        if last != 0 && now < last + DAY_LEDGERS {
            panic!("already checked in today");
        }
        env.storage().persistent().set(&DataKey::LastCheckin(caller.clone()), &now);
        Self::add_points(&env, &caller, CHECKIN_POINTS)
    }

    pub fn points(env: Env, who: Address) -> u64 {
        env.storage().persistent().get(&DataKey::Points(who)).unwrap_or(0)
    }

    pub fn name_of(env: Env, who: Address) -> Option<String> {
        env.storage().persistent().get(&DataKey::Name(who))
    }

    pub fn owner_of(env: Env, name: String) -> Option<Address> {
        env.storage().persistent().get(&DataKey::Owner(name))
    }

    pub fn stats(env: Env) -> (u64, u64) {
        let m: u64 = env.storage().instance().get(&DataKey::Members).unwrap_or(0);
        let t: u64 = env.storage().instance().get(&DataKey::TotalPoints).unwrap_or(0);
        (m, t)
    }

    fn add_points(env: &Env, who: &Address, amount: u64) -> u64 {
        let cur: u64 = env.storage().persistent().get(&DataKey::Points(who.clone())).unwrap_or(0);
        let next = cur + amount;
        env.storage().persistent().set(&DataKey::Points(who.clone()), &next);
        let total: u64 = env.storage().instance().get(&DataKey::TotalPoints).unwrap_or(0);
        env.storage().instance().set(&DataKey::TotalPoints, &(total + amount));
        next
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn register_and_checkin() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(DecoOrbit, ());
        let client = DecoOrbitClient::new(&env, &id);
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        client.init(&admin);
        assert_eq!(client.register(&user, &String::from_str(&env, "deco")), 100);
        assert_eq!(client.checkin(&user), 110);
        assert_eq!(client.points(&user), 110);
        assert_eq!(client.stats(), (1, 110));
    }
}
