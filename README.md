# recycle_incentive

## Project Title
recycle_incentive

## Project Description
Household and small-business recycling is under-incentivized today: people drop bottles, paper, or e-waste at a collection point and receive no acknowledgement or reward, while aggregators (recycling facilities, municipal programs) struggle to verify the actual weight and material type. `recycle_incentive` is a Soroban smart contract that records each deposit on-chain, lets a verified collector confirm the physical handoff, and mints an internal reward balance to the user proportional to the weight and material. Redemption of accumulated rewards is also tracked on-chain so the same units cannot be double-claimed. No real asset is moved in this MVP — accounting is fully internal to the contract.

## Project Vision
To become a transparent, tamper-proof incentive layer for community recycling programs in emerging markets. By using a public ledger for deposit verification and reward accrual, we want to enable NGOs, campuses, and city governments to run recycling drives with provable participation, fraud-resistant reward accounting, and an open data trail for impact reporting (e.g. "how many kg of PET was collected by user X in March?").

## Key Features
- **Deposit logging** — `deposit_item` lets a user submit a recyclable item (material type, weight in kg, location) and get back a unique `deposit_id`.
- **Collector verification** — `verify_deposit` requires the collector's signature and flips the deposit status from `pending` to `verified`.
- **Reward claiming** — `claim_reward` credits the user's pending balance at `rate_per_kg * weight_kg`, using material rates set by the admin. Once claimed, the deposit is locked and cannot be rewarded again.
- **Redemption tracking** — `redeem` moves tokens out of the pending balance into a separate `redeemed` counter so the same reward units can never be spent twice.
- **Admin-controlled rate table** — `set_material_rate` lets the contract admin set or update a tokens-per-kilogram rate per material (`item_type`).
- **View helpers** — `pending_reward`, `total_redeemed`, `deposit_status`, `get_material_rate`, `list_user_deposits`, and `get_admin` for transparent off-chain querying.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** supply_chain dApp — see `contracts/recycle_incentive/src/lib.rs` for the full recycle_incentive business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `CDULTSM3XLW26WMZHZ5D5NSTAEVCEHPQVBZ6YB27YAMXKKXZLGPZGGJZ`
- **Explorer template:** `https://stellar.expert/explorer/testnet/tx/55cc77ee802d7b25bc23b086299e58216dcb911d26959f4e197c93983099a18e`

## Future Scope
- **On-chain reward token** — issue a Stellar SAC (Stellar Asset Contract) as the actual reward token and integrate a real `transfer` from the contract to the user on `redeem`, replacing the internal accounting with a trustline-based token.
- **Multi-collector roles & disputes** — allow multiple registered collectors per region, and add a dispute window during which a user can contest a verification.
- **IoT / oracle integration** — plug in a weight-bridge oracle so that `weight_kg` is read directly from a certified scale rather than submitted by the user.
- **Recycled-material marketplace** — let verified collectors list collected material by total kg and material, so that buyers (e.g. PET re-processors) can purchase aggregated supply with funds escrowed in the contract.
- **Carbon-credit accounting** — emit per-deposit events for an off-chain indexer to translate verified kg into CO2-equivalent credits for ESG reporting.
- **Frontend dApp** — build a React/Next.js UI (Freighter wallet) that walks a user through deposit -> QR for collector -> claim -> redeem, with a leaderboard of top recyclers per region.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `recycle_incentive` (supply_chain)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
