# Pinocchio SOL Vault

Same vault idea as the Anchor project, implemented with [Pinocchio](https://github.com/anza-xyz/pinocchio) (`no_std`, manual account checks, tiny CU footprint).

## Layout

- `src/lib.rs` — entrypoint + instruction routing
- `src/state.rs` — `VaultState` account layout
- `src/instructions/` — initialize / deposit / withdraw / close
- `src/error.rs` — custom errors

## Discriminators

| Byte | Instruction |
|------|-------------|
| 0 | Initialize |
| 1 | Deposit (+ 8-byte LE amount) |
| 2 | Withdraw (+ 8-byte LE amount) |
| 3 | Close |

PDAs match the Anchor vault: `["state", owner]` and `["vault", owner]`.
