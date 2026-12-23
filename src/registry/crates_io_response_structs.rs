//! Response structures for the crates.io REST API (`/api/v1/crates/<crate>`).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Top-level response returned by the crates.io crate metadata API.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CratesIOResponse {
    /// Root crate metadata object.
    #[serde(rename = "crate")]
    pub crate_field: Crate,
    /// List of published release versions.
    #[serde(default)]
    pub versions: Option<Vec<Version>>,
    /// Associated search keywords.
    #[serde(default)]
    pub keywords: Option<Vec<Keyword>>,
    /// Associated categories.
    #[serde(default)]
    pub categories: Option<Vec<Category>>,
}

/// Metadata describing a crate on crates.io.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Crate {
    /// Unique crate identifier.
    pub id: String,
    /// Package name.
    pub name: String,
    /// Timestamp when the crate was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    /// Internal version IDs.
    #[serde(default)]
    pub versions: Option<Vec<i64>>,
    /// Keyword tags.
    #[serde(default)]
    pub keywords: Option<Vec<String>>,
    /// Category slugs.
    #[serde(default)]
    pub categories: Option<Vec<String>>,
    /// Badges configured for the crate.
    pub badges: Vec<Value>,
    /// Timestamp when the crate was first published.
    #[serde(rename = "created_at")]
    pub created_at: String,
    /// Total all-time download count.
    pub downloads: i64,
    /// Download count over the last 90 days.
    #[serde(rename = "recent_downloads")]
    pub recent_downloads: i64,
    /// Default version string.
    #[serde(rename = "default_version")]
    pub default_version: String,
    /// Total number of versions released.
    #[serde(rename = "num_versions")]
    pub num_versions: i64,
    /// Whether the crate has been yanked.
    pub yanked: bool,
    /// Highest version string released.
    #[serde(rename = "max_version")]
    pub max_version: String,
    /// Most recently published version string.
    #[serde(rename = "newest_version")]
    pub newest_version: String,
    /// Highest stable non-prerelease version string.
    #[serde(rename = "max_stable_version")]
    pub max_stable_version: String,
    /// Short crate description.
    pub description: Option<String>,
    /// Project homepage URL.
    pub homepage: Option<String>,
    /// Documentation URL.
    pub documentation: Option<String>,
    /// Source repository URL.
    pub repository: Option<String>,
    /// Navigation endpoints for this crate.
    pub links: Links,
    /// Whether search query matched this crate exactly.
    #[serde(rename = "exact_match")]
    pub exact_match: bool,
    /// Whether crate is restricted to trusted publishing.
    #[serde(rename = "trustpub_only")]
    pub trustpub_only: bool,
}

/// API navigation endpoints for a crate.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Links {
    /// Version downloads API endpoint.
    #[serde(rename = "version_downloads")]
    pub version_downloads: String,
    /// Versions API endpoint.
    pub versions: Value,
    /// Crate owners API endpoint.
    pub owners: String,
    /// Owner team API endpoint.
    #[serde(rename = "owner_team")]
    pub owner_team: String,
    /// Owner user API endpoint.
    #[serde(rename = "owner_user")]
    pub owner_user: String,
    /// Reverse dependencies API endpoint.
    #[serde(rename = "reverse_dependencies")]
    pub reverse_dependencies: String,
}

/// Metadata for a specific release version of a crate.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    /// Internal version record identifier.
    pub id: i64,
    /// Crate name.
    #[serde(rename = "crate")]
    pub crate_field: String,
    /// SemVer version string.
    pub num: String,
    /// Download path for the package tarball.
    #[serde(rename = "dl_path")]
    pub dl_path: String,
    /// Path to rendered README.
    #[serde(rename = "readme_path")]
    pub readme_path: String,
    /// Last update timestamp for this version.
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    /// Publication timestamp.
    #[serde(rename = "created_at")]
    pub created_at: String,
    /// Download count for this specific version.
    pub downloads: i64,
    /// Feature flag configuration.
    pub features: HashMap<String, Vec<String>>,
    /// Whether this specific release has been yanked.
    pub yanked: bool,
    /// Optional rationale message when yanked.
    #[serde(rename = "yank_message")]
    pub yank_message: Value,
    /// Shared library linkage data.
    #[serde(rename = "lib_links")]
    pub lib_links: Value,
    /// SPDX license expression.
    pub license: Option<String>,
    /// Navigation endpoints for this version.
    pub links: Links2,
    /// Package file size in bytes.
    #[serde(rename = "crate_size")]
    pub crate_size: i64,
    /// Publisher user information.
    #[serde(rename = "published_by")]
    pub published_by: Option<PublishedBy>,
    /// Audit history events.
    #[serde(rename = "audit_actions")]
    pub audit_actions: Vec<AuditAction>,
    /// SHA-256 package checksum.
    pub checksum: String,
    /// Minimum Supported Rust Version (MSRV).
    #[serde(rename = "rust_version")]
    pub rust_version: Option<String>,
    /// Whether the package contains a library target.
    #[serde(rename = "has_lib")]
    pub has_lib: Option<bool>,
    /// Binary target names provided.
    #[serde(rename = "bin_names")]
    pub bin_names: Option<Vec<Value>>,
    /// Rust edition used.
    pub edition: Option<String>,
    /// Release-specific description.
    pub description: Option<String>,
    /// Homepage URL.
    pub homepage: Option<String>,
    /// Documentation URL.
    pub documentation: Option<String>,
    /// Source code repository URL.
    pub repository: Option<String>,
    /// Trusted publisher provenance information.
    #[serde(rename = "trustpub_data")]
    pub trustpub_data: Value,
    /// Source code line count statistics.
    pub linecounts: Linecounts,
}

/// Navigation endpoints for a specific crate release.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Links2 {
    /// Dependencies API endpoint.
    pub dependencies: String,
    /// Version downloads API endpoint.
    #[serde(rename = "version_downloads")]
    pub version_downloads: String,
    /// Authors API endpoint.
    pub authors: String,
}

/// User who published a crate release.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishedBy {
    /// User account ID.
    pub id: i64,
    /// User login username.
    pub login: String,
    /// User display name.
    pub name: Option<String>,
    /// Avatar image URL.
    pub avatar: Option<String>,
    /// Profile URL.
    pub url: Option<String>,
    /// Whether GitHub username matches login.
    #[serde(rename = "github_username_matches")]
    pub github_username_matches: bool,
    /// Account creation timestamp.
    #[serde(rename = "created_at")]
    pub created_at: String,
}

/// Audit event action logged for a release.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditAction {
    /// Action performed (e.g. `publish`, `yank`).
    pub action: String,
    /// User who performed the action.
    pub user: User,
    /// Action timestamp.
    pub time: String,
}

/// User profile details on crates.io.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    /// User account ID.
    pub id: i64,
    /// Login handle.
    pub login: String,
    /// Display name.
    pub name: Option<String>,
    /// Avatar image URL.
    pub avatar: Option<String>,
    /// Profile URL.
    pub url: Option<String>,
    /// Whether GitHub username matches login.
    #[serde(rename = "github_username_matches")]
    pub github_username_matches: bool,
    /// Account creation timestamp.
    #[serde(rename = "created_at")]
    pub created_at: String,
}

/// Source line count metrics for a crate package.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Linecounts {
    /// Language-specific line count breakdowns.
    pub languages: HashMap<String, Languages>,
    /// Total lines of code across all files.
    #[serde(rename = "total_code_lines")]
    pub total_code_lines: i64,
    /// Total lines of comments across all files.
    #[serde(rename = "total_comment_lines")]
    pub total_comment_lines: i64,
}

/// Line counts for a single programming language.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Languages {
    /// Number of code lines.
    #[serde(rename = "code_lines")]
    pub code_lines: i64,
    /// Number of comment lines.
    #[serde(rename = "comment_lines")]
    pub comment_lines: i64,
    /// Number of files written in this language.
    pub files: i64,
}

/// Search keyword associated with a crate.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Keyword {
    /// Unique keyword ID.
    pub id: String,
    /// Keyword string.
    pub keyword: String,
    /// Creation timestamp.
    #[serde(rename = "created_at")]
    pub created_at: String,
    /// Number of crates tagged with this keyword.
    #[serde(rename = "crates_cnt")]
    pub crates_cnt: i64,
}

/// Category taxonomy assigned to a crate.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    /// Unique category ID.
    pub id: String,
    /// Human-readable category title.
    pub category: String,
    /// Category URL slug.
    pub slug: String,
    /// Category description.
    pub description: String,
    /// Creation timestamp.
    #[serde(rename = "created_at")]
    pub created_at: String,
    /// Number of crates categorized under this tag.
    #[serde(rename = "crates_cnt")]
    pub crates_cnt: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_crate_json(versions: &str, keywords: &str, categories: &str) -> String {
        format!(
            r#"{{
                "id": "example-crate",
                "name": "example-crate",
                "updated_at": "2026-12-22T10:00:00.000000Z",
                "versions": {versions},
                "keywords": {keywords},
                "categories": {categories},
                "badges": [],
                "created_at": "2026-01-01T00:00:00.000000Z",
                "downloads": 100,
                "recent_downloads": 50,
                "default_version": "0.1.2",
                "num_versions": 3,
                "yanked": false,
                "max_version": "0.1.2",
                "newest_version": "0.1.2",
                "max_stable_version": "0.1.2",
                "description": "Synthetic crate description.",
                "homepage": "https://example.invalid",
                "documentation": "https://example.invalid/docs",
                "repository": "https://example.invalid/repo",
                "links": {{
                    "version_downloads": "/api/v1/crates/example-crate/downloads",
                    "versions": "/api/v1/crates/example-crate/versions",
                    "owners": "/api/v1/crates/example-crate/owners",
                    "owner_team": "/api/v1/crates/example-crate/owner_team",
                    "owner_user": "/api/v1/crates/example-crate/owner_user",
                    "reverse_dependencies": "/api/v1/crates/example-crate/reverse_dependencies"
                }},
                "exact_match": false,
                "trustpub_only": false
            }}"#
        )
    }

    #[tokio::test]
    async fn test_crates_io_response_with_2027_null_fields() {
        let crate_obj = minimal_crate_json("null", "null", "null");
        let payload = format!(
            r#"{{
                "crate": {crate_obj},
                "versions": null,
                "keywords": null,
                "categories": null
            }}"#
        );

        let parsed: CratesIOResponse =
            serde_json::from_str(&payload).expect("2027-02-01 null payload must deserialize");

        assert_eq!(parsed.crate_field.name, "example-crate");
        assert_eq!(parsed.crate_field.default_version, "0.1.2");
        assert!(parsed.crate_field.versions.is_none());
        assert!(parsed.crate_field.keywords.is_none());
        assert!(parsed.crate_field.categories.is_none());
        assert!(parsed.versions.is_none());
        assert!(parsed.keywords.is_none());
        assert!(parsed.categories.is_none());
    }

    #[tokio::test]
    async fn test_crates_io_response_with_omitted_nullable_fields() {
        let payload = r#"{
            "crate": {
                "id": "example-crate",
                "name": "example-crate",
                "updated_at": "2026-12-22T10:00:00.000000Z",
                "badges": [],
                "created_at": "2026-01-01T00:00:00.000000Z",
                "downloads": 10,
                "recent_downloads": 5,
                "default_version": "1.0.0",
                "num_versions": 1,
                "yanked": false,
                "max_version": "1.0.0",
                "newest_version": "1.0.0",
                "max_stable_version": "1.0.0",
                "description": null,
                "homepage": null,
                "documentation": null,
                "repository": null,
                "links": {
                    "version_downloads": "/api/v1/crates/example-crate/downloads",
                    "versions": "/api/v1/crates/example-crate/versions",
                    "owners": "/api/v1/crates/example-crate/owners",
                    "owner_team": "/api/v1/crates/example-crate/owner_team",
                    "owner_user": "/api/v1/crates/example-crate/owner_user",
                    "reverse_dependencies": "/api/v1/crates/example-crate/reverse_dependencies"
                },
                "exact_match": false,
                "trustpub_only": false
            }
        }"#;

        let parsed: CratesIOResponse =
            serde_json::from_str(payload).expect("omitted nullable fields must default to None");

        assert!(parsed.crate_field.versions.is_none());
        assert!(parsed.crate_field.keywords.is_none());
        assert!(parsed.crate_field.categories.is_none());
        assert!(parsed.versions.is_none());
        assert!(parsed.keywords.is_none());
        assert!(parsed.categories.is_none());
    }

    #[tokio::test]
    async fn test_crates_io_response_with_include_default_version_shape() {
        let crate_obj = minimal_crate_json(
            "null",
            r#"["cli", "semver"]"#,
            r#"["command-line-utilities"]"#,
        );
        let payload = format!(
            r#"{{
                "crate": {crate_obj},
                "versions": [
                    {{
                        "id": 1001,
                        "crate": "example-crate",
                        "num": "0.1.2",
                        "dl_path": "/api/v1/crates/example-crate/0.1.2/download",
                        "readme_path": "/api/v1/crates/example-crate/0.1.2/readme",
                        "updated_at": "2026-12-22T10:00:00.000000Z",
                        "created_at": "2026-12-22T10:00:00.000000Z",
                        "downloads": 15,
                        "features": {{}},
                        "yanked": false,
                        "yank_message": null,
                        "lib_links": null,
                        "license": "GPL-3.0-or-later",
                        "links": {{
                            "dependencies": "/api/v1/crates/example-crate/0.1.2/dependencies",
                            "version_downloads": "/api/v1/crates/example-crate/0.1.2/downloads",
                            "authors": "/api/v1/crates/example-crate/0.1.2/authors"
                        }},
                        "crate_size": 1024,
                        "published_by": {{
                            "id": 1,
                            "login": "example_actor",
                            "name": "Example Actor",
                            "avatar": "https://example.invalid/avatar.png",
                            "url": "https://example.invalid/example_actor",
                            "github_username_matches": true,
                            "created_at": "2026-01-01T00:00:00.000000Z"
                        }},
                        "audit_actions": [],
                        "checksum": "0000000000000000000000000000000000000000000000000000000000000000",
                        "rust_version": "1.98.1",
                        "has_lib": true,
                        "bin_names": ["example-bin"],
                        "edition": "2024",
                        "description": "Synthetic crate description.",
                        "homepage": "https://example.invalid",
                        "documentation": "https://example.invalid/docs",
                        "repository": "https://example.invalid/repo",
                        "trustpub_data": null,
                        "linecounts": {{
                            "languages": {{}},
                            "total_code_lines": 100,
                            "total_comment_lines": 20
                        }}
                    }}
                ],
                "keywords": [
                    {{
                        "id": "cli",
                        "keyword": "cli",
                        "created_at": "2026-01-01T00:00:00.000000Z",
                        "crates_cnt": 10
                    }}
                ],
                "categories": [
                    {{
                        "id": "command-line-utilities",
                        "category": "Command line utilities",
                        "slug": "command-line-utilities",
                        "description": "CLI apps.",
                        "created_at": "2026-01-01T00:00:00.000000Z",
                        "crates_cnt": 5
                    }}
                ]
            }}"#
        );

        let parsed: CratesIOResponse =
            serde_json::from_str(&payload).expect("include query payload must deserialize");

        assert!(parsed.crate_field.versions.is_none());
        assert_eq!(parsed.crate_field.keywords.as_ref().map(Vec::len), Some(2));
        assert_eq!(
            parsed.crate_field.categories.as_ref().map(Vec::len),
            Some(1)
        );
        assert_eq!(parsed.versions.as_ref().map(Vec::len), Some(1));
        assert_eq!(parsed.keywords.as_ref().map(Vec::len), Some(1));
        assert_eq!(parsed.categories.as_ref().map(Vec::len), Some(1));

        let roundtrip_json = serde_json::to_string(&parsed).expect("serialize response");
        let roundtrip: CratesIOResponse =
            serde_json::from_str(&roundtrip_json).expect("deserialize roundtrip");
        assert_eq!(parsed, roundtrip);
    }

    #[tokio::test]
    async fn test_crates_io_response_negative_malformed_and_invalid_types() {
        // Missing required root `crate` object
        assert!(serde_json::from_str::<CratesIOResponse>("{}").is_err());

        // Null `crate` root object
        assert!(serde_json::from_str::<CratesIOResponse>(r#"{"crate": null}"#).is_err());

        // Truncated JSON payload
        assert!(serde_json::from_str::<CratesIOResponse>(r#"{"crate": {"id": "broken""#).is_err());

        // Wrong type for top-level `versions` (string instead of array or null)
        let valid_crate = minimal_crate_json("null", "null", "null");
        let bad_top_versions = format!(r#"{{"crate": {valid_crate}, "versions": "invalid"}}"#);
        assert!(serde_json::from_str::<CratesIOResponse>(&bad_top_versions).is_err());

        // Wrong type for top-level `keywords` (number instead of array or null)
        let bad_top_keywords = format!(r#"{{"crate": {valid_crate}, "keywords": 123}}"#);
        assert!(serde_json::from_str::<CratesIOResponse>(&bad_top_keywords).is_err());

        // Wrong type for nested `crate.keywords` (number instead of array or null)
        let bad_crate_keywords = minimal_crate_json("null", "42", "null");
        let bad_nested_kw_payload = format!(r#"{{"crate": {bad_crate_keywords}}}"#);
        assert!(serde_json::from_str::<CratesIOResponse>(&bad_nested_kw_payload).is_err());

        // Wrong type for nested `crate.categories` (object instead of array or null)
        let bad_crate_categories = minimal_crate_json("null", "null", "{}");
        let bad_nested_cat_payload = format!(r#"{{"crate": {bad_crate_categories}}}"#);
        assert!(serde_json::from_str::<CratesIOResponse>(&bad_nested_cat_payload).is_err());

        // Wrong type for nested `crate.versions` (string instead of Vec<i64> or null)
        let bad_crate_versions = minimal_crate_json(r#"["not-an-int"]"#, "null", "null");
        let bad_nested_ver_payload = format!(r#"{{"crate": {bad_crate_versions}}}"#);
        assert!(serde_json::from_str::<CratesIOResponse>(&bad_nested_ver_payload).is_err());
    }
}
