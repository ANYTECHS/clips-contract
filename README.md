# ClipCash Soroban Contracts

ClipCash's Soroban smart contract workspace. The `clips_nft` crate contains
the NFT contract and its supporting modules.

## Requirements

- Rust and Cargo
- Stellar CLI (Soroban contract tooling):

  ```sh
  cargo install --locked stellar-cli
  ```

## Build and test

From the repository root:

```sh
cargo build --workspace
cargo test --workspace
```

The workspace pins `soroban-sdk` to `25.3.1`. Contract implementation lives in
[`clips_nft/src/lib.rs`](clips_nft/src/lib.rs); see
[`contracts/README.md`](contracts/README.md) for the contract interface.
