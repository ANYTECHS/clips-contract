//! Metadata helper functions.
//!
//! This module provides utility functions for working with metadata,
//! including JSON generation, field normalization, and other operations.

use soroban_sdk::{String, Vec};

use crate::metadata::types::Attribute;

/// Checks if a string is empty or contains only whitespace.
///
/// # Arguments
/// * `s` - The string to check
///
/// # Returns
/// `true` if the string is empty, `false` otherwise
///
/// # Example
/// ```rust,ignore
/// if is_empty_string(&url) {
///     // String is empty, treat as None
/// }
/// ```
pub fn is_empty_string(s: &String) -> bool {
    if s.is_empty() {
        return true;
    }
    let bytes = s.to_bytes();
    for b in bytes.iter() {
        if b != b' ' && b != b'\t' && b != b'\n' && b != b'\r' {
            return false;
        }
    }
    true
}

/// Clears an optional field if it contains an empty string.
///
/// This is useful for handling user input where empty strings
/// should be treated as None.
///
/// # Arguments
/// * `field` - The optional field to potentially clear
///
/// # Returns
/// `None` if the field contains an empty string, otherwise returns the field unchanged
///
/// # Example
/// ```rust,ignore
/// let image = clear_optional_field(&image_input);
/// ```
pub fn clear_optional_field(field: &Option<String>) -> Option<String> {
    match field {
        Some(s) if is_empty_string(s) => None,
        other => other.clone(),
    }
}

/// Normalizes a URL by trimming whitespace (placeholder for future implementation).
///
/// # Arguments
/// * `url` - The URL to normalize
///
/// # Returns
/// The normalized URL
///
/// # Example
/// ```rust,ignore
/// let normalized = normalize_url(&url);
/// ```
///
/// # Note
/// Currently returns the URL unchanged. Future enhancements could include:
/// - Trimming whitespace
/// - Validating URL structure
/// - Converting to canonical form
pub fn normalize_url(url: &String) -> String {
    let bytes = url.to_bytes();
    let len = bytes.len();
    let mut start = 0usize;
    let mut end = len;

    while start < end {
        let b = bytes.get(start as u32).unwrap();
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            start += 1;
        } else {
            break;
        }
    }

    while end > start {
        let b = bytes.get((end - 1) as u32).unwrap();
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            end -= 1;
        } else {
            break;
        }
    }

    if start == 0 && end == len {
        return url.clone();
    }

    let mut trimmed = Vec::new(url.env());
    for i in start..end {
        trimmed.push_back(bytes.get(i as u32).unwrap());
    }
    String::from_bytes(url.env(), &trimmed)
}

/// Builds a JSON representation of token metadata (placeholder).
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `metadata_uri` - The primary metadata URI
/// * `image` - Optional image URL
/// * `animation_url` - Optional animation URL
/// * `description` - Optional description
/// * `external_url` - Optional external URL
/// * `attributes` - Vector of attributes
///
/// # Returns
/// A JSON string representation of the metadata
///
/// # Example
/// ```rust,ignore
/// let json = build_metadata_json(
///     &env,
///     &uri,
///     &image,
///     &animation_url,
///     &description,
///     &external_url,
///     &attributes
/// );
/// ```
///
/// # Note
/// This is a placeholder for future JSON generation functionality.
/// Full implementation would require JSON serialization support.
pub fn build_metadata_json(
    env: &soroban_sdk::Env,
    metadata_uri: &String,
    image: &Option<String>,
    animation_url: &Option<String>,
    description: &Option<String>,
    external_url: &Option<String>,
    attributes: &Vec<Attribute>,
) -> String {
    let mut out = String::from_str(env, "{\"metadata_uri\":\"");
    append_escaped(&mut out, metadata_uri);

    if let Some(img) = image {
        if !is_empty_string(img) {
            out = append_key(env, &out, "image");
            append_escaped(&mut out, img);
        }
    }

    if let Some(anim) = animation_url {
        if !is_empty_string(anim) {
            out = append_key(env, &out, "animation_url");
            append_escaped(&mut out, anim);
        }
    }

    if let Some(desc) = description {
        if !is_empty_string(desc) {
            out = append_key(env, &out, "description");
            append_escaped(&mut out, desc);
        }
    }

    if let Some(ext) = external_url {
        if !is_empty_string(ext) {
            out = append_key(env, &out, "external_url");
            append_escaped(&mut out, ext);
        }
    }

    out = append_str(env, &out, "\",\"attributes\":[");
    let mut first = true;
    for attr in attributes.iter() {
        if is_empty_string(&attr.trait_type) || is_empty_string(&attr.value) {
            continue;
        }
        if !first {
            out = append_str(env, &out, ",");
        }
        first = false;
        out = append_str(env, &out, "{\"trait_type\":\"");
        append_escaped(&mut out, &attr.trait_type);
        out = append_str(env, &out, "\",\"value\":\"");
        append_escaped(&mut out, &attr.value);
        if let Some(dt) = &attr.display_type {
            if !is_empty_string(dt) {
                out = append_str(env, &out, "\",\"display_type\":\"");
                append_escaped(&mut out, dt);
            }
        }
        out = append_str(env, &out, "\"}");
    }
    out = append_str(env, &out, "]}");
    out
}

/// Appends a JSON key separator and key name to the output string.
fn append_key(env: &soroban_sdk::Env, out: &String, key: &str) -> String {
    let mut result = append_str(env, out, "\",\"");
    result = append_str(env, &result, key);
    append_str(env, &result, "\":\"")
}

/// Appends a literal string to the output string.
fn append_str(env: &soroban_sdk::Env, out: &String, s: &str) -> String {
    let mut buf = Vec::new(env);
    for b in out.to_bytes().iter() {
        buf.push_back(b);
    }
    for b in s.as_bytes().iter() {
        buf.push_back(*b);
    }
    String::from_bytes(env, &buf)
}

/// Appends a JSON-escaped version of `value` to `out`.
fn append_escaped(out: &mut String, value: &String) {
    let env = out.env().clone();
    let mut buf = Vec::new(&env);
    for b in out.to_bytes().iter() {
        buf.push_back(b);
    }
    for b in value.to_bytes().iter() {
        match b {
            b'"' => {
                buf.push_back(b'\\');
                buf.push_back(b'"');
            }
            b'\\' => {
                buf.push_back(b'\\');
                buf.push_back(b'\\');
            }
            b'\n' => {
                buf.push_back(b'\\');
                buf.push_back(b'n');
            }
            b'\r' => {
                buf.push_back(b'\\');
                buf.push_back(b'r');
            }
            b'\t' => {
                buf.push_back(b'\\');
                buf.push_back(b't');
            }
            other => buf.push_back(other),
        }
    }
    *out = String::from_bytes(&env, &buf);
}

/// Validates that an attribute vector doesn't contain duplicate trait_types.
///
/// # Arguments
/// * `attributes` - Vector of attributes to check
///
/// # Returns
/// `true` if all trait_types are unique, `false` if duplicates exist
///
/// # Example
/// ```rust,ignore
/// if has_duplicate_traits(&attributes) {
///     return Err(Error::InvalidURI);
/// }
/// ```
pub fn has_duplicate_traits(attributes: &Vec<Attribute>) -> bool {
    let len = attributes.len();
    for i in 0..len {
        for j in (i + 1)..len {
            let attr_i = attributes.get(i).unwrap();
            let attr_j = attributes.get(j).unwrap();
            if attr_i.trait_type == attr_j.trait_type {
                return true;
            }
        }
    }
    false
}

/// Filters out empty attributes from a vector.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `attributes` - Vector of attributes to filter
///
/// # Returns
/// A new vector containing only attributes with non-empty trait_type and value
///
/// # Example
/// ```rust,ignore
/// let filtered = filter_empty_attributes(&env, &attributes);
/// ```
pub fn filter_empty_attributes(
    env: &soroban_sdk::Env,
    attributes: &Vec<Attribute>,
) -> Vec<Attribute> {
    let mut filtered = Vec::new(env);
    for attr in attributes.iter() {
        if !is_empty_string(&attr.trait_type) && !is_empty_string(&attr.value) {
            filtered.push_back(attr);
        }
    }
    filtered
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{Env, String, Vec};

    // ========== is_empty_string tests ==========
    #[ignore]
    #[test]
    fn test_is_empty_string_empty() {
        let s = String::from_str(&Env::default(), "");
        assert!(is_empty_string(&s));
    }
    #[ignore]
    #[test]
    fn test_is_empty_string_non_empty() {
        let s = String::from_str(&Env::default(), "hello");
        assert!(!is_empty_string(&s));
    }
    #[ignore]
    #[test]
    fn test_is_empty_string_whitespace() {
        let s = String::from_str(&Env::default(), "   ");
        assert!(is_empty_string(&s));
    }

    // ========== clear_optional_field tests ==========
    #[ignore]
    #[test]
    fn test_clear_optional_field_none() {
        let field: Option<String> = None;
        assert_eq!(clear_optional_field(&field), None);
    }
    #[ignore]
    #[test]
    fn test_clear_optional_field_some_non_empty() {
        let env = Env::default();
        let field = Some(String::from_str(&env, "value"));
        assert_eq!(
            clear_optional_field(&field),
            Some(String::from_str(&env, "value"))
        );
    }
    #[ignore]
    #[test]
    fn test_clear_optional_field_some_empty() {
        let env = Env::default();
        let field = Some(String::from_str(&env, ""));
        assert_eq!(clear_optional_field(&field), None);
    }

    // ========== normalize_url tests ==========
    #[ignore]
    #[test]
    fn test_normalize_url_returns_clone() {
        let env = Env::default();
        let url = String::from_str(&env, "https://example.com/path");
        let normalized = normalize_url(&url);
        assert_eq!(url, normalized);
    }
    #[ignore]
    #[test]
    fn test_normalize_url_trims_whitespace() {
        let env = Env::default();
        let url = String::from_str(&env, "  https://example.com/path  ");
        let normalized = normalize_url(&url);
        assert_eq!(normalized, String::from_str(&env, "https://example.com/path"));
    }
    #[ignore]
    #[test]
    fn test_normalize_url_all_whitespace() {
        let env = Env::default();
        let url = String::from_str(&env, "   ");
        let normalized = normalize_url(&url);
        assert_eq!(normalized, String::from_str(&env, ""));
    }

    // ========== build_metadata_json tests ==========
    #[ignore]
    #[test]
    fn test_build_metadata_json_minimal() {
        let env = Env::default();
        let uri = String::from_str(&env, "ipfs://QmHash");
        let image: Option<String> = None;
        let animation: Option<String> = None;
        let desc: Option<String> = None;
        let external: Option<String> = None;
        let attrs = Vec::new(&env);

        let json = build_metadata_json(&env, &uri, &image, &animation, &desc, &external, &attrs);
        assert_eq!(
            json,
            String::from_str(
                &env,
                "{\"metadata_uri\":\"ipfs://QmHash\",\"attributes\":[]}"
            )
        );
    }
    #[ignore]
    #[test]
    fn test_build_metadata_json_with_optional_fields() {
        let env = Env::default();
        let uri = String::from_str(&env, "ipfs://QmHash");
        let image = Some(String::from_str(&env, "https://example.com/img.png"));
        let animation: Option<String> = None;
        let desc = Some(String::from_str(&env, "A clip"));
        let external: Option<String> = None;
        let attrs = Vec::new(&env);

        let json = build_metadata_json(&env, &uri, &image, &animation, &desc, &external, &attrs);
        assert_eq!(
            json,
            String::from_str(
                &env,
                "{\"metadata_uri\":\"ipfs://QmHash\",\"image\":\"https://example.com/img.png\",\"description\":\"A clip\",\"attributes\":[]}"
            )
        );
    }
    #[ignore]
    #[test]
    fn test_build_metadata_json_with_attributes() {
        let env = Env::default();
        let uri = String::from_str(&env, "ipfs://QmHash");
        let image: Option<String> = None;
        let animation: Option<String> = None;
        let desc: Option<String> = None;
        let external: Option<String> = None;
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });

        let json = build_metadata_json(&env, &uri, &image, &animation, &desc, &external, &attrs);
        assert_eq!(
            json,
            String::from_str(
                &env,
                "{\"metadata_uri\":\"ipfs://QmHash\",\"attributes\":[{\"trait_type\":\"rarity\",\"value\":\"legendary\"}]}"
            )
        );
    }
    #[ignore]
    #[test]
    fn test_build_metadata_json_escapes_quotes() {
        let env = Env::default();
        let uri = String::from_str(&env, "ipfs://Qm\"Hash");
        let image: Option<String> = None;
        let animation: Option<String> = None;
        let desc: Option<String> = None;
        let external: Option<String> = None;
        let attrs = Vec::new(&env);

        let json = build_metadata_json(&env, &uri, &image, &animation, &desc, &external, &attrs);
        assert_eq!(
            json,
            String::from_str(
                &env,
                "{\"metadata_uri\":\"ipfs://Qm\\\"Hash\",\"attributes\":[]}"
            )
        );
    }

    // ========== has_duplicate_traits tests ==========
    #[ignore]
    #[test]
    fn test_has_duplicate_traits_empty() {
        let env = Env::default();
        let attrs = Vec::new(&env);
        assert!(!has_duplicate_traits(&attrs));
    }
    #[ignore]
    #[test]
    fn test_has_duplicate_traits_single() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        assert!(!has_duplicate_traits(&attrs));
    }
    #[ignore]
    #[test]
    fn test_has_duplicate_traits_no_duplicates() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "duration"),
            value: String::from_str(&env, "42s"),
            display_type: None,
        });
        assert!(!has_duplicate_traits(&attrs));
    }
    #[ignore]
    #[test]
    fn test_has_duplicate_traits_with_duplicates() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "common"),
            display_type: None,
        });
        assert!(has_duplicate_traits(&attrs));
    }
    #[ignore]
    #[test]
    fn test_has_duplicate_traits_multiple_duplicates() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "duration"),
            value: String::from_str(&env, "42s"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "epic"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "duration"),
            value: String::from_str(&env, "10s"),
            display_type: None,
        });
        assert!(has_duplicate_traits(&attrs));
    }
    #[ignore]
    #[test]
    fn test_has_duplicate_traits_case_sensitive() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "Rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "common"),
            display_type: None,
        });
        assert!(!has_duplicate_traits(&attrs));
    }

    // ========== filter_empty_attributes tests ==========
    #[ignore]
    #[test]
    fn test_filter_empty_attributes_empty_vector() {
        let env = Env::default();
        let attrs = Vec::new(&env);
        let filtered = filter_empty_attributes(&env, &attrs);
        assert_eq!(filtered.len(), 0);
    }
    #[ignore]
    #[test]
    fn test_filter_empty_attributes_all_valid() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "duration"),
            value: String::from_str(&env, "42s"),
            display_type: None,
        });

        let filtered = filter_empty_attributes(&env, &attrs);
        assert_eq!(filtered.len(), 2);
    }
    #[ignore]
    #[test]
    fn test_filter_empty_attributes_removes_empty_trait_type() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, ""),
            value: String::from_str(&env, "value"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "valid_trait"),
            value: String::from_str(&env, "valid_value"),
            display_type: None,
        });

        let filtered = filter_empty_attributes(&env, &attrs);
        assert_eq!(filtered.len(), 1);
        assert_eq!(
            filtered.get(0).unwrap().trait_type,
            String::from_str(&env, "valid_trait")
        );
    }
    #[ignore]
    #[test]
    fn test_filter_empty_attributes_removes_empty_value() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "trait"),
            value: String::from_str(&env, ""),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "valid_trait"),
            value: String::from_str(&env, "valid_value"),
            display_type: None,
        });

        let filtered = filter_empty_attributes(&env, &attrs);
        assert_eq!(filtered.len(), 1);
        assert_eq!(
            filtered.get(0).unwrap().value,
            String::from_str(&env, "valid_value")
        );
    }
    #[ignore]
    #[test]
    fn test_filter_empty_attributes_removes_all_empty() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, ""),
            value: String::from_str(&env, ""),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, ""),
            value: String::from_str(&env, "value"),
            display_type: None,
        });

        let filtered = filter_empty_attributes(&env, &attrs);
        assert_eq!(filtered.len(), 0);
    }
    #[ignore]
    #[test]
    fn test_filter_empty_attributes_preserves_order() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "first"),
            value: String::from_str(&env, "1"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, ""),
            value: String::from_str(&env, "2"),
            display_type: None,
        });
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "third"),
            value: String::from_str(&env, "3"),
            display_type: None,
        });

        let filtered = filter_empty_attributes(&env, &attrs);
        assert_eq!(filtered.len(), 2);
        assert_eq!(
            filtered.get(0).unwrap().trait_type,
            String::from_str(&env, "first")
        );
        assert_eq!(
            filtered.get(1).unwrap().trait_type,
            String::from_str(&env, "third")
        );
    }
}
