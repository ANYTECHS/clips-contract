# ClipCash Error Catalog

Contract errors use a single `clips_nft::types::Error` enum. The enum discriminant is the on-chain error code; the same standardized name and category are published through `clips_nft::error_infrastructure`.

## Naming convention

See [Error Naming Convention](error-naming-convention.md) for the full contributor guide covering names, codes, descriptions, categories and documentation.

- Use `PascalCase` and describe the failed invariant, not the implementation.
- State errors describe lifecycle state: `AlreadyBurned`, `AlreadyFrozen`, `AlreadyUnfrozen`, and `InvalidLifecycleTransition`.
- Authorization errors describe permission: `UnauthorizedTransfer`, `OperatorNotApproved`, `ApprovalNotFound`, and `ApprovalAlreadyExists`.
- Recipient errors describe an unusable destination address: `InvalidRecipient`.
- Transfer-state errors describe an unusable token or ownership record: `InvalidTransferState`, `MissingOwner`, and `InvalidOwnershipState`. `InvalidTransferState` carries a reason variant covering burned NFTs, frozen NFTs, missing owners, invalid ownership state, and inactive tokens.
- Batch errors describe the request as a whole: `EmptyBatch`, `BatchTooLarge`, `InvalidBatchRequest`, and `DuplicateToken`.

## Code allocation

| Range | Category |
| --- | --- |
| 200–204 | Initialization |
| 210–214 | Configuration |
| 220–225 | Validation |
| 230–231 | Core storage and ownership |
| 240–242 | Transfer recipient and frozen-token validation (`InvalidRecipient` = 240) |
| 250 | Minting |
| 260–263 | NFT lifecycle |
| 270–273 | Approval and transfer authorization (`ApprovalAlreadyExists` in this range) |
| 280–284 | Transfer state (`InvalidTransferState` with reason variants in this range) |
| 290–293 | Batch transfers |
| 300 | Payment validation (`InsufficientPayment`) |
| 301 | Payment asset validation (`UnsupportedAsset`) |

Every registry entry has one unique name, one unique code, a module, and a description. Call `error_infrastructure::error_code`, `error_infrastructure::name_for`, and `error_catalog::categorize_by_code` instead of duplicating code mappings in integrations.

## Payment errors

Payment errors are returned by the marketplace and royalty payment paths.

| Code | Name | Category | Description |
| --- | --- | --- | --- |
| 300 | `InsufficientPayment` | Validation | The buyer did not provide sufficient funds for the NFT purchase; the expected amount is included where supported. |
| 301 | `UnsupportedAsset` | Validation | The payment asset is not supported for the marketplace or royalty operation. |

## Mint and royalty errors

| Code | Name | Category | Description |
| --- | --- | --- | --- |
| 310 | `ClipAlreadyMinted` | Validation | The clip has already been minted and cannot be minted again. |
| 311 | `InvalidRoyalty` | Royalty | The royalty exceeds the configured maximum. |
| 312 | `UnauthorizedMint` | Authorization | The caller is not allowed to mint. |
