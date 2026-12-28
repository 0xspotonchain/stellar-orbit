# Stellar Hacks: Full Orbit — submission packet

**Project:** DECO Orbit — Soroban name registry + points check-in
**Tagline:** Claim a .orbit name, earn points for daily check-ins. Tiny, free, testnet-first.
**Repo (to create):** https://github.com/0xspotonchain/stellar-orbit (public)
**Demo:** app/index.html in repo (static; reads deployment.json)
**Network:** Stellar testnet
**Contract ID:** CDUZLI3B7YWS6FRUVYFTUPDKKA6ASXC5DWT75HSAGDY4YUJWZT42IVWH
**Deployer:** GAIHWRG3TDPDKVGFYZPUSXT246UECKKR6BHUA7XNY525LV4U7QUPAXS2

## Description for DoraHacks form
DECO Orbit is a tiny Soroban contract built from zero during Full Orbit:
each address claims one unique name (+100 points) and earns +10 points for a
daily check-in (ledger-window enforced). Points/name/owner/stats are readable
on-chain. It is an honest weekend-scope identity primitive other Stellar apps
could gate perks on — no token, no admin mint, no real money, testnet only.

## Proof transactions (testnet)
- Friendbot fund: 7a7565718a8e45b2cf867fdfdd9437c1cf4f3f886d17f9731ce5cdb19f453f86
- Upload WASM: 9d7b22539a040c2420fc1e4d7c82e72950fba43d283ba59d91081417378db701
- Deploy: f449ca878e026c8e934724c68c500b634f3c2520c60e23726be9a324cfd98592
- Init: b921e9a52fa77286330437d90139f632bb3cd2af7ca46156ffdd21cb6a533149
- Register "deco" (+100): 56de685c8e9f5cf8d49d10d7b4bf20674b294265c2f3d432af0164453a77e878
- Check-in (+10 = 110): 2e996537689246aceb131f78c2c33720a25824cde594ef46a36ae1cefa663acf
Explorer: https://stellar.expert/explorer/testnet/tx/<hash>

## Steps remaining (browser, signed-in GitHub)
1. Create public repo 0xspotonchain/stellar-orbit, push this folder (secret-audited).
2. Optional: enable GitHub Pages for app/ demo.
3. DoraHacks: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail
   Register → Submit BUIDL → paste name/tagline/description/repo/demo/contract above.
4. Payout correction: any Stellar prize requires Didit ID + selfie + W-8BEN within 14 days or it is forfeited, so expected collectable is $0 under the no-KYC rule (no KYC will be done); the submission itself stands. No mainnet/spend/Discord. Deadline 30 Dec 2026 03:00 GMT+7. Rules: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/rules
