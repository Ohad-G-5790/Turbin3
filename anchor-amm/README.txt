# Anchor AMM — Turbin3 Assignment

A constant-product automated market maker built with Anchor and SPL Token.

Users can create a pool, provide liquidity, swap tokens in either direction, and redeem LP tokens. Swap fees are collected in treasury token accounts.

## Features

- Initialize a pool for token X and token Y.
- Deposit initial liquidity and receive LP tokens.
- Add liquidity proportionally to an existing pool.
- Swap X for Y or Y for X.
- Collect input-token fees in the treasury.
- Burn LP tokens to withdraw proportional amounts of X and Y.
- Enforce minimum swap outputs and withdrawal outputs.
- Enforce maximum deposit amounts.

## Instructions

| Instruction | Purpose |
|---|---|
| `initialize(seed, fee, authority)` | Create the pool configuration, vaults, and LP mint |
| `deposit(amount, max_x, max_y)` | Deposit X and Y to mint the requested LP amount |
| `swap(is_x, amount, min)` | Exchange an input token for the opposite token |
| `withdraw(amount, min_x, min_y)` | Burn LP tokens and redeem both reserve tokens |

For swaps, `is_x = true` means X → Y, and `false` means Y → X.

All token amounts use raw integer units. For a mint with six decimals, `1_000_000` raw units represents one token.

## Accounts and Ownership

The configuration stores the pool seed, token mints, fee, treasury
address, optional authority, lock flag, and PDA bumps.

The configuration PDA controls the pool’s X and Y vaults and is the
LP mint authority. Users authorize transfers from their own token
accounts and burns from their LP accounts.

PDA seeds:

- Configuration: `[b"config", seed.to_le_bytes()]`
- LP mint: `[b"lp", config.key()]`

Vaults are associated token accounts owned by the configuration PDA.

LP tokens represent proportional ownership of the reserves.
Swapping does not mint or burn LP tokens.

## Liquidity Calculations

For the first deposit, both token contributions must be positive.
The initializer establishes the initial reserve ratio, and the
depositor specifies the initial LP amount.

For later deposits:

```text
required token amount =
ceil(reserve × requested LP / existing LP supply)
```

Deposits round up to avoid issuing LP tokens for insufficient payment.

For withdrawals:

```text
returned token amount =
floor(reserve × redeemed LP / existing LP supply)
```

Withdrawals round down to whole raw token units. Intermediate
multiplication uses `u128`, and deposit results are checked before
conversion to `u64`.

## Swaps and Treasury Fees

Swap calculations use the `constant-product-curve` library.

Fees are configured in basis points:

- 100 basis points = 1%
- Valid configured fees are below 10,000 basis points.

The entire configured fee goes to the treasury in the input token.
The treasury owner is set to the initializer during initialization.

```text
fee = floor(input amount × fee / 10,000)
net input = input amount − fee
```

The curve receives the net input with its internal fee set to zero,
preventing a second fee charge.

For example, swapping 10 X with a 1% fee sends:

- 0.1 X to treasury X.
- 9.9 X to the pool.
- The calculated Y output to the swapper.

Treasury accounts are validated against the owner stored in the
configuration. Missing treasury ATAs can be created during a swap,
with the swapping user paying their creation cost.

## Tests

The local test suite has **10 passing tests**:

1. Initializes an empty pool.
2. Deposits initial liquidity.
3. Swaps X for Y and pays the treasury.
4. Swaps Y for X and pays the treasury.
5. Withdraws liquidity and burns LP tokens.
6. Adds liquidity to an existing pool.
7. Rejects excessive slippage without moving tokens.
8. Rejects a zero swap amount without moving tokens.
9. Rejects withdrawing more LP than owned.
10. Rejects deposit limits that are too low.

Tests check reserve changes, user balances, treasury fees, LP balances,
LP supply, and unchanged balances after rejected operations.

The swap tests check input fees and output token movement. They do
not yet independently verify the exact constant-product output formula.

## Build and Run

Run commands from the workspace root.

### Install dependencies

```bash
pnpm install
```

### Build the Solana program

The toolchain used during development was Anchor 0.31.1 with
Solana CLI 2.3.0 and platform-tools v1.51.1.

```bash
cargo build-sbf --tools-version v1.51.1
```

### Generate the IDL and TypeScript types

The workspace uses `resolution = false` in `Anchor.toml`, and tests
supply accounts explicitly through `accountsStrict`.

```bash
mkdir -p target/idl target/types

RUSTUP_TOOLCHAIN=stable anchor idl build \
  --out target/idl/anchor_amm.json \
  --out-ts target/types/anchor_amm.ts
```

### Run local tests

```bash
anchor test --skip-build
```

Anchor starts a local validator, deploys the compiled program, and runs
the TypeScript tests.

After changing Rust code, rebuild before using `--skip-build`.
After changing instruction arguments or account layouts, regenerate
the IDL and TypeScript types too.

## What I Learned

- The difference between token mints, token accounts, and pool configuration.
- How LP tokens represent ownership rather than swap payments.
- How PDA seeds identify accounts and authorize vault transfers.
- How SPL Token transfer, mint, and burn operations differ.
- How to propagate errors instead of using `unwrap()`.
- Why integer precision and rounding affect financial correctness.
- How to test actual balance changes instead of only transaction success.
- Why saving, compiling, and testing are separate steps.

A withdrawal test exposed an incorrect precision argument in the
library’s liquidity calculation. The function expected a scale factor,
while I had treated it as a decimal-place count.

I replaced the liquidity deposit and withdrawal calculations with
direct proportional arithmetic and explicit rounding. An additional
deposit test also caught the old calculation still present in the
saved source file.

## Scope and Limitations

This is an educational implementation, not an audited production AMM.

- All configured swap fees go to the treasury; there is no separate
  LP fee allocation.
- The initial LP supply is selected by the first depositor.
- The tests use six-decimal SPL tokens.
- Tests currently run sequentially and share one pool.
- The program stores authority and lock fields but does not expose
  an instruction to update them.
- The optional library-free CPMM and downtime-mitigation challenges
  are not included.
