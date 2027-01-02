/// Maximum UTF-8 bytes per input.
pub const FILE_BYTES: usize = 512 * 1024;
/// Maximum UTF-8 source bytes per pattern including each transitive reference.
pub const EXPANDED_BYTES: usize = 16 * 1024;
/// Maximum UTF-8 bytes in one formatted value.
pub const TEXT_BYTES: usize = 64 * 1024;
/// Maximum resources in a language pack, including corrections.
pub const FILES: usize = 64;
/// Maximum definitions, including terms and replacements.
pub const ENTRIES: usize = 20_000;
/// Maximum source bytes in one entry.
pub const ENTRY_BYTES: usize = 8 * 1024;
/// Maximum nested placeables and function calls.
pub const DEPTH: usize = 16;
/// Maximum number of additional catalogues in a fallback chain.
pub const FALLBACKS: usize = 8;
/// Maximum number of independent extension namespaces in a set.
pub const EXTENSIONS: usize = 128;
/// Maximum combined FTL bytes across active and inactive extensions.
pub const EXTENSION_BYTES: usize = 16 * 1024 * 1024;
/// Maximum bytes in an extension locale tag or diagnostic resource name.
pub const NAME_BYTES: usize = 256;
