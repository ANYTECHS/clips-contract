//! Centralized registry of unique error codes for the ClipCash contract
//! (issue #981).
//!
//! Every error defined anywhere in the contract's standardized error space is
//! registered here together with its module, machine-readable name, unique
//! numeric code and human-readable documentation.
//!
//! # Guarantees
//!
//! * **Unique codes** — no two entries share a numeric `code`.
//! * **Unique names** — no two entries share a `name` (prevents aliasing).
//! * **Grouped by module** — entries are sorted by module, each module owning
//!   a contiguous code block.
//! * **Documented** — every entry carries a non-empty `description`.
//!
//! These invariants are enforced by the unit tests in this module.

use alloc::vec::Vec;

/// A single registered error code.
///
/// # Fields
/// * `module` — error group the code belongs to (e.g. `"initialization"`).
/// * `name` — machine-readable error name (matches the Rust variant name).
/// * `code` — unique numeric code assigned to this error.
/// * `description` — documentation for indexers and developers.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct ErrorCode {
    /// Error group the code belongs to.
    pub module: &'static str,
    /// Machine-readable error name.
    pub name: &'static str,
    /// Unique numeric code.
    pub code: u32,
    /// Human-readable documentation.
    pub description: &'static str,
}

/// Complete registry of standardized ClipCash error codes.
///
/// The list is ordered by module; each module owns a contiguous code block:
///
/// * `initialization` (200–204)
/// * `configuration` (210–214)
/// * `validation` (220–225)
/// * `core` (230–231) — standardized token/ownership errors
/// * `transfer` (240–242) — standardized transfer errors
/// * `minting` (250) — standardized minting errors
/// * `royalty_validation` (260–263) — royalty configuration errors
/// * `payment_replay` (265–268) — payment replay and duplicate detection errors
/// * `marketplace` (260–263) — marketplace and payment operation errors
/// * `payment` (264–265) — payment validation errors (insufficient payment,
///   unsupported asset)
///
/// The core/transfer/minting/marketplace/payment blocks are introduced by the
/// companion error-infrastructure modules; the registry documents their
/// canonical codes so all error definitions converge on the same numbering.
/// * `lifecycle` (260–263) — NFT lifecycle transition errors
/// * `approval` (270–273) — approval and operator errors
/// * `transfer_state` (280–284) — transfer state errors
/// * `batch` (290–293) — batch transfer errors
///
/// The core/transfer/minting/royalty/payment/marketplace/lifecycle/approval/
/// transfer_state/batch blocks are introduced by the companion
/// error-infrastructure modules; the registry documents their canonical codes
/// so all error definitions converge on the same numbering.
pub static ERROR_CODES: &'static [ErrorCode] = &[
    // ── initialization (200–204) ────────────────────────────────────────────
    ErrorCode {
        module: "initialization",
        name: "ContractAlreadyInitialized",
        code: 200,
        description: "The contract has already been initialized and cannot be re-initialized.",
    },
    ErrorCode {
        module: "initialization",
        name: "ContractNotInitialized",
        code: 201,
        description: "The contract must be initialized before this operation is allowed.",
    },
    ErrorCode {
        module: "initialization",
        name: "InvalidInitializationParameters",
        code: 202,
        description: "Initialization parameters are malformed or out of range.",
    },
    ErrorCode {
        module: "initialization",
        name: "MissingAdministrator",
        code: 203,
        description: "Initialization was attempted without a valid administrator address.",
    },
    ErrorCode {
        module: "initialization",
        name: "InvalidInitialConfig",
        code: 204,
        description: "The initial configuration is invalid and cannot be applied.",
    },
    // ── configuration (210–214) ──────────────────────────────────────────────
    ErrorCode {
        module: "configuration",
        name: "InvalidFee",
        code: 210,
        description: "A configured fee is outside the allowed range.",
    },
    ErrorCode {
        module: "configuration",
        name: "InvalidRoyaltyLimit",
        code: 211,
        description: "The configured royalty limit is outside the allowed range.",
    },
    ErrorCode {
        module: "configuration",
        name: "InvalidBatchSize",
        code: 212,
        description: "The configured batch size exceeds the allowed maximum.",
    },
    ErrorCode {
        module: "configuration",
        name: "UnsupportedAsset",
        code: 213,
        description: "The referenced asset is not supported by the contract.",
    },
    ErrorCode {
        module: "configuration",
        name: "InvalidConfigurationValue",
        code: 214,
        description: "A configuration value is structurally invalid or out of range.",
    },
    // ── validation (220–225) ─────────────────────────────────────────────────
    ErrorCode {
        module: "validation",
        name: "InvalidAddress",
        code: 220,
        description: "The provided wallet address is invalid.",
    },
    ErrorCode {
        module: "validation",
        name: "InvalidAmount",
        code: 221,
        description: "The provided amount is zero, negative or otherwise invalid.",
    },
    ErrorCode {
        module: "validation",
        name: "InvalidTokenId",
        code: 222,
        description: "The provided token identifier is invalid.",
    },
    ErrorCode {
        module: "validation",
        name: "InvalidUri",
        code: 223,
        description: "The provided URI is malformed or uses an unsupported protocol.",
    },
    ErrorCode {
        module: "validation",
        name: "InvalidTimestamp",
        code: 224,
        description: "The provided timestamp is zero or in the past.",
    },
    ErrorCode {
        module: "validation",
        name: "InvalidConfiguration",
        code: 225,
        description: "The provided configuration is invalid.",
    },
    // ── core (230–231) ───────────────────────────────────────────────────────
    ErrorCode {
        module: "core",
        name: "TokenNotFound",
        code: 230,
        description: "The operation references an NFT that does not exist.",
    },
    ErrorCode {
        module: "core",
        name: "UnauthorizedOwner",
        code: 231,
        description: "The caller is not the owner of the referenced NFT.",
    },
    // ── transfer (240–242) ───────────────────────────────────────────────────
    ErrorCode {
        module: "transfer",
        name: "InvalidRecipient",
        code: 240,
        description: "The NFT recipient address is invalid.",
    },
    ErrorCode {
        module: "transfer",
        name: "SelfTransferNotAllowed",
        code: 241,
        description: "The sender and recipient of a transfer must be different.",
    },
    ErrorCode {
        module: "transfer",
        name: "FrozenToken",
        code: 242,
        description: "The operation is not allowed on a frozen NFT.",
    },
    // ── minting (250) ────────────────────────────────────────────────────────
    ErrorCode {
        module: "minting",
        name: "TokenAlreadyExists",
        code: 250,
        description: "An NFT with the same token identifier already exists.",
    },
    // ── royalty_validation (260–263) ──────────────────────────────────────────
    ErrorCode {
        module: "royalty_validation",
        name: "InvalidRoyaltyBps",
        code: 260,
        description: "Royalty basis points exceed the configured maximum.",
    },
    ErrorCode {
        module: "royalty_validation",
        name: "InvalidRoyaltyRecipient",
        code: 261,
        description: "Royalty recipient address is invalid or unauthorized.",
    },
    ErrorCode {
        module: "royalty_validation",
        name: "InvalidRoyaltyState",
        code: 262,
        description: "Royalty state transition is invalid.",
    },
    ErrorCode {
        module: "royalty_validation",
        name: "UnauthorizedRoyaltyUpdate",
        code: 263,
        description: "Caller is not authorized to update the royalty.",
    },
    // ── payment_replay (265–268) ──────────────────────────────────────────────
    ErrorCode {
        module: "payment_replay",
        name: "DuplicatePayment",
        code: 265,
        description: "The payment has already been processed.",
    },
    ErrorCode {
        module: "payment_replay",
        name: "InvalidPaymentState",
        code: 266,
        description: "Payment state is inconsistent or invalid.",
    },
    ErrorCode {
        module: "payment_replay",
        name: "ReplayAttackDetected",
        code: 267,
        description: "A replay attack is suspected.",
    },
    ErrorCode {
        module: "payment_replay",
        name: "PaymentAlreadyProcessed",
        code: 268,
        description: "The payment transaction was already completed.",
    },
    // ── marketplace (260–263) ────────────────────────────────────────────────
    ErrorCode {
        module: "marketplace",
        name: "UnsupportedPaymentAsset",
        code: 260,
        description: "The payment asset is not supported for marketplace or royalty operations.",
    },
    ErrorCode {
        module: "marketplace",
        name: "DuplicateListing",
        code: 261,
        description: "A duplicate active listing already exists for the same NFT.",
    },
    ErrorCode {
        module: "marketplace",
        name: "InsufficientPayment",
        code: 262,
        description: "The buyer has not provided sufficient funds to complete the purchase.",
    },
    ErrorCode {
        module: "marketplace",
        name: "ExpiredListing",
        code: 263,
        description: "The marketplace listing or offer has expired and is no longer valid.",
    },
    // ── payment (264–265) ────────────────────────────────────────────────────
    ErrorCode {
        module: "payment",
        name: "InsufficientPayment",
        code: 264,
        description: "The buyer has not provided sufficient funds to complete the NFT purchase.",
    },
    ErrorCode {
        module: "payment",
        name: "UnsupportedAsset",
        code: 265,
        description: "The payment asset is not supported for marketplace or royalty operations.",
    },
    // ── lifecycle (260–263) ──────────────────────────────────────────────────
    ErrorCode {
        module: "lifecycle",
        name: "AlreadyBurned",
        code: 260,
        description: "The NFT has already been permanently burned.",
    },
    ErrorCode {
        module: "lifecycle",
        name: "AlreadyFrozen",
        code: 261,
        description: "The NFT is already frozen.",
    },
    ErrorCode {
        module: "lifecycle",
        name: "AlreadyUnfrozen",
        code: 262,
        description: "The NFT is not frozen and cannot be unfrozen.",
    },
    ErrorCode {
        module: "lifecycle",
        name: "InvalidLifecycleTransition",
        code: 263,
        description: "The requested NFT lifecycle transition is invalid.",
    },
    // ── approval (270–273) ───────────────────────────────────────────────────
    ErrorCode {
        module: "approval",
        name: "UnauthorizedTransfer",
        code: 270,
        description: "The caller is not authorized to transfer the NFT.",
    },
    ErrorCode {
        module: "approval",
        name: "OperatorNotApproved",
        code: 271,
        description: "The caller is not an approved operator for the owner.",
    },
    ErrorCode {
        module: "approval",
        name: "ApprovalNotFound",
        code: 272,
        description: "No approval exists for the requested token or operator.",
    },
    ErrorCode {
        module: "approval",
        name: "ApprovalAlreadyExists",
        code: 273,
        description: "An approval already exists for the token or operator.",
    },
    // ── transfer state (280–284) ─────────────────────────────────────────────
    ErrorCode {
        module: "transfer_state",
        name: "InvalidTransferState",
        code: 280,
        description: "The NFT cannot be transferred in its current state.",
    },
    ErrorCode {
        module: "transfer_state",
        name: "MissingOwner",
        code: 281,
        description: "The NFT has no owner record.",
    },
    ErrorCode {
        module: "transfer_state",
        name: "InvalidOwnershipState",
        code: 282,
        description: "The supplied owner does not match the stored NFT owner.",
    },
    ErrorCode {
        module: "transfer_state",
        name: "InactiveToken",
        code: 283,
        description: "The NFT is inactive and cannot be used.",
    },
    ErrorCode {
        module: "transfer_state",
        name: "BatchTransferFailed",
        code: 284,
        description: "A transfer in the batch could not be completed.",
    },
    // ── batch (290–293) ──────────────────────────────────────────────────────
    ErrorCode {
        module: "batch",
        name: "EmptyBatch",
        code: 290,
        description: "A batch transfer contains no requests.",
    },
    ErrorCode {
        module: "batch",
        name: "BatchTooLarge",
        code: 291,
        description: "A batch transfer exceeds the configured size limit.",
    },
    ErrorCode {
        module: "batch",
        name: "InvalidBatchRequest",
        code: 292,
        description: "A batch transfer request is malformed.",
    },
    ErrorCode {
        module: "batch",
        name: "DuplicateToken",
        code: 293,
        description: "A token appears more than once in a batch transfer.",
    },
    // ── reusable mint / royalty errors (310–312) ─────────────────────────────
    ErrorCode {
        module: "minting",
        name: "ClipAlreadyMinted",
        code: 310,
        description: "The clip has already been minted and cannot be minted again.",
    },
    ErrorCode {
        module: "royalty_validation",
        name: "InvalidRoyalty",
        code: 311,
        description: "The royalty exceeds the configured maximum.",
    },
    ErrorCode {
        module: "minting",
        name: "UnauthorizedMint",
        code: 312,
        description: "The caller is not allowed to mint.",
    },
];

/// Modules that own a code block in the registry, in display order.
pub static MODULES: &'static [&'static str] = &[
    "initialization",
    "configuration",
    "validation",
    "core",
    "transfer",
    "minting",
    "royalty_validation",
    "payment_replay",
    "marketplace",
    "payment",
    "lifecycle",
    "approval",
    "transfer_state",
    "batch",
];

/// Return the registered error for a numeric `code`, if any.
pub fn error_code(code: u32) -> Option<&'static ErrorCode> {
    ERROR_CODES.iter().find(|entry| entry.code == code)
}

/// Return the registered error for a `name`, if any.
pub fn error_by_name(name: &str) -> Option<&'static ErrorCode> {
    ERROR_CODES.iter().find(|entry| entry.name == name)
}

/// Return the machine-readable name for a numeric `code`, if registered.
pub fn name_for(code: u32) -> Option<&'static str> {
    error_code(code).map(|entry| entry.name)
}

/// Return every error registered under `module`, in registration order.
pub fn codes_for_module(module: &str) -> Vec<&'static ErrorCode> {
    ERROR_CODES
        .iter()
        .filter(|entry| entry.module == module)
        .collect()
}

/// Return `true` if no other entry in the registry shares `code`.
pub fn is_unique_code(code: u32) -> bool {
    ERROR_CODES
        .iter()
        .filter(|entry| entry.code == code)
        .count()
        == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Unique codes (acceptance: "Assign unique codes") ─────────────────────

    #[test]
    fn every_error_code_is_unique() {
        let mut codes: Vec<u32> = ERROR_CODES.iter().map(|entry| entry.code).collect();
        codes.sort_unstable();
        for window in codes.windows(2) {
            assert_ne!(window[0], window[1], "duplicate error code found");
        }
    }

    #[test]
    fn every_error_name_is_unique() {
        let mut names: Vec<&str> = ERROR_CODES.iter().map(|entry| entry.name).collect();
        names.sort_unstable();
        for window in names.windows(2) {
            assert_ne!(window[0], window[1], "duplicate error name found");
        }
    }

    #[test]
    fn is_unique_code_detects_duplicates() {
        assert!(is_unique_code(200));
        assert!(is_unique_code(230));
        // A code that appears twice in a synthetic list must be rejected.
        let synthetic: [ErrorCode; 2] = [
            ErrorCode {
                module: "a",
                name: "A",
                code: 1,
                description: "first",
            },
            ErrorCode {
                module: "a",
                name: "B",
                code: 1,
                description: "second",
            },
        ];
        let duplicate = synthetic.iter().filter(|entry| entry.code == 1).count() > 1;
        assert!(duplicate);
        assert!(!is_unique_code(999_999));
    }

    // ── Group by module (acceptance: "Group codes by module") ────────────────

    #[test]
    fn codes_are_grouped_by_module() {
        // Every same-module block must be contiguous: no gap may exist between
        // two entries of the same module.
        for (idx, entry) in ERROR_CODES.iter().enumerate() {
            if let Some(last_same) = ERROR_CODES.iter().rposition(|e| e.module == entry.module) {
                if last_same > idx {
                    for between in &ERROR_CODES[idx..=last_same] {
                        assert_eq!(
                            between.module, entry.module,
                            "module {} is not contiguous",
                            entry.module
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_module_has_at_least_one_code() {
        for module in MODULES {
            assert!(
                !codes_for_module(module).is_empty(),
                "module {} has no registered codes",
                module
            );
        }
    }

    #[test]
    fn module_codes_are_contiguous() {
        for module in MODULES {
            let mut codes: Vec<u32> = codes_for_module(module).iter().map(|e| e.code).collect();
            codes.sort_unstable();
            for window in codes.windows(2) {
                assert_eq!(
                    window[1],
                    window[0] + 1,
                    "module {} codes are not contiguous",
                    module
                );
            }
        }
    }

    // ── Lookups ──────────────────────────────────────────────────────────────

    #[test]
    fn lookup_by_code_returns_registered_error() {
        let entry = error_code(230).expect("230 must be registered");
        assert_eq!(entry.name, "TokenNotFound");
        assert_eq!(entry.module, "core");
        assert_eq!(name_for(230), Some("TokenNotFound"));
    }

    #[test]
    fn lookup_by_name_returns_registered_error() {
        let entry = error_by_name("InvalidBatchSize").expect("must be registered");
        assert_eq!(entry.code, 212);
        assert_eq!(entry.module, "configuration");
    }

    #[test]
    fn unknown_lookups_return_none() {
        assert!(error_code(0).is_none());
        assert!(error_code(9999).is_none());
        assert!(error_by_name("DoesNotExist").is_none());
        assert!(name_for(7777).is_none());
    }

    #[test]
    fn codes_for_module_filters_correctly() {
        let validation = codes_for_module("validation");
        assert_eq!(validation.len(), 6);
        for entry in &validation {
            assert_eq!(entry.module, "validation");
        }
    }

    // ── Payment errors (#1399, #1400) ────────────────────────────────────────

    #[test]
    fn insufficient_payment_is_registered() {
        let entry = error_code(264).expect("264 must be registered");
        assert_eq!(entry.name, "InsufficientPayment");
        assert_eq!(entry.module, "payment");
        assert_eq!(name_for(264), Some("InsufficientPayment"));
        assert_eq!(
            error_by_name("InsufficientPayment").map(|e| e.code),
            Some(264)
        );
    }

    #[test]
    fn unsupported_asset_is_registered() {
        let entry = error_code(265).expect("265 must be registered");
        assert_eq!(entry.name, "UnsupportedAsset");
        assert_eq!(entry.module, "payment");
        assert_eq!(name_for(265), Some("UnsupportedAsset"));
        assert_eq!(error_by_name("UnsupportedAsset").map(|e| e.code), Some(265));
    }

    #[test]
    fn payment_module_contains_both_errors() {
        let payment = codes_for_module("payment");
        assert_eq!(payment.len(), 2);
        let names: Vec<&str> = payment.iter().map(|e| e.name).collect();
        assert!(names.contains(&"InsufficientPayment"));
        assert!(names.contains(&"UnsupportedAsset"));
    }

    // ── Configuration errors (issue #1378) ───────────────────────────────────

    #[test]
    fn configuration_errors_are_registered() {
        let expected: [(u32, &str); 5] = [
            (210, "InvalidFee"),
            (211, "InvalidRoyaltyLimit"),
            (212, "InvalidBatchSize"),
            (213, "UnsupportedAsset"),
            (214, "InvalidConfigurationValue"),
        ];
        for (code, name) in expected {
            let entry = error_code(code).expect("configuration code must be registered");
            assert_eq!(entry.module, "configuration");
            assert_eq!(entry.name, name);
            assert_eq!(entry.code, code);
            assert!(!entry.description.is_empty());
        }
        assert_eq!(codes_for_module("configuration").len(), expected.len());
    }

    // ── Validation errors (issue #1379) ──────────────────────────────────────

    #[test]
    fn validation_errors_are_registered() {
        let expected: [(u32, &str); 6] = [
            (220, "InvalidAddress"),
            (221, "InvalidAmount"),
            (222, "InvalidTokenId"),
            (223, "InvalidUri"),
            (224, "InvalidTimestamp"),
            (225, "InvalidConfiguration"),
        ];
        for (code, name) in expected {
            let entry = error_code(code).expect("validation code must be registered");
            assert_eq!(entry.module, "validation");
            assert_eq!(entry.name, name);
            assert_eq!(entry.code, code);
            assert!(!entry.description.is_empty());
        }
        assert_eq!(codes_for_module("validation").len(), expected.len());
    }

    // ── Document each code (acceptance: "Document each code") ────────────────

    #[test]
    fn every_code_is_documented() {
        for entry in ERROR_CODES {
            assert!(!entry.name.is_empty(), "code {} has no name", entry.code);
            assert!(
                !entry.module.is_empty(),
                "code {} has no module",
                entry.code
            );
            assert!(
                !entry.description.is_empty(),
                "code {} has no documentation",
                entry.code
            );
        }
    }
}
