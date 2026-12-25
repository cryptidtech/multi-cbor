//! Configuration for CBOR deserialization limits and security settings.

/// Configuration for CBOR deserializer to prevent `DoS` attacks.
///
/// This struct provides configurable limits for deserialization to protect against
/// malicious inputs that could consume excessive memory or CPU resources.
///
/// # Examples
///
/// ```
/// use multi_cbor::config::DeserializerConfig;
///
/// let config = DeserializerConfig::default()
///     .max_array_size(1000)
///     .max_map_size(500)
///     .max_recursion_depth(64);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct DeserializerConfig {
    /// Maximum number of elements allowed in an array
    max_array_size: Option<usize>,
    /// Maximum number of key-value pairs allowed in a map
    max_map_size: Option<usize>,
    /// Maximum recursion depth for nested structures
    max_recursion_depth: u8,
    /// Maximum number of iterations for indefinite-length structures
    max_indefinite_iterations: Option<usize>,
    /// Maximum length in bytes of a single `bytes` or `text` item
    max_bytes_len: Option<usize>,
    /// Maximum total input in bytes consumed by one deserializer
    max_total_input: Option<usize>,
    /// Maximum aggregate number of elements across all arrays and maps
    max_total_elements: Option<usize>,
    /// Whether only canonical (RFC 8949 Appendix II) encodings are accepted
    canonical: bool,
}

impl Default for DeserializerConfig {
    /// Creates a default configuration with reasonable limits.
    ///
    /// Default limits:
    /// - Max array size: 100,000 elements
    /// - Max map size: 100,000 key-value pairs
    /// - Max recursion depth: 128 levels
    /// - Max indefinite iterations: 100,000
    /// - Max bytes/text length: 8 MiB
    /// - Max total input: 64 MiB
    /// - Max total elements: 10,000,000
    /// - Canonical (strict RFC 8949) encodings only
    fn default() -> Self {
        Self {
            max_array_size: Some(100_000),
            max_map_size: Some(100_000),
            max_recursion_depth: 128,
            max_indefinite_iterations: Some(100_000),
            max_bytes_len: Some(8 * 1024 * 1024),
            max_total_input: Some(64 * 1024 * 1024),
            max_total_elements: Some(10_000_000),
            canonical: true,
        }
    }
}

impl DeserializerConfig {
    /// Creates a new configuration with no limits (use with caution).
    ///
    /// This is potentially dangerous as it allows unbounded resource consumption.
    /// Only use this when you have full control over the input data.
    #[must_use]
    pub const fn unlimited() -> Self {
        Self {
            max_array_size: None,
            max_map_size: None,
            max_recursion_depth: 255,
            max_indefinite_iterations: None,
            max_bytes_len: None,
            max_total_input: None,
            max_total_elements: None,
            canonical: true,
        }
    }

    /// Creates a strict configuration with conservative limits for untrusted input.
    ///
    /// Strict limits:
    /// - Max array size: 1,000 elements
    /// - Max map size: 1,000 key-value pairs
    /// - Max recursion depth: 32 levels
    /// - Max indefinite iterations: 1,000
    /// - Max bytes/text length: 1 MiB
    /// - Max total input: 8 MiB
    /// - Max total elements: 100,000
    /// - Canonical (strict RFC 8949) encodings only
    #[must_use]
    pub const fn strict() -> Self {
        Self {
            max_array_size: Some(1_000),
            max_map_size: Some(1_000),
            max_recursion_depth: 32,
            max_indefinite_iterations: Some(1_000),
            max_bytes_len: Some(1024 * 1024),
            max_total_input: Some(8 * 1024 * 1024),
            max_total_elements: Some(100_000),
            canonical: true,
        }
    }

    /// Creates a configuration matching the 0.2.0 default deserializer
    /// behavior: per-container limits are those of the 0.2.0 default
    /// configuration, no input or element budget caps are applied, and
    /// non-canonical encodings (overlong heads, indefinite lengths,
    /// non-shortest floats, duplicate or unsorted map keys) are accepted.
    ///
    /// Use this to restore compatibility when reading input produced by
    /// implementations that do not emit canonical CBOR.
    #[must_use]
    pub const fn lenient() -> Self {
        Self {
            max_array_size: Some(100_000),
            max_map_size: Some(100_000),
            max_recursion_depth: 128,
            max_indefinite_iterations: Some(100_000),
            max_bytes_len: None,
            max_total_input: None,
            max_total_elements: None,
            canonical: false,
        }
    }

    /// Sets the maximum number of elements allowed in an array.
    ///
    /// Pass `None` to disable this limit (not recommended for untrusted input).
    #[must_use]
    pub const fn max_array_size(mut self, limit: usize) -> Self {
        self.max_array_size = Some(limit);
        self
    }

    /// Removes the limit on array size (use with caution).
    #[must_use]
    pub const fn unlimited_array_size(mut self) -> Self {
        self.max_array_size = None;
        self
    }

    /// Sets the maximum number of key-value pairs allowed in a map.
    ///
    /// Pass `None` to disable this limit (not recommended for untrusted input).
    #[must_use]
    pub const fn max_map_size(mut self, limit: usize) -> Self {
        self.max_map_size = Some(limit);
        self
    }

    /// Removes the limit on map size (use with caution).
    #[must_use]
    pub const fn unlimited_map_size(mut self) -> Self {
        self.max_map_size = None;
        self
    }

    /// Sets the maximum recursion depth for nested structures.
    ///
    /// Lower values provide better `DoS` protection but may reject legitimate deeply nested data.
    #[must_use]
    pub const fn max_recursion_depth(mut self, depth: u8) -> Self {
        self.max_recursion_depth = depth;
        self
    }

    /// Sets the maximum number of iterations for indefinite-length structures.
    ///
    /// This prevents attackers from sending indefinite-length arrays or maps with
    /// extremely large numbers of elements.
    #[must_use]
    pub const fn max_indefinite_iterations(mut self, limit: usize) -> Self {
        self.max_indefinite_iterations = Some(limit);
        self
    }

    /// Removes the limit on indefinite-length iterations (use with caution).
    #[must_use]
    pub const fn unlimited_indefinite_iterations(mut self) -> Self {
        self.max_indefinite_iterations = None;
        self
    }

    /// Sets the maximum length in bytes of a single `bytes` or `text` item.
    ///
    /// This prevents a single declared length from steering the deserializer
    /// into allocating or reading attacker-chosen amounts of data.
    #[must_use]
    pub const fn max_bytes_len(mut self, limit: usize) -> Self {
        self.max_bytes_len = Some(limit);
        self
    }

    /// Removes the limit on the length of one `bytes` or `text` item (use with caution).
    #[must_use]
    pub const fn unlimited_bytes_len(mut self) -> Self {
        self.max_bytes_len = None;
        self
    }

    /// Sets the maximum total input in bytes consumed by one deserializer
    /// across all item reads.
    #[must_use]
    pub const fn max_total_input(mut self, limit: usize) -> Self {
        self.max_total_input = Some(limit);
        self
    }

    /// Removes the limit on the total input consumed (use with caution).
    #[must_use]
    pub const fn unlimited_total_input(mut self) -> Self {
        self.max_total_input = None;
        self
    }

    /// Sets the maximum aggregate number of elements across all arrays and
    /// maps of one deserializer.
    #[must_use]
    pub const fn max_total_elements(mut self, limit: usize) -> Self {
        self.max_total_elements = Some(limit);
        self
    }

    /// Removes the aggregate element budget (use with caution).
    #[must_use]
    pub const fn unlimited_total_elements(mut self) -> Self {
        self.max_total_elements = None;
        self
    }

    /// Sets whether the deserializer accepts only canonical encodings
    /// (RFC 8949 Appendix II): minimal integer, length, and tag heads,
    /// definite lengths, shortest float representations, and, for `Value`
    /// targets, duplicate-free map keys in canonical order.
    ///
    /// Default: `true`. Set to `false` to restore the pre-0.3.0 behavior,
    /// or use [`DeserializerConfig::lenient`].
    #[must_use]
    pub const fn canonical(mut self, canonical: bool) -> Self {
        self.canonical = canonical;
        self
    }

    /// Returns the maximum array size limit.
    #[must_use]
    pub const fn get_max_array_size(&self) -> Option<usize> {
        self.max_array_size
    }

    /// Returns the maximum map size limit.
    #[must_use]
    pub const fn get_max_map_size(&self) -> Option<usize> {
        self.max_map_size
    }

    /// Returns the maximum recursion depth.
    #[must_use]
    pub const fn get_max_recursion_depth(&self) -> u8 {
        self.max_recursion_depth
    }

    /// Returns the maximum indefinite iterations limit.
    #[must_use]
    pub const fn get_max_indefinite_iterations(&self) -> Option<usize> {
        self.max_indefinite_iterations
    }

    /// Returns the maximum length of one `bytes` or `text` item.
    #[must_use]
    pub const fn get_max_bytes_len(&self) -> Option<usize> {
        self.max_bytes_len
    }

    /// Returns the maximum total input limit.
    #[must_use]
    pub const fn get_max_total_input(&self) -> Option<usize> {
        self.max_total_input
    }

    /// Returns the maximum aggregate element budget.
    #[must_use]
    pub const fn get_max_total_elements(&self) -> Option<usize> {
        self.max_total_elements
    }

    /// Returns whether only canonical encodings are accepted.
    #[must_use]
    pub const fn get_canonical(&self) -> bool {
        self.canonical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = DeserializerConfig::default();
        assert_eq!(config.get_max_array_size(), Some(100_000));
        assert_eq!(config.get_max_map_size(), Some(100_000));
        assert_eq!(config.get_max_recursion_depth(), 128);
        assert_eq!(config.get_max_indefinite_iterations(), Some(100_000));
        assert_eq!(config.get_max_bytes_len(), Some(8 * 1024 * 1024));
        assert_eq!(config.get_max_total_input(), Some(64 * 1024 * 1024));
        assert_eq!(config.get_max_total_elements(), Some(10_000_000));
        assert!(config.get_canonical());
    }

    #[test]
    fn test_unlimited_config() {
        let config = DeserializerConfig::unlimited();
        assert_eq!(config.get_max_array_size(), None);
        assert_eq!(config.get_max_map_size(), None);
        assert_eq!(config.get_max_recursion_depth(), 255);
        assert_eq!(config.get_max_indefinite_iterations(), None);
        assert_eq!(config.get_max_bytes_len(), None);
        assert_eq!(config.get_max_total_input(), None);
        assert_eq!(config.get_max_total_elements(), None);
        assert!(config.get_canonical());
    }

    #[test]
    fn test_strict_config() {
        let config = DeserializerConfig::strict();
        assert_eq!(config.get_max_array_size(), Some(1_000));
        assert_eq!(config.get_max_map_size(), Some(1_000));
        assert_eq!(config.get_max_recursion_depth(), 32);
        assert_eq!(config.get_max_indefinite_iterations(), Some(1_000));
        assert_eq!(config.get_max_bytes_len(), Some(1024 * 1024));
        assert_eq!(config.get_max_total_input(), Some(8 * 1024 * 1024));
        assert_eq!(config.get_max_total_elements(), Some(100_000));
        assert!(config.get_canonical());
    }

    #[test]
    fn test_lenient_config_matches_0_2_0_default() {
        let config = DeserializerConfig::lenient();
        assert_eq!(config.get_max_array_size(), Some(100_000));
        assert_eq!(config.get_max_map_size(), Some(100_000));
        assert_eq!(config.get_max_recursion_depth(), 128);
        assert_eq!(config.get_max_indefinite_iterations(), Some(100_000));
        assert_eq!(config.get_max_bytes_len(), None);
        assert_eq!(config.get_max_total_input(), None);
        assert_eq!(config.get_max_total_elements(), None);
        assert!(!config.get_canonical());
    }

    #[test]
    fn test_custom_config() {
        let config = DeserializerConfig::default()
            .max_array_size(500)
            .max_map_size(250)
            .max_recursion_depth(16)
            .max_indefinite_iterations(1000);

        assert_eq!(config.get_max_array_size(), Some(500));
        assert_eq!(config.get_max_map_size(), Some(250));
        assert_eq!(config.get_max_recursion_depth(), 16);
        assert_eq!(config.get_max_indefinite_iterations(), Some(1000));
    }

    #[test]
    fn test_new_custom_config() {
        let config = DeserializerConfig::default()
            .max_bytes_len(4096)
            .max_total_input(65_536)
            .max_total_elements(1_024)
            .canonical(false);

        assert_eq!(config.get_max_bytes_len(), Some(4096));
        assert_eq!(config.get_max_total_input(), Some(65_536));
        assert_eq!(config.get_max_total_elements(), Some(1_024));
        assert!(!config.get_canonical());
    }

    #[test]
    fn test_unlimited_modifications() {
        let config = DeserializerConfig::default()
            .unlimited_array_size()
            .unlimited_map_size()
            .unlimited_indefinite_iterations()
            .unlimited_bytes_len()
            .unlimited_total_input()
            .unlimited_total_elements();

        assert_eq!(config.get_max_array_size(), None);
        assert_eq!(config.get_max_map_size(), None);
        assert_eq!(config.get_max_indefinite_iterations(), None);
        assert_eq!(config.get_max_bytes_len(), None);
        assert_eq!(config.get_max_total_input(), None);
        assert_eq!(config.get_max_total_elements(), None);
    }
}
