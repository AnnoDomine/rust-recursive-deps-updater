use std::process;

use log::LevelFilter;
use self_update::{
    Release, ReleaseAsset, ReleaseStatus,
    backends::github::{Update, UpdateBuilder},
};
use serde::{Deserialize, Serialize};

use crate::{
    constants::{
        BIN_NAME, CARGO_INSTALL_BIN_NAME, CRATE_IO_API_QUERY, CRATE_IO_API_URL,
        DEFAULT_USER_AGENT_HEADER_APPLICATION, DEFAULT_USER_AGENT_HEADER_CRATES_IO_URL,
        DEFAULT_USER_AGENT_HEADER_GITHUB_URL, DEFAULT_USER_AGENT_HEADER_TYPE_SELF_UPDATE,
    },
    errors::RrduConfigResult,
    logger::status_codes::Module,
    registry::{
        cache_registry::CacheRegistry,
        crates_io_response_structs::{Crate, CratesIOResponse},
    },
    simple_status,
};

const HTTP: &str = "http://";
const HTTPS: &str = "https://";
const DOMAIN: &str = "github.com/";

/// Represents an asset attached to a GitHub release.
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct RrduReleaseAsset {
    /// Asset filename.
    pub name: String,
    /// Direct download URL for the asset.
    pub download_url: String,
    /// Optional cryptographic digest/hash of the asset.
    pub digest: Option<String>,
}

impl RrduReleaseAsset {
    /// Creates a new `RrduReleaseAsset` from a `self_update::ReleaseAsset`.
    ///
    /// # Arguments
    /// * `asset` - The upstream release asset to convert.
    ///
    /// # Returns
    /// A converted `RrduReleaseAsset` instance.
    pub fn new(asset: ReleaseAsset) -> Self {
        Self {
            name: asset.name().to_string(),
            download_url: asset.download_url().to_string(),
            digest: asset.digest().map(|d| d.to_string()),
        }
    }
}

/// Represents a GitHub release metadata record.
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct RrduRelease {
    /// Display name of the release.
    pub name: String,
    /// SemVer or tag version string of the release.
    pub version: String,
    /// Publication timestamp or date string.
    pub date: String,
    /// Markdown description or changelog body of the release.
    pub body: Option<String>,
    /// Web URL pointing to the release notes on GitHub.
    pub release_notes_url: Option<String>,
    /// List of assets associated with this release.
    pub assets: Vec<RrduReleaseAsset>,
}

impl RrduRelease {
    /// Creates a new `RrduRelease` from a `self_update::Release`.
    ///
    /// # Arguments
    /// * `release` - The upstream release metadata to convert.
    ///
    /// # Returns
    /// A converted `RrduRelease` instance.
    pub fn new(release: Release) -> Self {
        let assets: Vec<RrduReleaseAsset> = release
            .assets()
            .iter()
            .map(|a| RrduReleaseAsset::new(a.clone()))
            .collect();
        Self {
            name: release.name().to_string(),
            version: release.version().to_string(),
            date: release.date().to_string(),
            body: release.body().map(|b| b.to_string()),
            release_notes_url: release.release_notes_url().map(|rn| rn.to_string()),
            assets,
        }
    }
}

/// Status of release updates comparing local version with remote releases.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RrduReleaseStatus {
    /// Local binary is fully up to date.
    UpToDate,
    /// A newer release is available with accompanying release details.
    Updated(RrduRelease),
}

/// Aggregated release notes and update status from GitHub Releases and crates.io.
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseNotes {
    /// Release status and metadata retrieved from GitHub.
    pub gh: Option<RrduReleaseStatus>,
    /// Crate metadata retrieved from crates.io.
    pub ci: Option<Crate>,
}

impl PartialEq for ReleaseNotes {
    fn eq(&self, other: &Self) -> bool {
        let is_gh_none = self.gh.is_none() && other.gh.is_none();
        let is_ci_none = self.ci.is_none() && other.ci.is_none();
        let is_gh_some_eq = if let Some(s_gh) = self.gh.clone()
            && let Some(o_gh) = other.gh.clone()
        {
            matches!(
                (s_gh, o_gh),
                (RrduReleaseStatus::UpToDate, RrduReleaseStatus::UpToDate)
                    | (
                        RrduReleaseStatus::Updated(..),
                        RrduReleaseStatus::Updated(..)
                    )
            )
        } else {
            false
        };
        let is_ci_some_eq = if let Some(s_ci) = self.ci.clone()
            && let Some(o_ci) = other.ci.clone()
        {
            s_ci == o_ci
        } else {
            false
        };

        is_gh_none || is_ci_none || is_gh_some_eq || is_ci_some_eq
    }
}

impl Eq for ReleaseNotes {}

impl ReleaseNotes {
    /// Creates an empty `ReleaseNotes` container.
    ///
    /// # Returns
    /// A default `ReleaseNotes` instance with uninitialized release sources.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records GitHub release metadata as an updated release.
    ///
    /// # Arguments
    /// * `release` - The GitHub release information to associate.
    pub fn set_git_hub(&mut self, release: Release) {
        self.gh = Some(RrduReleaseStatus::Updated(RrduRelease::new(release)));
    }

    /// Records crates.io release metadata.
    ///
    /// # Arguments
    /// * `crate_info` - Crate details fetched from crates.io.
    pub fn set_crates_io(&mut self, crate_info: Crate) {
        self.ci = Some(crate_info.clone());
    }
}

/// Self-update engine managing version checks against crates.io and GitHub Releases.
///
/// Cached in user space with a 1-day TTL to avoid redundant network requests.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfUpdateEngine {
    /// Whether a newer version is available on crates.io.
    pub crates_io: bool,
    /// Whether a newer version is available on GitHub Releases.
    pub git_hub: bool,
    /// Aggregated release notes from both upstream sources.
    pub releases: ReleaseNotes,
    /// Cache the current and latest version for cache-file invalidation by spezific version jumps.
    ///
    /// `(String, String) -> (current, latest)`
    pub version_cache: (String, String),
}

impl SelfUpdateEngine {
    /// Initializes or loads a cached `SelfUpdateEngine` instance.
    ///
    /// If a valid cache entry exists, it is returned directly. Otherwise, fresh
    /// update states are queried from GitHub and crates.io, and written to cache.
    ///
    /// # Returns
    /// An initialized `SelfUpdateEngine` instance.
    ///
    /// # Errors
    /// Returns `RrduConfigResult::Err` if remote API requests or cache serialization fails.
    pub fn new() -> RrduConfigResult<Self> {
        // let cache: CacheRegistry<SelfUpdateEngine> =
        //     CacheRegistry::new(crate::enums::CacheType::SelfUpdate);

        // if let Some(entry) = cache.get_cache_entry("self_update") {
        //     return Ok(entry.clone());
        // }

        let mut engine = Self {
            crates_io: false,
            git_hub: false,
            releases: ReleaseNotes::new(),
            version_cache: (
                env!("CARGO_PKG_VERSION").into(),
                env!("CARGO_PKG_VERSION").into(),
            ),
        };

        engine.request_update_states()?;

        engine.cache();

        Ok(engine)
    }

    fn get_user_agent(&self) -> String {
        format!(
            "{:}{:}{:} (crates.io: {:} - GitHub: {:})",
            DEFAULT_USER_AGENT_HEADER_APPLICATION,
            env!("CARGO_PKG_VERSION"),
            DEFAULT_USER_AGENT_HEADER_TYPE_SELF_UPDATE,
            DEFAULT_USER_AGENT_HEADER_CRATES_IO_URL,
            DEFAULT_USER_AGENT_HEADER_GITHUB_URL,
        )
    }

    fn get_repo(&self) -> String {
        env!("CARGO_PKG_REPOSITORY")
            .replace(HTTP, "")
            .replace(HTTPS, "")
            .replace(DOMAIN, "")
    }

    fn get_update_builder(&self) -> UpdateBuilder {
        let repo_binding = self.get_repo();
        let owner_repo = repo_binding.split("/").collect::<Vec<&str>>();
        let user_agent = self.get_user_agent();
        let mut binding = Update::configure();
        let builder = binding
            .repo_owner(owner_repo[0])
            .repo_name(owner_repo[1])
            .bin_name(BIN_NAME)
            .show_download_progress(true)
            .max_download_size(20971520)
            .request_header("User-Agent", user_agent)
            .check_install_path_writable(true)
            .current_version(env!("CARGO_PKG_VERSION"));
        builder.clone()
    }

    fn get_git_hub(&mut self) -> RrduConfigResult<()> {
        let status = self.get_update_builder().build()?;

        // Based on the docs of 'is_update_available'
        // **returns the newest strictly-newer Release, or None when already up to date.**
        // So if github responded and the method returns 'some' a new version is available.
        if let Some(release) = status.is_update_available()? {
            self.git_hub = true;
            simple_status!(
                LevelFilter::Trace,
                Module::UPDATER,
                202,
                format!(
                    "GitHub response. Release notes of current version: {:#?}",
                    release
                )
            );
            self.update_latest_version_jump_cache(release.version());
            self.releases.set_git_hub(release);
        }
        simple_status!(
            LevelFilter::Trace,
            Module::UPDATER,
            202,
            format!("GitHub response. Is outdaten: {}", self.git_hub)
        );
        Ok(())
    }

    /// Checks whether `current` SemVer is strictly older than `latest`.
    ///
    /// Ignores SemVer 2.0 build metadata during comparison.
    ///
    /// # Arguments
    /// * `current` - Current version string.
    /// * `latest` - Target or latest version string.
    ///
    /// # Returns
    /// `true` if `current` is strictly older than `latest`.
    pub fn is_version_outdated(current: &str, latest: &str) -> bool {
        if let (Ok(mut current_ver), Ok(mut latest_ver)) = (
            semver::Version::parse(current),
            semver::Version::parse(latest),
        ) {
            current_ver.build = semver::BuildMetadata::EMPTY;
            latest_ver.build = semver::BuildMetadata::EMPTY;
            current_ver < latest_ver
        } else {
            false
        }
    }

    fn compare_crates_io_versions(&mut self, res: Box<CratesIOResponse>) {
        let default_version = res.crate_field.default_version.clone();
        self.crates_io = Self::is_version_outdated(env!("CARGO_PKG_VERSION"), &default_version);
        if self.crates_io {
            self.update_latest_version_jump_cache(&default_version);
            self.releases.set_crates_io(res.crate_field);
        }
    }

    fn get_creates_io(&mut self) -> RrduConfigResult<()> {
        let url: Vec<String> = vec![
            CRATE_IO_API_URL.to_string(),
            "/".to_string(),
            CARGO_INSTALL_BIN_NAME.to_string(),
            CRATE_IO_API_QUERY.to_string(),
        ];

        let res = ureq::get(url.join(""))
            .header("User-Agent", self.get_user_agent())
            .header("accept", "application/json")
            .call()?
            .body_mut()
            .read_json::<Box<CratesIOResponse>>()?;

        self.compare_crates_io_versions(res.clone());

        Ok(())
    }

    fn cache(&self) {
        let mut cache: CacheRegistry<SelfUpdateEngine> =
            CacheRegistry::new(crate::enums::CacheType::SelfUpdate);
        cache.add_cache_entry("self_update", self.clone());
        cache.save_cache(None);
    }

    fn invalidate_cache(&self) {
        CacheRegistry::<Box<CratesIOResponse>>::new(crate::enums::CacheType::CratesIOApi)
            .invalidate_cache();
    }

    fn invalidate_cache_by_version_jump(&self) {
        if self.version_cache.0.trim_start_matches('v').is_empty()
            || self.version_cache.1.trim_start_matches('v').is_empty()
        {
            return;
        }
        let jump_version_map: Vec<&str> = vec!["0.1.2"];
        for jumping_version_item in jump_version_map {
            if let (Ok(mut current_ver), Ok(mut latest_ver), Ok(mut jumping_version)) = (
                semver::Version::parse(self.version_cache.0.trim_start_matches('v')),
                semver::Version::parse(self.version_cache.1.trim_start_matches('v')),
                semver::Version::parse(jumping_version_item.trim_start_matches('v')),
            ) {
                current_ver.build = semver::BuildMetadata::EMPTY;
                latest_ver.build = semver::BuildMetadata::EMPTY;
                jumping_version.build = semver::BuildMetadata::EMPTY;
                if current_ver.lt(&jumping_version) && latest_ver.ge(&jumping_version) {
                    self.invalidate_cache();
                }
            }
        }
    }

    fn update_latest_version_jump_cache(&mut self, new_latest: &str) {
        if let (Ok(mut latest_ver), Ok(mut new_latest_ver)) = (
            semver::Version::parse(self.version_cache.1.trim_start_matches('v')),
            semver::Version::parse(new_latest.trim_start_matches('v')),
        ) {
            latest_ver.build = semver::BuildMetadata::EMPTY;
            new_latest_ver.build = semver::BuildMetadata::EMPTY;
            if latest_ver < new_latest_ver {
                self.version_cache = (self.version_cache.0.clone(), new_latest.into());
            }
        }
    }

    /// Run `self_update` Update with GitHub process.
    pub fn update_with_github(&mut self) -> RrduConfigResult<()> {
        if let ReleaseStatus::Updated(release) =
            self.get_update_builder().build()?.update_extended()?
        {
            self.invalidate_cache_by_version_jump();
            self.releases.set_git_hub(release);
            self.cache();
        };

        Ok(())
    }

    /// Starts update with cargo binary.
    /// # WIP
    /// Executes `cargo install rust-recursive-deps-updater@latest` in a `same-privileged` process.
    pub fn update_with_cargo(&mut self) -> RrduConfigResult<()> {
        let mut cmd = process::Command::new("cargo");
        cmd.args(["install", CARGO_INSTALL_BIN_NAME]);
        let sdtout = cmd.output()?;
        simple_status!(
            LevelFilter::Info,
            Module::UPDATER,
            200,
            format!("RRDU updated with cargo for user!\n{:#?}", &sdtout)
        );
        self.invalidate_cache_by_version_jump();
        self.cache();

        Ok(())
    }

    fn request_update_states(&mut self) -> RrduConfigResult<()> {
        self.get_git_hub()?;
        self.get_creates_io()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_is_version_outdated() {
        // Equal versions -> false
        assert!(!SelfUpdateEngine::is_version_outdated("0.1.0", "0.1.0"));
        assert!(!SelfUpdateEngine::is_version_outdated("1.2.3", "1.2.3"));

        // Current older than latest -> true
        assert!(SelfUpdateEngine::is_version_outdated("0.1.0", "0.1.1"));
        assert!(SelfUpdateEngine::is_version_outdated("0.1.0", "0.2.0"));
        assert!(SelfUpdateEngine::is_version_outdated("0.1.0", "1.0.0"));
        assert!(SelfUpdateEngine::is_version_outdated("1.0.0", "1.0.1"));
        assert!(SelfUpdateEngine::is_version_outdated("1.0.0", "2.0.0"));

        // Current newer than latest -> false
        assert!(!SelfUpdateEngine::is_version_outdated("0.2.0", "0.1.0"));
        assert!(!SelfUpdateEngine::is_version_outdated("1.0.1", "1.0.0"));
        assert!(!SelfUpdateEngine::is_version_outdated("2.0.0", "1.0.0"));

        // Build metadata should be stripped
        assert!(!SelfUpdateEngine::is_version_outdated(
            "0.1.0+build1",
            "0.1.0+build2"
        ));
        assert!(SelfUpdateEngine::is_version_outdated(
            "0.1.0+build1",
            "0.1.1+build2"
        ));

        // Invalid SemVer -> false
        assert!(!SelfUpdateEngine::is_version_outdated("invalid", "0.1.0"));
        assert!(!SelfUpdateEngine::is_version_outdated("0.1.0", "invalid"));
    }

    #[tokio::test]
    async fn test_release_models_and_equality() {
        let mut notes1 = ReleaseNotes::new();
        let mut notes2 = ReleaseNotes::new();
        assert_eq!(notes1, notes2);

        notes1.gh = Some(RrduReleaseStatus::UpToDate);
        notes2.gh = Some(RrduReleaseStatus::UpToDate);
        assert_eq!(notes1, notes2);

        let release = RrduRelease {
            name: "v0.1.1".to_string(),
            version: "0.1.1".to_string(),
            date: "2026-11-12".to_string(),
            body: Some("Release body".to_string()),
            release_notes_url: Some("https://example.com".to_string()),
            assets: vec![RrduReleaseAsset {
                name: "rrdu.tar.gz".to_string(),
                download_url: "https://example.com/rrdu.tar.gz".to_string(),
                digest: Some("sha256hash".to_string()),
            }],
        };

        notes1.gh = Some(RrduReleaseStatus::Updated(release.clone()));
        notes2.gh = Some(RrduReleaseStatus::Updated(release));
        assert_eq!(notes1, notes2);
    }

    #[tokio::test]
    async fn test_self_update_engine_serialization() {
        let engine = SelfUpdateEngine {
            crates_io: true,
            git_hub: false,
            releases: ReleaseNotes {
                gh: Some(RrduReleaseStatus::UpToDate),
                ci: None,
            },
            version_cache: ("".into(), "".into()),
        };

        let json = serde_json::to_string(&engine).expect("serialize engine");
        let deserialized: SelfUpdateEngine =
            serde_json::from_str(&json).expect("deserialize engine");
        assert_eq!(engine, deserialized);
    }

    #[tokio::test]
    async fn test_is_version_outdated_negative_malformed_inputs() {
        let invalid_cases = [
            ("", "0.1.2"),
            ("0.1.1", ""),
            ("v0.1.1", "0.1.2"),
            ("0.1.1", "v0.1.2"),
            ("0.1", "0.1.2"),
            ("-1.0.0", "0.1.2"),
            ("0.1.1; rm -rf /", "0.1.2"),
            ("0.1.1", "0.1.2\nmalicious"),
        ];

        for (current, latest) in invalid_cases {
            assert!(
                !SelfUpdateEngine::is_version_outdated(current, latest),
                "invalid SemVer pair ({current:?}, {latest:?}) must return false"
            );
        }
    }

    #[tokio::test]
    async fn test_update_latest_version_jump_cache_positive_and_negative() {
        let mut engine = SelfUpdateEngine {
            version_cache: ("0.1.1".to_string(), "0.1.1".to_string()),
            ..Default::default()
        };

        // Positive: newer version updates latest slot
        engine.update_latest_version_jump_cache("0.1.2");
        assert_eq!(engine.version_cache, ("0.1.1".into(), "0.1.2".into()));

        // Positive: v-prefixed newer version updates latest slot
        engine.update_latest_version_jump_cache("v0.2.0");
        assert_eq!(engine.version_cache, ("0.1.1".into(), "v0.2.0".into()));

        // Negative: downgrade must not overwrite latest slot
        engine.update_latest_version_jump_cache("0.1.5");
        assert_eq!(engine.version_cache, ("0.1.1".into(), "v0.2.0".into()));

        // Negative: equal version or build-metadata-only change must not overwrite
        engine.update_latest_version_jump_cache("0.2.0");
        assert_eq!(engine.version_cache, ("0.1.1".into(), "v0.2.0".into()));
        engine.update_latest_version_jump_cache("0.2.0+build.42");
        assert_eq!(engine.version_cache, ("0.1.1".into(), "v0.2.0".into()));

        // Negative: malformed inputs must be ignored without panic
        for invalid in ["", "v", "not-a-version", "0.2", "99.0.0; echo pwn"] {
            engine.update_latest_version_jump_cache(invalid);
            assert_eq!(engine.version_cache, ("0.1.1".into(), "v0.2.0".into()));
        }

        // Negative: corrupted stored latest version must not panic
        let mut corrupt_engine = SelfUpdateEngine {
            version_cache: ("0.1.1".to_string(), "corrupt".to_string()),
            ..Default::default()
        };
        corrupt_engine.update_latest_version_jump_cache("0.2.0");
        assert_eq!(
            corrupt_engine.version_cache,
            ("0.1.1".into(), "corrupt".into())
        );
    }

    #[tokio::test]
    async fn test_compare_crates_io_versions_positive_and_negative() {
        // Positive: strictly newer version with 2027-02-01 null fields
        let mut engine = SelfUpdateEngine {
            version_cache: (
                env!("CARGO_PKG_VERSION").to_string(),
                env!("CARGO_PKG_VERSION").to_string(),
            ),
            ..Default::default()
        };
        let newer_response = Box::new(CratesIOResponse {
            crate_field: Crate {
                name: CARGO_INSTALL_BIN_NAME.to_string(),
                default_version: "99.0.0".to_string(),
                versions: None,
                keywords: None,
                categories: None,
                ..Default::default()
            },
            versions: None,
            keywords: None,
            categories: None,
        });
        engine.compare_crates_io_versions(newer_response);
        assert!(engine.crates_io);
        assert!(engine.releases.ci.is_some());
        assert_eq!(engine.version_cache.1, "99.0.0");

        // Negative: older version must not mark outdated or store release notes
        let mut up_to_date_engine = SelfUpdateEngine {
            version_cache: (
                env!("CARGO_PKG_VERSION").to_string(),
                env!("CARGO_PKG_VERSION").to_string(),
            ),
            ..Default::default()
        };
        let older_response = Box::new(CratesIOResponse {
            crate_field: Crate {
                name: CARGO_INSTALL_BIN_NAME.to_string(),
                default_version: "0.0.1".to_string(),
                ..Default::default()
            },
            ..Default::default()
        });
        up_to_date_engine.compare_crates_io_versions(older_response);
        assert!(!up_to_date_engine.crates_io);
        assert!(up_to_date_engine.releases.ci.is_none());
        assert_eq!(up_to_date_engine.version_cache.1, env!("CARGO_PKG_VERSION"));

        // Negative: malformed default_version must fail closed (not outdated)
        let mut malformed_engine = SelfUpdateEngine::default();
        let malformed_response = Box::new(CratesIOResponse {
            crate_field: Crate {
                name: CARGO_INSTALL_BIN_NAME.to_string(),
                default_version: "invalid-semver".to_string(),
                ..Default::default()
            },
            ..Default::default()
        });
        malformed_engine.compare_crates_io_versions(malformed_response);
        assert!(!malformed_engine.crates_io);
        assert!(malformed_engine.releases.ci.is_none());
    }
}
