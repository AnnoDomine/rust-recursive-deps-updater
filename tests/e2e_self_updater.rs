use std::{collections::HashMap, fs};

use rrdu::{
    enums::CacheType,
    registry::{
        cache_registry::CacheRegistry,
        crates_io_response_structs::{Crate, CratesIOResponse},
    },
    self_updater::{
        controller::SelfUpdateController,
        engine::{
            ReleaseNotes, RrduRelease, RrduReleaseAsset, RrduReleaseStatus, SelfUpdateEngine,
        },
    },
};
use tempfile::Builder;

#[tokio::test]
async fn test_e2e_self_updater_cache_and_controller() {
    let mut cache: CacheRegistry<SelfUpdateEngine> = CacheRegistry::new(CacheType::SelfUpdate);

    let release = RrduRelease {
        name: "v0.1.1".to_string(),
        version: "0.1.1".to_string(),
        date: "2026-11-12T00:00:00Z".to_string(),
        body: Some("Test release body".to_string()),
        release_notes_url: Some(
            "https://github.com/AnnoDomine/rust-recursive-deps-updater/releases/tag/v0.1.1"
                .to_string(),
        ),
        assets: vec![RrduReleaseAsset {
            name: "rrdu-x86_64-unknown-linux-gnu.tar.gz".to_string(),
            download_url: "https://example.com/asset.tar.gz".to_string(),
            digest: Some("testdigest123".to_string()),
        }],
    };

    let engine = SelfUpdateEngine {
        crates_io: true,
        git_hub: true,
        releases: ReleaseNotes {
            gh: Some(RrduReleaseStatus::Updated(release)),
            ci: None,
        },
        version_cache: ("v0.1.1".to_string(), "v0.1.1".to_string()),
    };

    // 1. Add entry to cache and persist
    cache.add_cache_entry("self_update", engine.clone());
    assert!(cache.get_cache_entry("self_update").is_some());

    // 2. Validate cache entry retrieved matches persisted
    let cached_entry = cache
        .get_cache_entry("self_update")
        .expect("cache entry should exist");
    assert_eq!(&engine, &cached_entry);
    assert!(cached_entry.git_hub);
    assert!(cached_entry.crates_io);

    // 3. Initialize controller with the cached engine
    let controller = SelfUpdateController {
        engine: Some(cached_entry.clone()),
    };

    assert!(controller.engine.is_some());

    // 4. Verify SemVer outdated logic
    assert!(SelfUpdateEngine::is_version_outdated("0.1.0", "0.1.1"));
    assert!(!SelfUpdateEngine::is_version_outdated("0.1.1", "0.1.0"));
    assert!(!SelfUpdateEngine::is_version_outdated("0.1.0", "0.1.0"));
}

#[tokio::test]
async fn test_e2e_self_updater_negative_and_2027_nullable_cache() {
    let temp = Builder::new()
        .prefix("test_e2e_self_update_neg_")
        .tempdir_in(".")
        .expect("create temporary directory");
    let cache_path = temp.path().join("self_update_cache.bin");

    // 1. Deserialize a 2027-02-01 style crates.io response with null fields and cache it
    let response = CratesIOResponse {
        crate_field: Crate {
            id: "example-crate".to_string(),
            name: "example-crate".to_string(),
            default_version: "0.1.2".to_string(),
            versions: None,
            keywords: None,
            categories: None,
            ..Default::default()
        },
        versions: None,
        keywords: None,
        categories: None,
    };

    let engine = SelfUpdateEngine {
        crates_io: true,
        git_hub: false,
        releases: ReleaseNotes {
            gh: None,
            ci: Some(response.crate_field),
        },
        version_cache: ("0.1.1".to_string(), "0.1.2".to_string()),
    };

    let mut cache: CacheRegistry<SelfUpdateEngine> = CacheRegistry {
        cache: HashMap::new(),
        cache_type: CacheType::SelfUpdate,
    };
    cache.add_cache_entry("self_update", engine.clone());
    cache.save_cache(Some(&cache_path));

    let reloaded = cache
        .get_reponse_deserialised(&cache_path)
        .expect("persisted self-update cache with null crates.io fields must deserialize");
    let entry = reloaded
        .get("self_update")
        .expect("self_update key must exist");
    assert_eq!(entry.response, engine);
    assert!(entry.response.releases.ci.is_some());

    // 2. Negative: malformed SemVer strings must fail closed (false)
    assert!(!SelfUpdateEngine::is_version_outdated("", "0.1.2"));
    assert!(!SelfUpdateEngine::is_version_outdated("0.1.1", ""));
    assert!(!SelfUpdateEngine::is_version_outdated("v0.1.1", "v0.1.2"));
    assert!(!SelfUpdateEngine::is_version_outdated(
        "not-a-version",
        "0.1.2"
    ));

    // 3. Negative: corrupted cache file on disk must return Err(()) without panicking
    let corrupt_path = temp.path().join("corrupt_self_update.bin");
    fs::write(&corrupt_path, "{invalid json payload").expect("write corrupted cache");
    assert!(cache.get_reponse_deserialised(&corrupt_path).is_err());
}
