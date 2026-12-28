# 🪐 DECO Orbit

A tiny **Soroban name registry + points check-in** on **Stellar testnet**, built
from zero during **Stellar Hacks: Full Orbit** (Dec 2026). Free, testnet only,
no real money.

- Claim one unique `.orbit` name per address → **+100 points**
- Daily check-in (once per ~24h of ledgers) → **+10 points**
- Read `points`, `name_of`, `owner_of`, and global `stats` on-chain

## On-chain proof (testnet)

See [`deployment.json`](deployment.json) for the live contract ID, deployer,
WASM hash, and every transaction hash (upload, deploy, init, register,
check-in). Explorer: https://stellar.expert/explorer/testnet

## Run it

Prereqs: Rust + `wasm32v1-none` target, Node 20+.

```bash
# 1. Test the contract
cd contracts/deco-orbit && cargo test

# 2. Build the WASM
stellar contract build --manifest-path contracts/deco-orbit/Cargo.toml
# (or: cargo build --release --target wasm32v1-none)

# 3. Deploy + register + check in on testnet (JS SDK, Friendbot-funded)
npm install
node scripts/deploy.js target/wasm32v1-none/release/deco_orbit.wasm
```

> `scripts/wallet.js` derives the deployer from the owner's existing burner
> seed (SEP-0005 `m/44'/148'/0'`) held in an encrypted VM keystore. For your
> own run, replace it with any testnet keypair funded by
> https://friendbot.stellar.org — never use a mainnet key here.

## Demo

Live demo: https://0xspotonchain.github.io/stellar-orbit/app/ (static page;
reads `deployment.json` and links every proof transaction). Or open
`app/index.html` locally. Judges can verify directly:

```bash
stellar contract invoke --id <CONTRACT_ID> --network testnet -- stats
stellar contract invoke --id <CONTRACT_ID> --network testnet -- owner_of --name deco
```

## How it works

`contracts/deco-orbit/src/lib.rs` — one Soroban contract, persistent storage
keyed by address/name, `require_auth` on writes, ledger-sequence based daily
window (17,280 ledgers ≈ 24h). No admin mint, no token, points are just a
score — honest work-in-progress scope for a hackathon weekend build.

## Credits

Built with [Muse](https://muse.ai) (invite code 3TPA8I) by deco (@0xSpotOnChain).
Thanks to [Stellar](https://stellar.org) / Soroban docs and the Full Orbit team.
## Payout correction

Payout correction: any Stellar prize requires Didit ID + selfie + W-8BEN within 14 days or it is forfeited, so expected collectable is $0 under the no-KYC rule (no KYC will be done); the submission itself stands. Rules: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/rules
