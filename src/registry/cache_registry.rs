//! Disk-backed caching mechanism for registry metadata.
//!
//! Stores serialized JSON responses in the user's home directory (`~/.rrdu/cache/`)
//! with configurable Time-To-Live (TTL) expiration rules.

use std::{
    collections::HashMap,
    env,
    fmt::{Debug, Display},
    fs::{self, File},
    io::BufReader,
    path::PathBuf,
    time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};

use crate::{constants::*, enums::*, logger::status_codes::Module, meta_status, simple_status};

/// In-memory and persistent cache registry storing response items of type `T`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheRegistry<T> {
    /// In-memory key-value cache mapping crate names to timestamped entries.
    pub cache: HashMap<String, CacheEntry<T>>,
    /// The specific category of data managed by this cache instance.
    pub cache_type: CacheType,
}

impl Display for CacheType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CacheType::CratesIOApi => write!(f, "{:}", RRDU_REGISTRY_CACHE_CRATES_IO_API),
            CacheType::CratesIOIndex => write!(f, "{:}", RRDU_REGISTRY_CACHE_CRATES_IO_INDEX),
            CacheType::RustsecJsonResponse => write!(f, "{:}", RRDU_REGISTRY_CACHE_RUSTSEC_API_IDS),
            CacheType::SelfUpdate => write!(f, "{:}", RRDU_REGISTRY_CACHE_SELF_UPDATE),
        }
    }
}

#[allow(clippy::result_unit_err)]
impl CacheType {
    /// Resolves a `CacheType` variant from its cache filename.
    ///
    /// # Arguments
    /// * `name` - Filename string to match against known cache constants.
    ///
    /// # Returns
    /// Matching [`CacheType`] variant, or `Err(())` if unrecognized.
    pub fn get_cache_type(name: &str) -> Result<CacheType, ()> {
        match name {
            RRDU_REGISTRY_CACHE_CRATES_IO_API => Ok(CacheType::CratesIOApi),
            RRDU_REGISTRY_CACHE_CRATES_IO_INDEX => Ok(CacheType::CratesIOIndex),
            RRDU_REGISTRY_CACHE_RUSTSEC_API_IDS => Ok(CacheType::RustsecJsonResponse),
            RRDU_REGISTRY_CACHE_SELF_UPDATE => Ok(CacheType::SelfUpdate),
            _ => {
                simple_status!(
                    log::LevelFilter::Error,
                    Module::CACHE,
                    404,
                    format!("Cache '{:}' unknown.", name)
                );
                Err(())
            }
        }
    }

    /// Returns the cache expiration duration (TTL) for this cache type.
    pub fn get_ttl(&self) -> Duration {
        match self {
            CacheType::CratesIOIndex => CACHE_ENTRY_CRATES_IO_INDEX_TTL,
            CacheType::CratesIOApi => CACHE_ENTRY_CRATES_IO_API_TTL,
            CacheType::RustsecJsonResponse => CACHE_ENTRY_RUSTSEC_API_TTL,
            CacheType::SelfUpdate => CACHE_ENTRY_SELF_UPDATE_TTL,
        }
    }
}

impl<T: Clone + Serialize + for<'de> Deserialize<'de> + Debug> Display for CacheRegistry<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:#?}", self.fmt_cache())
    }
}

#[allow(clippy::result_unit_err)]
impl<T: Clone + Serialize + for<'de> Deserialize<'de> + Debug> CacheRegistry<T> {
    /// Initializes a cache registry for the specified cache type, loading existing data from disk if present.
    ///
    /// # Arguments
    /// * `cache_type` - The category of cached data to manage.
    pub fn new(cache_type: CacheType) -> Self {
        let mut cache_registry = Self {
            cache: HashMap::new(),
            cache_type,
        };
        let _ = cache_registry.load_cache();
        cache_registry
    }

    /// Invalidates cache in total.
    /// Removes all entries from the cache.
    pub fn invalidate_cache(&mut self) {
        self.cache.clear();
        self.save_cache(None);
    }

    /// Formats the cached entries into a human-readable list of debug strings.
    pub fn fmt_cache(&self) -> Vec<String> {
        let cache = self.cache.clone();
        let mut map: Vec<String> = Vec::new();
        for (ca_k, ca_v) in cache {
            map.push(format!("{:} [{:?}]:", ca_k, ca_v.timestamp));
            map.push(format!("{:#?}", ca_v.response));
            map.push("".to_string())
        }
        map
    }

    /// Adds or replaces an entry in the cache with the current timestamp.
    ///
    /// # Arguments
    /// * `key` - Cache key (crate name).
    /// * `entry` - Value payload to cache.
    pub fn add_cache_entry(&mut self, key: &str, entry: T) {
        let timestamp = SystemTime::now();
        simple_status!(
            log::LevelFilter::Debug,
            Module::CACHE,
            200,
            format!("{:} cached. Type: '{:?}'", key, self.cache_type)
        );
        self.cache.insert(
            key.to_string(),
            CacheEntry {
                timestamp,
                response: entry,
            },
        );
    }

    /// Determines whether a cached entry is still valid given its timestamp and allowed TTL.
    ///
    /// # Arguments
    /// * `timestamp` - Creation timestamp of the cache entry.
    /// * `ttl` - Maximum validity duration.
    pub fn use_cache(timestamp: SystemTime, ttl: Duration) -> bool {
        let now = SystemTime::now();
        if let Ok(diff) = now.duration_since(timestamp) {
            simple_status!(
                log::LevelFilter::Debug,
                Module::CACHE,
                200,
                format!("Use cached entry. {:?}", ttl > diff)
            );
            return ttl > diff;
        }
        false
    }

    /// Retrieves a cached entry if it exists and has not expired according to its TTL.
    ///
    /// # Arguments
    /// * `key` - Cache key (crate name).
    ///
    /// # Returns
    /// `Some(entry)` if valid, `None` if absent or expired.
    pub fn get_cache_entry(&self, key: &str) -> Option<T> {
        if let Some(entry) = self.cache.get(key)
            && Self::use_cache(entry.timestamp, self.cache_type.get_ttl())
        {
            simple_status!(
                log::LevelFilter::Debug,
                Module::CACHE,
                200,
                format!(
                    "Cache entry found and valid for '{key}'. Type: '{:?}'",
                    self.cache_type
                )
            );
            Some(entry.response.clone())
        } else {
            simple_status!(
                log::LevelFilter::Debug,
                Module::CACHE,
                404,
                format!(
                    "No cache entry found or outdated for '{key}'. Type: '{:?}'",
                    self.cache_type
                )
            );
            None
        }
    }

    /// Resolves the filesystem path to the cache file within `~/.rrdu/cache/`, creating parent directories if needed.
    ///
    /// # Returns
    /// The target `PathBuf` for the cache file.
    ///
    /// # Errors
    /// Returns `Err(())` if the user home directory cannot be resolved or created.
    pub fn get_cache_path(&self) -> Result<PathBuf, ()> {
        let mut cache_path = match env::home_dir() {
            Some(h) => h,
            None => {
                simple_status!(
                    log::LevelFilter::Error,
                    Module::CACHE,
                    404,
                    "Could not retreive the home folder.".to_string()
                );
                return Err(());
            }
        };
        cache_path.push(".rrdu");
        cache_path.push("cache");
        if let Ok(false) = fs::exists(&cache_path) {
            simple_status!(
                log::LevelFilter::Error,
                Module::CACHE,
                404,
                format!(
                    "Could not find cache folder or cache file '{:}'. Creating one.",
                    self.cache_type
                )
            );
            if let Err(create_err) = fs::create_dir_all(&cache_path) {
                meta_status!(
                    log::LevelFilter::Error,
                    Module::CACHE,
                    500,
                    format!(
                        "Unexpected error while creating cache file '{:}'.",
                        self.cache_type
                    ),
                    create_err
                );
                return Err(());
            }
        };
        cache_path.push(self.cache_type.to_string());
        Ok(cache_path)
    }

    /// Persists the current cache map to disk as JSON.
    ///
    /// # Arguments
    /// * `file` - Optional explicit file path to write to. If `None`, defaults to [`Self::get_cache_path`].
    pub fn save_cache(&self, file: Option<&PathBuf>) {
        let cache_file = match file {
            Some(p) => p.clone(),
            None => match self.get_cache_path() {
                Ok(p) => p,
                _ => {
                    return;
                }
            },
        };
        match File::create(&cache_file) {
            Ok(buf) => {
                if let Err(save_err) = serde_json::to_writer(buf, &self.cache) {
                    meta_status!(
                        log::LevelFilter::Error,
                        Module::CACHE,
                        400,
                        format!("Error while write cache file. Type: '{:}'", self.cache_type),
                        save_err
                    );
                } else {
                    simple_status!(
                        log::LevelFilter::Info,
                        Module::CACHE,
                        200,
                        format!("Cache saved. Type: '{:?}'", self.cache_type)
                    );
                }
            }
            Err(create_err) => {
                meta_status!(
                    log::LevelFilter::Error,
                    Module::CACHE,
                    500,
                    format!(
                        "Error while create cache file. Type: '{:}'",
                        self.cache_type
                    ),
                    create_err
                );
            }
        };
    }

    /// Loads cached entries from disk (`<user-home>/.rrdu/cache/`).
    ///
    /// If the cache file does not exist, an empty file is initialized.
    ///
    /// # Returns
    /// `Ok(())` on success, `Err(())` on I/O or deserialization failure.
    pub fn load_cache(&mut self) -> Result<(), ()> {
        let file_path = self.get_cache_path()?;

        if !file_path.exists() {
            self.clone().save_cache(Some(&file_path));
            return Ok(());
        }

        let loaded = self.get_reponse_deserialised(&file_path)?;
        self.cache = loaded;
        simple_status!(
            log::LevelFilter::Info,
            Module::CACHE,
            200,
            format!("Cache loaded. '{:}'", self.cache_type)
        );
        Ok(())
    }

    /// Reads and deserializes a JSON cache file from disk.
    ///
    /// # Arguments
    /// * `path` - Path to the cache file.
    ///
    /// # Returns
    /// Deserialized map of cache entries.
    ///
    /// # Errors
    /// Returns `Err(())` if file reading or JSON deserialization fails.
    pub fn get_reponse_deserialised(
        &self,
        path: &PathBuf,
    ) -> Result<HashMap<String, CacheEntry<T>>, ()> {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(read_err) => {
                meta_status!(
                    log::LevelFilter::Error,
                    Module::CACHE,
                    500,
                    "Unexpected error while reading file.",
                    read_err
                );
                return Err(());
            }
        };
        let reader = BufReader::new(file);

        match serde_json::from_reader::<_, HashMap<String, CacheEntry<T>>>(reader) {
            Ok(map) => Ok(map),
            Err(err) => {
                meta_status!(
                    log::LevelFilter::Error,
                    Module::CACHE,
                    500,
                    "Unexpected error while reading file content.",
                    err
                );
                Err(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::Builder;

    #[tokio::test]
    async fn test_cache_type_resolution_positive_and_negative() {
        assert_eq!(
            CacheType::get_cache_type(RRDU_REGISTRY_CACHE_CRATES_IO_API),
            Ok(CacheType::CratesIOApi)
        );
        assert_eq!(
            CacheType::get_cache_type(RRDU_REGISTRY_CACHE_CRATES_IO_INDEX),
            Ok(CacheType::CratesIOIndex)
        );
        assert_eq!(
            CacheType::get_cache_type(RRDU_REGISTRY_CACHE_RUSTSEC_API_IDS),
            Ok(CacheType::RustsecJsonResponse)
        );
        assert_eq!(
            CacheType::get_cache_type(RRDU_REGISTRY_CACHE_SELF_UPDATE),
            Ok(CacheType::SelfUpdate)
        );

        // Negative cases: unknown names and path traversal attempts
        assert!(CacheType::get_cache_type("").is_err());
        assert!(CacheType::get_cache_type("unknown_cache.bin").is_err());
        assert!(CacheType::get_cache_type("../rrdu_crates_io_api_cache.bin").is_err());
        assert!(CacheType::get_cache_type("/etc/passwd").is_err());
    }

    #[tokio::test]
    async fn test_use_cache_ttl_positive_and_negative() {
        let now = SystemTime::now();
        assert!(CacheRegistry::<String>::use_cache(
            now,
            Duration::from_secs(60)
        ));

        // Zero TTL must reject immediately
        assert!(!CacheRegistry::<String>::use_cache(now, Duration::ZERO));

        // Expired timestamp must be rejected
        if let Some(expired) = now.checked_sub(Duration::from_secs(120)) {
            assert!(!CacheRegistry::<String>::use_cache(
                expired,
                Duration::from_secs(60)
            ));
        }

        // Future timestamp (clock skew or tampering) must be rejected
        if let Some(future) = now.checked_add(Duration::from_secs(60)) {
            assert!(!CacheRegistry::<String>::use_cache(
                future,
                Duration::from_secs(3600)
            ));
        }
    }

    #[tokio::test]
    async fn test_cache_disk_roundtrip_and_negative_corrupted_files() {
        let temp = Builder::new()
            .prefix("test_cache_registry_")
            .tempdir_in(".")
            .expect("create temporary directory");
        let cache_file = temp.path().join("test_cache.bin");

        let mut registry: CacheRegistry<String> = CacheRegistry {
            cache: HashMap::new(),
            cache_type: CacheType::CratesIOApi,
        };

        // Positive round-trip
        registry.add_cache_entry("example-crate", "cached-value".to_string());
        assert_eq!(
            registry.get_cache_entry("example-crate"),
            Some("cached-value".to_string())
        );
        registry.save_cache(Some(&cache_file));

        let loaded = registry
            .get_reponse_deserialised(&cache_file)
            .expect("valid persisted cache must deserialize");
        assert_eq!(
            loaded.get("example-crate").map(|e| e.response.as_str()),
            Some("cached-value")
        );

        // Negative: missing key returns None
        assert!(registry.get_cache_entry("missing-crate").is_none());

        // Negative: expired entry returns None
        if let Some(expired_ts) =
            SystemTime::now().checked_sub(CACHE_ENTRY_CRATES_IO_API_TTL + Duration::from_secs(10))
        {
            registry.cache.insert(
                "expired-crate".to_string(),
                CacheEntry {
                    timestamp: expired_ts,
                    response: "stale".to_string(),
                },
            );
            assert!(registry.get_cache_entry("expired-crate").is_none());
        }

        // Negative: missing file returns Err
        let missing_file = temp.path().join("does_not_exist.bin");
        assert!(registry.get_reponse_deserialised(&missing_file).is_err());

        // Negative: truncated/corrupted JSON file returns Err
        let corrupt_file = temp.path().join("corrupt.bin");
        fs::write(&corrupt_file, "{corrupted json").expect("write corrupt file");
        assert!(registry.get_reponse_deserialised(&corrupt_file).is_err());

        // Negative: wrong JSON root type (array instead of map) returns Err
        let wrong_type_file = temp.path().join("wrong_type.bin");
        fs::write(&wrong_type_file, "[]").expect("write wrong type file");
        assert!(registry.get_reponse_deserialised(&wrong_type_file).is_err());

        // Negative: empty file returns Err
        let empty_file = temp.path().join("empty.bin");
        fs::write(&empty_file, "").expect("write empty file");
        assert!(registry.get_reponse_deserialised(&empty_file).is_err());
    }
}
