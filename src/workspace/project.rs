//! Representation of projects and dependencies.
//!
//! Provides models and parsers to inspect `Cargo.toml` manifests, map dependency sections,
//! evaluate version differences against SemVer rules, and coordinate registry version fetching.

use crate::{
    config::rrdu_toml::{RrduTomlConfig, TomlWorkspace},
    constants::*,
    enums::*,
    errors::*,
    functions::*,
    logger::status_codes::Module,
    meta_status,
    registry::client::Client,
    simple_status,
    updater::engine::UpdateEngine,
};
use std::{collections::BTreeMap, path::PathBuf};
use std::{collections::HashMap, fmt::Display};
use toml_edit::*;

impl DependencyEntry {
    /// Entry function for parsing a dependency entry from a TOML item.
    ///
    /// Handles simple string versions, inline tables, and standard tables.
    /// If a format is unsupported or missing required keys, returns `None`.
    ///
    /// # Arguments
    /// * `key` - The manifest TOML key for the dependency.
    /// * `item` - The TOML AST item to parse.
    ///
    /// # Returns
    /// An initialized [`DependencyEntry`] if valid, or `None` if the format is unsupported.
    pub fn new(key: &str, item: &Item) -> Option<Self> {
        match item {
            Item::Value(val @ Value::String(_)) => Some(Self::Simple(SimpleDependency {
                toml_key: key.to_string(),
                version: Self::validate_version_definition(val),
            })),
            Item::Value(Value::InlineTable(inline)) => Some(Self::parse_inline(key, inline)),
            Item::Table(table) => Some(Self::parse_table(key, table)),
            _ => None,
        }
    }

    /// Function to parse inline DEPENDENCY definitions.
    ///
    /// ```toml
    /// web-sys = { version = "0.3", features = [...] }
    /// ```
    fn parse_inline(key: &str, item: &InlineTable) -> Self {
        let keys: Vec<String> = item.iter().map(|(k, _v)| k.to_string()).collect();
        let version = match Self::is_unsupported(&keys) {
            Some(def) => def,
            None => Self::validate_version_key(item.get("version")),
        };
        let package = match item.get("package").and_then(|p| p.as_str()) {
            Some(p) => p.to_string(),
            None => key.to_string(),
        };
        Self::Inline(InlineDependency {
            toml_key: key.to_string(),
            package,
            version,
        })
    }

    /// Function to parse array table dependency definitions.
    ///
    /// ```toml
    /// [dependencies.serde]
    /// version = "3.0.0"
    /// # OR
    /// [dependencies.my_serde]
    /// version = "3.0.0"
    /// package = "serde"
    /// ```
    fn parse_table(key: &str, table: &Table) -> Self {
        let keys: Vec<String> = table.iter().map(|(k, _v)| k.to_string()).collect();
        let version = match Self::is_unsupported(&keys) {
            Some(def) => def,
            None => Self::validate_version_key(table.get("version").and_then(|i| i.as_value())),
        };
        let package = match table.get("package").and_then(|p| p.as_str()) {
            Some(p) => p.to_string(),
            None => key.to_string(),
        };
        Self::Table(TableDependency {
            toml_key: key.to_string(),
            package,
            version,
        })
    }

    /// Validate the keys does not includes a unsuported dependency definition (git, path,...).
    fn is_unsupported(keys: &[String]) -> Option<DependencyVersion> {
        let mut unsupported_list: Vec<String> = Vec::new();
        for key in keys {
            if UNSUPPORTED_DEPENDENCY_KEYS.contains(&key.as_str()) {
                unsupported_list.push(key.clone());
            }
        }
        if !unsupported_list.is_empty() {
            Some(DependencyVersion::UnsupportedKeys {
                keys: unsupported_list,
            })
        } else {
            None
        }
    }

    /// Validate the key 'version' is present in the definition
    fn validate_version_key(key: Option<&Value>) -> DependencyVersion {
        match key {
            Some(v) => Self::validate_version_definition(v),
            None => DependencyVersion::MissingRequired {
                fields: vec!["version".to_string()],
            },
        }
    }

    /// Validate the version value is supported (type: str)
    fn validate_version_definition(value: &Value) -> DependencyVersion {
        match value.as_str() {
            Some(s) => DependencyVersion::Supported(s.to_string()),
            None => DependencyVersion::UnsupportedValue(value.to_string().trim().to_string()),
        }
    }

    /// Return the dependency name (from crates.io)
    pub fn package(&self) -> &str {
        match self {
            Self::Simple(d) => &d.toml_key,
            Self::Inline(d) => &d.package,
            Self::Table(d) => &d.package,
        }
    }

    /// Return the key of a dependency defined in Cargo.toml
    pub fn toml_key(&self) -> &str {
        match self {
            Self::Simple(d) => &d.toml_key,
            Self::Inline(d) => &d.toml_key,
            Self::Table(d) => &d.toml_key,
        }
    }

    /// Return the version value based on DependencyVersion enum
    pub fn version(&self) -> &DependencyVersion {
        match self {
            Self::Simple(d) => &d.version,
            Self::Inline(d) => &d.version,
            Self::Table(d) => &d.version,
        }
    }

    /// Return the 'crates.io' package name, if the dependency us supported. else None
    pub fn is_dep_included(&self) -> Result<&str, DependencyRow> {
        match &self.version() {
            DependencyVersion::Supported(_) => Ok(self.package()),
            _ => Err(self.get_dependency_row_valus(None)),
        }
    }

    /// Returns `true` if this dependency version specification is supported for updates.
    ///
    /// # Returns
    /// `true` if the dependency uses a supported crates.io version requirement.
    pub fn is_support(&self) -> bool {
        matches!(self.version(), DependencyVersion::Supported(_))
    }

    /// Extracts the SemVer operator prefix (e.g. `^`, `~`, `=`) from the dependency version.
    ///
    /// # Returns
    /// An `Option<String>` containing the operator prefix, or `None` if absent.
    pub fn get_version_prefix(&self) -> Option<String> {
        let raw_version = self.version();
        if let DependencyVersion::Supported(v) = raw_version {
            let major: &str = v.split('.').collect::<Vec<&str>>()[0];
            let prefix = major.trim().trim_matches(|c: char| c.is_ascii_digit());
            if !prefix.is_empty() {
                return Some(prefix.to_string());
            }
        }
        None
    }

    /// Updates the dependency version in-place to the new target version.
    ///
    /// # Arguments
    /// * `new_version` - The formatted new version string.
    ///
    /// # Returns
    /// A reference to self.
    pub fn update_in_entry(&mut self, new_version: &str) -> &Self {
        match self {
            Self::Simple(d) => d.version = DependencyVersion::Supported(new_version.to_string()),
            Self::Inline(d) => d.version = DependencyVersion::Supported(new_version.to_string()),
            Self::Table(d) => d.version = DependencyVersion::Supported(new_version.to_string()),
        };
        self
    }

    /// Return the values needed for the DEPENDENCY row inside the CI and the CLI
    ///
    /// # Arguments
    /// * `latest` - The latest available version from the registry, if fetched.
    ///
    /// # Returns
    /// `(Boolean, Boolean, String)`: is_latest, needs_migration, message
    pub fn get_dependency_row_valus(&self, latest: Option<String>) -> DependencyRow {
        let version = self.version();
        match version {
            DependencyVersion::Supported(v) => match latest {
                Some(l) => {
                    let (is_latest, needs_migration) = self.check_if_latest(&l);
                    let message = match &is_latest {
                        Boolean::True => v.to_string(),
                        Boolean::False => format!("{:} -> {:}", v, l),
                    };
                    (is_latest, needs_migration, message)
                }
                None => (
                    Boolean::True,
                    Boolean::False,
                    format!("Scan not fullfilled for dependency: '{:}'", self.package()),
                ),
            },
            // All invalid versions are latest by default and do not need a dependency migration.
            DependencyVersion::UnsupportedKeys { keys } => {
                let key_string = if keys.len() > 1 { "keys" } else { "key" };
                (
                    Boolean::True,
                    Boolean::False,
                    format!("Unsupported {:}: {:}", key_string, keys.join(", ")),
                )
            }
            DependencyVersion::MissingRequired { fields } => (
                Boolean::True,
                Boolean::False,
                format!("Missing: {:}", fields.join(", ")),
            ),
            DependencyVersion::UnsupportedValue(v) => (
                Boolean::True,
                Boolean::False,
                format!("Unsupported value: {:}", v),
            ),
            DependencyVersion::Excluded(r) => (Boolean::True, Boolean::False, r.to_string()),
        }
    }

    /// Extracts a clean numeric SemVer version from requirement strings like `^1.2.3`, `~0.3`, or `1.0`.
    ///
    /// # Arguments
    /// * `raw` - Raw version specification string from `Cargo.toml`.
    ///
    /// # Returns
    /// An `Option<semver::Version>` if parsing was successful, or `None` if invalid.
    pub fn parse_base_version(raw: &str) -> Option<semver::Version> {
        let trimmed = raw.trim().trim_start_matches(|c: char| !c.is_ascii_digit());
        let dot_count = trimmed.chars().filter(|&c| c == '.').count();
        let normalized = match dot_count {
            0 => format!("{}.0.0", trimmed),
            1 => format!("{}.0", trimmed),
            _ => trimmed.to_string(),
        };
        semver::Version::parse(&normalized).ok()
    }

    /// Check if the current version is the latest and when, if the latest could be need a migration
    ///
    /// # Arguments
    /// * `latest` - The latest version string to compare against.
    ///
    /// # Returns
    /// `(Boolean, Boolean)`: `(is_latest, needs_migration)`
    pub fn check_if_latest(&self, latest: &str) -> (Boolean, Boolean) {
        let current_raw = match self.version() {
            DependencyVersion::Supported(v) => v.as_str(),
            _ => return (Boolean::True, Boolean::False),
        };

        let (Some(mut current_ver), Ok(mut latest_ver)) = (
            Self::parse_base_version(current_raw),
            semver::Version::parse(latest),
        ) else {
            return (Boolean::True, Boolean::False);
        };

        // SemVer 2.0 needs to cut by the build-metadate
        current_ver.build = semver::BuildMetadata::EMPTY;
        latest_ver.build = semver::BuildMetadata::EMPTY;

        if current_ver >= latest_ver {
            return (Boolean::True, Boolean::False);
        }

        // Installed version is older than latest -> is_latest = False
        let needs_migration = if current_ver.major >= 1 {
            latest_ver.major > current_ver.major
        } else if current_ver.minor >= 1 {
            latest_ver.major > 0 || latest_ver.minor > current_ver.minor
        } else {
            // In 0.0.x every bump is breaking
            latest_ver != current_ver
        };

        let migration_bool = if needs_migration {
            Boolean::True
        } else {
            Boolean::False
        };

        (Boolean::False, migration_bool)
    }

    /// Mark the dependency as excluded with a provided reason.
    ///
    /// # Arguments
    /// * `reason` - The reason for exclusion.
    pub fn exclude_dep(&mut self, reason: &ExcludeReason) {
        match self {
            Self::Simple(d) => d.version = DependencyVersion::Excluded(reason.clone()),
            Self::Inline(d) => d.version = DependencyVersion::Excluded(reason.clone()),
            Self::Table(d) => d.version = DependencyVersion::Excluded(reason.clone()),
        };
    }

    /// Returns true if the dependency is excluded.
    pub fn is_excluded(&self) -> bool {
        matches!(self.version(), DependencyVersion::Excluded(..))
    }
}

impl std::fmt::Display for DependencySection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Normal => write!(f, "dependencies"),
            Self::Dev => write!(f, "dev-dependencies"),
            Self::Build => write!(f, "build-dependencies"),
            Self::Workspace => write!(f, "workspace.dependencies"),
            Self::Target { target, kind } => {
                let kind_str = match kind {
                    TargetDepKind::Normal => "dependencies",
                    TargetDepKind::Dev => "dev-dependencies",
                    TargetDepKind::Build => "build-dependencies",
                };
                write!(f, "target.{target}.{kind_str}")
            }
            Self::Table { parent, toml_key } => {
                write!(f, "{parent}.{toml_key}")
            }
        }
    }
}

impl DependencySection {
    /// Parses a section header string into a structured [`DependencySection`].
    ///
    /// # Arguments
    /// * `section` - Section string (e.g. `dependencies`, `target.x86_64.dev-dependencies`).
    ///
    /// # Returns
    /// The corresponding [`DependencySection`], or `None` if unrecognized.
    pub fn new(section: &str) -> Option<Self> {
        match section {
            "dependencies" => Some(Self::Normal),
            "dev-dependencies" => Some(Self::Dev),
            "build-dependencies" => Some(Self::Build),
            "workspace.dependencies" => Some(Self::Workspace),
            _ => match section.rsplit_once(".") {
                Some((p, s)) => match Self::get_target_kind(s) {
                    Some(k) => p.strip_prefix("target.").map(|target| Self::Target {
                        target: target.to_string(),
                        kind: k,
                    }),
                    None => Self::new(p).map(|parent| Self::Table {
                        parent: Box::new(parent),
                        toml_key: (&s).to_string(),
                    }),
                },
                None => None,
            },
        }
    }

    /// Resolves target dependency kind from a suffix string.
    ///
    /// # Arguments
    /// * `kind` - Section kind suffix (e.g. `dependencies`, `dev-dependencies`).
    ///
    /// # Returns
    /// The corresponding [`TargetDepKind`], or `None`.
    pub fn get_target_kind(kind: &str) -> Option<TargetDepKind> {
        match kind {
            "dependencies" => Some(TargetDepKind::Normal),
            "dev-dependencies" => Some(TargetDepKind::Dev),
            "build-dependencies" => Some(TargetDepKind::Build),
            _ => None,
        }
    }

    /// Retrieves a mutable reference to the table corresponding to this section in the manifest.
    ///
    /// # Arguments
    /// * `doc` - Mutable reference to the TOML document.
    ///
    /// # Returns
    /// A mutable [`TableLike`] reference if the section exists.
    pub fn get_table_mut<'a>(&self, doc: &'a mut DocumentMut) -> Option<&'a mut dyn TableLike> {
        match self {
            Self::Normal => doc["dependencies"].as_table_like_mut(),
            Self::Dev => doc["dev-dependencies"].as_table_like_mut(),
            Self::Build => doc["build-dependencies"].as_table_like_mut(),
            Self::Workspace => doc["workspace"]["dependencies"].as_table_like_mut(),
            Self::Target { target, kind } => {
                let kind_str = match kind {
                    TargetDepKind::Normal => "dependencies",
                    TargetDepKind::Dev => "dev-dependencies",
                    TargetDepKind::Build => "build-dependencies",
                };
                doc["target"][target][kind_str].as_table_like_mut()
            }
            Self::Table { parent, toml_key } => {
                let parent_table = parent.get_table_mut(doc)?;
                parent_table
                    .get_mut(toml_key)
                    .and_then(|item| item.as_table_like_mut())
            }
        }
    }

    /// Retrieves a reference to the AST item corresponding to this section in the manifest.
    ///
    /// # Arguments
    /// * `doc` - Reference to the TOML document.
    ///
    /// # Returns
    /// A reference to the [`Item`] if found.
    pub fn get_item<'a>(&self, doc: &'a DocumentMut) -> Option<&'a Item> {
        match self {
            Self::Normal => Some(&doc["dependencies"]),
            Self::Dev => Some(&doc["dev-dependencies"]),
            Self::Build => Some(&doc["build-dependencies"]),
            Self::Workspace => Some(&doc["workspace"]["dependencies"]),
            Self::Target { target, kind } => {
                let kind_str = match kind {
                    TargetDepKind::Normal => "dependencies",
                    TargetDepKind::Dev => "dev-dependencies",
                    TargetDepKind::Build => "build-dependencies",
                };
                Some(&doc["target"][target][kind_str])
            }
            Self::Table { parent, toml_key } => {
                let parent_table = parent.get_item(doc)?;
                Some(&parent_table[toml_key])
            }
        }
    }

    /// Checks whether this section is a table dependency (e.g. `[dependencies.serde]`).
    ///
    /// # Returns
    /// The TOML key name if it is a table dependency section.
    pub fn is_dependency_section(&self) -> Option<&String> {
        match self {
            Self::Table { toml_key, .. } => Some(toml_key),
            _ => None,
        }
    }
}

/// Represents a parsed Cargo project or crate manifest within a workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projects {
    /// Name of the project or crate.
    pub name: String,
    /// Path to the directory containing `Cargo.toml`.
    pub path: PathBuf,
    /// Parsed dependencies grouped by section.
    pub deps: ProjectDependency,
    /// Associated project configuration.
    pub config: TomlWorkspace,
    /// Update engine
    pub updater: Option<UpdateEngine>,
}

impl Display for ProjectDependency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectDependency::ExcludedProject => write!(f, "Excluded project"),
            ProjectDependency::Map(sec) => {
                write!(
                    f,
                    "{:}",
                    sec.iter()
                        .map(|(s, d)| format!("{s}:\n{:}", d))
                        .collect::<Vec<String>>()
                        .join("\n")
                )
            }
        }
    }
}

impl Projects {
    /// Creates a new project instance from configuration.
    ///
    /// # Arguments
    /// * `config` - Project configuration settings.
    /// * `is_excuded` - Boolean indicating whether the project is excluded.
    pub fn new(label: &str, config: TomlWorkspace, is_excuded: Boolean) -> Self {
        Self {
            name: label.to_string(),
            path: PathBuf::from(config.path.clone()),
            deps: Self::define_deps(is_excuded),
            config: config.clone(),
            updater: None,
        }
    }

    fn define_deps(is_excuded: Boolean) -> ProjectDependency {
        match is_excuded {
            Boolean::True => ProjectDependency::ExcludedProject,
            Boolean::False => ProjectDependency::Map(BTreeMap::new()),
        }
    }

    /// Parses the project's `Cargo.toml` manifest and extracts all dependency sections.
    pub fn parse_project(&mut self) {
        match self.deps {
            ProjectDependency::ExcludedProject => {
                simple_status!(
                    log::LevelFilter::Debug,
                    Module::WORKSPACE,
                    100,
                    format!("Skipping excluded project '{}'", self.name)
                );
            }
            ProjectDependency::Map(_) => {
                simple_status!(
                    log::LevelFilter::Debug,
                    Module::WORKSPACE,
                    100,
                    format!(
                        "Parsing Cargo.toml for project '{}' at '{:?}'",
                        self.name, self.path
                    )
                );
                match self.get_toml_content() {
                    Ok(toml) => self.collect_sections(toml),
                    Err(e) => {
                        meta_status!(
                            log::LevelFilter::Error,
                            Module::WORKSPACE,
                            400,
                            format!("Error while reading Cargo.toml for project '{}'", self.name),
                            e
                        );
                    }
                };
            }
        }
    }

    /// Reads and parses a `Cargo.toml` file from the specified path into a mutable document.
    ///
    /// # Arguments
    /// * `toml_path` - Path to the manifest file.
    ///
    /// # Returns
    /// Parsed mutable TOML document.
    ///
    /// # Errors
    /// Returns [`FileError::Io`] or [`FileError::Toml`] if reading or parsing fails.
    pub fn get_toml_content_from_path(toml_path: PathBuf) -> Result<DocumentMut, FileError> {
        let file = std::fs::read_to_string(&toml_path).map_err(|source| FileError::Io {
            path: toml_path.clone(),
            source,
        })?;
        file.parse::<DocumentMut>()
            .map_err(|source| FileError::Toml {
                path: toml_path.clone(),
                source,
            })
    }

    /// This function read and retreive the content of 'Cargo.toml'.
    fn get_toml_content(&self) -> Result<DocumentMut, FileError> {
        let toml_path = create_absolute_path(&self.path, Some(CARGO_TOML_FILE_NAME))?;
        Self::get_toml_content_from_path(toml_path)
    }

    /// Sets the parsed dependencies for this project.
    ///
    /// # Arguments
    /// * `deps` - The project dependencies.
    pub fn set_deps(&mut self, deps: ProjectDependency) {
        self.deps = deps;
    }

    fn map_deps(&self, section: DependencySection, doc: DocumentMut) -> DependencySectionMap {
        let mut map: BTreeMap<String, DependencyEntry> = BTreeMap::new();
        if let Some(t) = section.get_item(&doc) {
            match section.is_dependency_section() {
                Some(key) => {
                    if let Some(mut dep) = DependencyEntry::new(key, t) {
                        self.config.is_dep_excluded(&mut dep, Some(key.to_string()));
                        map.insert(key.to_string(), dep);
                    };
                }
                None => {
                    if let Some(table_items) = t.as_table() {
                        for (key, item) in table_items {
                            if !item.is_table()
                                && let Some(mut dep) = DependencyEntry::new(key, item)
                            {
                                self.config.is_dep_excluded(&mut dep, None);
                                map.insert(key.to_string(), dep);
                            };
                        }
                    };
                }
            };
        };
        if map.is_empty() {
            return DependencySectionMap::Empty;
        }
        DependencySectionMap::Map(map)
    }

    /// Recursively traverses TOML AST tables to locate dependency sections.
    ///
    /// # Arguments
    /// * `section` - Current parent section path if any.
    /// * `key` - Current table key.
    /// * `item` - AST item to inspect.
    /// * `collector` - Map collecting discovered dependency sections.
    pub fn search_sections(
        &self,
        section: Option<String>,
        key: &str,
        item: Item,
        collector: &mut BTreeMap<DependencySection, Option<DependencySectionMap>>,
    ) {
        match &item {
            Item::Table(t) => {
                for (k_def, v_def) in t
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.clone()))
                    .collect::<Vec<(String, Item)>>()
                {
                    let sec = match &section {
                        Some(s) => format!("{:}.{:}", s, key.to_owned()),
                        None => key.to_owned(),
                    };
                    self.search_sections(Some(sec), &k_def.to_string(), v_def.clone(), collector);
                }
            }
            _ => {
                let sec = section.unwrap_or(key.to_owned());
                let dependency_section = DependencySection::new(&sec);
                if let Some(mapable_section) = dependency_section {
                    let is_section_excluded = self
                        .config
                        .exclude
                        .as_ref()
                        .and_then(|e| e.section.as_ref())
                        .and_then(|s| s.get(&sec))
                        .is_some_and(|deps| deps.is_empty());

                    if is_section_excluded {
                        collector
                            .insert(mapable_section, Some(DependencySectionMap::ExcludedSection));
                    } else {
                        collector.insert(mapable_section, None);
                    }
                }
            }
        }
    }

    fn collect_sections(&mut self, toml_doc: DocumentMut) {
        self.updater = Some(UpdateEngine::new(toml_doc.clone(), self.path.clone()));
        let k = &toml_doc
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect::<Vec<(String, Item)>>();
        let mut collector: BTreeMap<DependencySection, Option<DependencySectionMap>> =
            BTreeMap::new();
        for (k_def, v_def) in k {
            self.search_sections(None, &k_def.to_string(), v_def.clone(), &mut collector);
        }
        let mut mapped_deps: BTreeMap<DependencySection, DependencySectionMap> = BTreeMap::new();
        for (sec, deps) in collector {
            if deps.is_none() {
                mapped_deps.insert(sec.clone(), self.map_deps(sec, toml_doc.clone()));
            }
        }
        simple_status!(
            log::LevelFilter::Trace,
            Module::WORKSPACE,
            100,
            format!(
                "Project '{}': mapped {} dependency section(s)",
                self.name,
                mapped_deps.len()
            )
        );
        self.set_deps(ProjectDependency::Map(mapped_deps));
    }

    /// Takes a mutatable hashmap to collect the included and supported dependencies to scan for newer versions.
    ///
    /// # Arguments
    /// * `collected_deps` - Mutable map collecting unique crate names for registry querying.
    pub fn list_all_deps(&self, collected_deps: &mut HashMap<String, DependencyCollectionVersion>) {
        if let ProjectDependency::Map(sec_map) = &self.deps {
            for deps in sec_map.values() {
                if let DependencySectionMap::Map(dep_map) = deps {
                    for dep in dep_map.values() {
                        if let Ok(p) = dep.is_dep_included() {
                            simple_status!(
                                log::LevelFilter::Trace,
                                Module::WORKSPACE,
                                100,
                                format!("Project '{}': registered dependency '{}'", self.name, p)
                            );
                            collected_deps.insert(p.to_string(), DependencyCollectionVersion::None);
                        };
                    }
                }
            }
        };
    }

    /// Returns `true` if this project contains valid, supported dependencies.
    ///
    /// # Returns
    /// `true` if at least one dependency section in the project has supported dependencies.
    pub fn is_valid_project(&self) -> bool {
        self.deps.is_valid_project()
    }
}

/// Manages the collection of projects across the workspace and coordinates dependency version checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    /// All discovered and parsed projects.
    pub projects: Vec<Projects>,
    /// Unique dependencies across all projects to be queried against the registry.
    pub collected_deps: HashMap<String, DependencyCollectionVersion>,
    /// Registry client containing fetched responses after network calls.
    pub client: Option<Client>,
    /// The config store
    pub config: Option<RrduTomlConfig>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

impl Workspace {
    /// Initializes an empty workspace with no projects or collected dependencies.
    pub fn new() -> Self {
        Self {
            projects: Vec::new(),
            collected_deps: HashMap::new(),
            client: None,
            config: None,
        }
    }

    fn parse_sub_config_project_paths(
        &self,
        config: &mut RrduTomlConfig,
        sub_config_path: PathBuf,
    ) {
        // We need to align all paths from the sub_config. Otherwise nested configs are not getting correct used and run into an error.
        // See: [GitHub Issue](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/10)
        let mut clean_sub_config_path = sub_config_path;
        // Remove the file definition from the path if present.
        if clean_sub_config_path.is_file() {
            clean_sub_config_path.pop();
        };
        simple_status!(
            log::LevelFilter::Trace,
            Module::WORKSPACE,
            100,
            format!(
                "Path for sub config projects: '{:?}'",
                clean_sub_config_path
            )
        );
        // Align path to all projects.
        for p in &mut config.workspaces {
            let mut path = clean_sub_config_path.clone();
            path.push(p.1.path.clone());
            let path_string = path.display().to_string();
            p.1.path = path_string;
            simple_status!(
                log::LevelFilter::Trace,
                Module::WORKSPACE,
                200,
                format!(
                    "Path for sub config project {:} aligned to '{:?}'",
                    p.0, p.1.path
                )
            );
        }
        // Align path to all sub configs.
        for (label, sub_path) in &mut config.configs {
            let mut path = clean_sub_config_path.clone();
            path.push(sub_path.clone());
            let path_string = path.display().to_string();
            *sub_path = path_string;
            simple_status!(
                log::LevelFilter::Trace,
                Module::WORKSPACE,
                200,
                format!("Path for sub config {:} aligned to '{:?}'", label, sub_path)
            );
        }
    }

    /// Loads the `rrdu.toml` (or legacy `.rrduconfig`) file to parse workspace projects.
    /// Triggers `Self::collect_projects` when a compatible configuration is loaded, and
    /// recursively loads delegated sub-configurations defined under `[configs]`.
    ///
    /// # Arguments
    /// * `path` - Optional path to a sub-configuration file or directory.
    ///   * `Some(p)` loads a configuration from a specific path via `RrduTomlConfig::load_from_path`.
    ///   * `None` loads the root configuration from the current working directory via `RrduTomlConfig::new`.
    ///
    /// # Errors
    /// Returns [`FileError`] if configuration loading or project parsing fails.
    pub fn read_rrdu_config(&mut self, path: Option<PathBuf>) -> Result<(), FileError> {
        let config = match &path {
            Some(p) => RrduTomlConfig::load_from_path(p),
            None => Ok(RrduTomlConfig::new()),
        };
        match config {
            Ok(mut c) => {
                // If path is defined (not None), the config is not in the same folder like the rrdu execution, so to parse the config
                // and the included projects correct, we have to align the paths of the related projects.
                // Otherwise we will run into an error as rrdu tries to read the Cargo.toml from the execution path + defined project path,
                // istead of execution path + path to config (excl. config file) + path defined in the project.
                // See: [GitHub Issue](https://github.com/AnnoDomine/rust-recursive-deps-updater/issues/10)
                match path {
                    Some(p) => self.parse_sub_config_project_paths(&mut c, p),
                    // Only store the rrdu config if path was not provided (None).
                    None => self.config = Some(c.clone()),
                }

                self.collect_projects(c)?;
            }
            Err(e) => return Err(FileError::ConfigError(e)),
        };
        Ok(())
    }

    /// Collects the projects from a config and applies excluded definition.
    fn collect_projects(&mut self, config: RrduTomlConfig) -> Result<(), FileError> {
        simple_status!(
            log::LevelFilter::Info,
            Module::WORKSPACE,
            100,
            format!(
                "Collecting projects from configuration (total: {})",
                config.workspaces.len()
            )
        );
        for (label, project) in &config.workspaces {
            if config
                .rrdu
                .exclude
                .as_ref()
                .is_some_and(|e| e.contains(label))
            {
                simple_status!(
                    log::LevelFilter::Debug,
                    Module::WORKSPACE,
                    100,
                    format!(
                        "Project '{}' marked as excluded by updater configuration",
                        label
                    )
                );
                self.projects
                    .push(Projects::new(label, project.clone(), Boolean::True));
            } else {
                simple_status!(
                    log::LevelFilter::Debug,
                    Module::WORKSPACE,
                    100,
                    format!("Processing project '{}' at '{}'", label, project.path)
                );
                let mut p = Projects::new(label, project.clone(), Boolean::False);
                p.parse_project();
                p.list_all_deps(&mut self.collected_deps);
                self.projects.push(p);
            }
        }
        for (label, path) in &config.configs {
            simple_status!(
                log::LevelFilter::Debug,
                Module::WORKSPACE,
                100,
                format!(
                    "Delegating project '{}' to sub-config at '{:?}'",
                    label, path
                )
            );
            self.read_rrdu_config(Some(path.into()))?;
        }
        Ok(())
    }

    /// Fetch the dependency versions from 'crates.io'
    pub async fn fetch_latest_versions(&mut self, is_headless: bool) {
        simple_status!(
            log::LevelFilter::Info,
            Module::WORKSPACE,
            100,
            format!(
                "Fetching latest versions for {} unique collected dependencies...",
                self.collected_deps.len()
            )
        );
        let mut client = Client::new();
        client.map_crates(self.collected_deps.clone());
        client.start_calls(is_headless).await;
        simple_status!(
            log::LevelFilter::Info,
            Module::WORKSPACE,
            200,
            "Finished fetching dependency metadata from registry."
        );
        if is_headless {
            client.map_latest_by_index(&mut self.collected_deps);
        } else {
            client.map_latest_by_api(&mut self.collected_deps, is_headless);
        }
        self.client = Some(client.clone());
    }

    /// Synchronizes a modified project into the workspace collection.
    ///
    /// # Arguments
    /// * `project` - The updated project model.
    pub fn update_in_workspace(&mut self, project: &Projects) {
        if let Some(pro) = self
            .projects
            .iter_mut()
            .find(|p| p.name == project.name && p.path == project.path)
        {
            *pro = project.clone();
        };
    }
}

#[cfg(test)]
mod test_dependency_entry {
    use super::*;
    use toml_edit::DocumentMut;

    #[tokio::test]
    async fn test_simple_dependency() {
        let doc: DocumentMut = "colored = \"3.1.1\"".parse().expect("valid toml");
        let item = &doc["colored"];
        let entry = DependencyEntry::new("colored", item).expect("should parse");
        assert_eq!(entry.toml_key(), "colored");
        assert_eq!(entry.package(), "colored");
        assert_eq!(
            entry.version(),
            &DependencyVersion::Supported("3.1.1".to_string())
        );
    }

    #[tokio::test]
    async fn test_inline_dependencies() {
        let toml = r#"
    web-sys = { version = "0.3", features = ["Window"] }
    my_serde = { package = "serde", version = "1.0.190" }
    "#;
        let doc: DocumentMut = toml.parse().expect("valid toml");
        let entry1 = DependencyEntry::new("web-sys", &doc["web-sys"]).expect("should parse");
        assert_eq!(entry1.toml_key(), "web-sys");
        assert_eq!(entry1.package(), "web-sys");
        assert_eq!(
            entry1.version(),
            &DependencyVersion::Supported("0.3".to_string())
        );

        let entry2 = DependencyEntry::new("my_serde", &doc["my_serde"]).expect("should parse");
        assert_eq!(entry2.toml_key(), "my_serde");
        assert_eq!(entry2.package(), "serde");
        assert_eq!(
            entry2.version(),
            &DependencyVersion::Supported("1.0.190".to_string())
        );
    }

    #[tokio::test]
    async fn test_table_dependencies() {
        let toml = r#"
    [dependencies.serde]
    version = "1.0.0"
    [dependencies.my_tokio]
    package = "tokio"
    version = "1.30.0"
    "#;
        let doc: DocumentMut = toml.parse().expect("valid toml");
        let deps = &doc["dependencies"];
        let entry1 = DependencyEntry::new("serde", &deps["serde"]).expect("should parse");
        assert_eq!(entry1.toml_key(), "serde");
        assert_eq!(entry1.package(), "serde");
        assert_eq!(
            entry1.version(),
            &DependencyVersion::Supported("1.0.0".to_string())
        );

        let entry2 = DependencyEntry::new("my_tokio", &deps["my_tokio"]).expect("should parse");
        assert_eq!(entry2.toml_key(), "my_tokio");
        assert_eq!(entry2.package(), "tokio");
        assert_eq!(
            entry2.version(),
            &DependencyVersion::Supported("1.30.0".to_string())
        );
    }

    #[tokio::test]
    async fn test_unsupported_keys() {
        let toml = r#"
    git_dep = { git = "https://github.com/foo/bar" }
    path_dep = { path = "../local_lib" }
    registry_dep = { registry = "custom", version = "1.0" }
    workspace_dep = { workspace = true }
    multi_dep = { git = "https://example.com", path = "../foo" }
    "#;
        let doc: DocumentMut = toml.parse().expect("valid toml");
        let g = DependencyEntry::new("git_dep", &doc["git_dep"]).expect("should parse");
        assert_eq!(
            g.version(),
            &DependencyVersion::UnsupportedKeys {
                keys: vec!["git".to_string()]
            }
        );
        let p = DependencyEntry::new("path_dep", &doc["path_dep"]).expect("should parse");
        assert_eq!(
            p.version(),
            &DependencyVersion::UnsupportedKeys {
                keys: vec!["path".to_string()]
            }
        );
        let r = DependencyEntry::new("registry_dep", &doc["registry_dep"]).expect("should parse");
        assert_eq!(
            r.version(),
            &DependencyVersion::UnsupportedKeys {
                keys: vec!["registry".to_string()]
            }
        );
        let w = DependencyEntry::new("workspace_dep", &doc["workspace_dep"]).expect("should parse");
        assert_eq!(
            w.version(),
            &DependencyVersion::UnsupportedKeys {
                keys: vec!["workspace".to_string()]
            }
        );
        let m = DependencyEntry::new("multi_dep", &doc["multi_dep"]).expect("should parse");
        assert_eq!(
            m.version(),
            &DependencyVersion::UnsupportedKeys {
                keys: vec!["git".to_string(), "path".to_string()]
            }
        );
    }

    #[tokio::test]
    async fn test_missing_required_and_unsupported_value() {
        let toml = r#"
    missing_ver = { features = ["Window"] }
    invalid_val = { version = 123 }
    "#;
        let doc: DocumentMut = toml.parse().expect("valid toml");
        let m = DependencyEntry::new("missing_ver", &doc["missing_ver"]).expect("should parse");
        assert_eq!(
            m.version(),
            &DependencyVersion::MissingRequired {
                fields: vec!["version".to_string()]
            }
        );
        let inv = DependencyEntry::new("invalid_val", &doc["invalid_val"]).expect("should parse");
        assert_eq!(
            inv.version(),
            &DependencyVersion::UnsupportedValue("123".to_string())
        );
    }

    #[tokio::test]
    async fn test_check_if_latest_semver_rules() {
        let make_dep = |ver: &str| -> DependencyEntry {
            DependencyEntry::Simple(SimpleDependency {
                toml_key: "test".to_string(),
                version: DependencyVersion::Supported(ver.to_string()),
            })
        };

        assert_eq!(
            make_dep("1.2.0").check_if_latest("1.2.0"),
            (Boolean::True, Boolean::False)
        );

        assert_eq!(
            make_dep("^1.2.0").check_if_latest("1.2.5"),
            (Boolean::False, Boolean::False)
        );
        assert_eq!(
            make_dep("^1.2.0").check_if_latest("1.3.0"),
            (Boolean::False, Boolean::False)
        );

        assert_eq!(
            make_dep("^1.2.0").check_if_latest("2.0.0"),
            (Boolean::False, Boolean::True)
        );

        assert_eq!(
            make_dep("^0.1.2").check_if_latest("0.1.5"),
            (Boolean::False, Boolean::False)
        );
        assert_eq!(
            make_dep("^0.1.2").check_if_latest("0.2.0"),
            (Boolean::False, Boolean::True)
        );

        assert_eq!(
            make_dep("0.0.2").check_if_latest("0.0.3"),
            (Boolean::False, Boolean::True)
        );

        assert_eq!(
            make_dep("~1.2.0").check_if_latest("1.2.4"),
            (Boolean::False, Boolean::False)
        );
        assert_eq!(
            make_dep("~1.2.0").check_if_latest("1.3.0"),
            (Boolean::False, Boolean::False)
        );
        assert_eq!(
            make_dep("~1.2.0").check_if_latest("2.0.0"),
            (Boolean::False, Boolean::True)
        );

        // Build metadata edge cases (SemVer 2.0 Section 10: build metadata ignored for precedence)
        assert_eq!(
            make_dep("0.25.16").check_if_latest("0.25.16+spec-1.1.0"),
            (Boolean::True, Boolean::False)
        );
        assert_eq!(
            make_dep("1.0.0").check_if_latest("1.0.0+build.123"),
            (Boolean::True, Boolean::False)
        );
        assert_eq!(
            make_dep("1.0.0+build.1").check_if_latest("1.0.0+build.2"),
            (Boolean::True, Boolean::False)
        );
        assert_eq!(
            make_dep("1.0.0+build.1").check_if_latest("1.0.1+build.2"),
            (Boolean::False, Boolean::False)
        );
    }

    #[tokio::test]
    async fn test_get_dependency_row_valus() {
        let make_dep = |ver: DependencyVersion| -> DependencyEntry {
            DependencyEntry::Simple(SimpleDependency {
                toml_key: "test".to_string(),
                version: ver,
            })
        };

        let up_to_date = make_dep(DependencyVersion::Supported("1.0.0".to_string()));
        assert_eq!(
            up_to_date.get_dependency_row_valus(Some("1.0.0".to_string())),
            (Boolean::True, Boolean::False, "1.0.0".to_string())
        );

        let outdated = make_dep(DependencyVersion::Supported("1.0.0".to_string()));
        assert_eq!(
            outdated.get_dependency_row_valus(Some("2.0.0".to_string())),
            (Boolean::False, Boolean::True, "1.0.0 -> 2.0.0".to_string())
        );

        let unsupported = make_dep(DependencyVersion::UnsupportedKeys {
            keys: vec!["git".to_string()],
        });
        assert_eq!(
            unsupported.get_dependency_row_valus(Some("any".to_string())),
            (
                Boolean::True,
                Boolean::False,
                "Unsupported key: git".to_string()
            )
        );

        let missing = make_dep(DependencyVersion::MissingRequired {
            fields: vec!["version".to_string()],
        });
        assert_eq!(
            missing.get_dependency_row_valus(Some("any".to_string())),
            (
                Boolean::True,
                Boolean::False,
                "Missing: version".to_string()
            )
        );

        // Unscanned dependency
        let unscanned = make_dep(DependencyVersion::Supported("1.0.0".to_string()));
        assert_eq!(
            unscanned.get_dependency_row_valus(None),
            (
                Boolean::True,
                Boolean::False,
                "Scan not fullfilled for dependency: 'test'".to_string()
            )
        );

        // Excluded dependencies
        let excluded_by_project = make_dep(DependencyVersion::Excluded(
            ExcludeReason::ExcludedInProject,
        ));
        assert_eq!(
            excluded_by_project.get_dependency_row_valus(Some("2.0.0".to_string())),
            (
                Boolean::True,
                Boolean::False,
                "Excluded project wide!".to_string()
            )
        );

        let excluded_by_section = make_dep(DependencyVersion::Excluded(
            ExcludeReason::ExcludedInSection,
        ));
        assert_eq!(
            excluded_by_section.get_dependency_row_valus(Some("2.0.0".to_string())),
            (
                Boolean::True,
                Boolean::False,
                "Excluded in section!".to_string()
            )
        );

        let excluded_section =
            make_dep(DependencyVersion::Excluded(ExcludeReason::ExcludedSection));
        assert_eq!(
            excluded_section.get_dependency_row_valus(Some("2.0.0".to_string())),
            (
                Boolean::True,
                Boolean::False,
                "Section excluded!".to_string()
            )
        );
    }
}

#[cfg(test)]
mod test_sub_config {
    use super::*;
    use tempfile::Builder;

    #[tokio::test]
    async fn test_parse_sub_config_project_paths_alignment_with_file() {
        let temp = Builder::new()
            .prefix("test_align_file_")
            .tempdir_in(".")
            .expect("create tempdir");
        let rel_dir = temp.path().file_name().unwrap().to_str().unwrap();

        let sub_config_file = temp.path().join("rrdu.toml");
        std::fs::write(&sub_config_file, "").expect("write empty config");

        let rel_sub_config_path = PathBuf::from(rel_dir).join("rrdu.toml");

        let mut config = RrduTomlConfig::default();
        config
            .workspaces
            .insert("root_crate".to_string(), TomlWorkspace::new("./"));
        config.workspaces.insert(
            "inner_crate".to_string(),
            TomlWorkspace::new("crates/inner"),
        );

        let workspace = Workspace::new();
        workspace.parse_sub_config_project_paths(&mut config, rel_sub_config_path);

        let expected_root = PathBuf::from(format!("{}/./", rel_dir));
        let expected_inner = PathBuf::from(format!("{}/crates/inner", rel_dir));

        assert_eq!(
            PathBuf::from(config.workspaces.get("root_crate").unwrap().path.clone()),
            expected_root
        );
        assert_eq!(
            PathBuf::from(config.workspaces.get("inner_crate").unwrap().path.clone()),
            expected_inner
        );
    }

    #[tokio::test]
    async fn test_parse_sub_config_project_paths_alignment_with_dir() {
        let temp = Builder::new()
            .prefix("test_align_dir_")
            .tempdir_in(".")
            .expect("create tempdir");
        let rel_dir = temp.path().file_name().unwrap().to_str().unwrap();

        let mut config = RrduTomlConfig::default();
        config
            .workspaces
            .insert("root_crate".to_string(), TomlWorkspace::new("./"));
        config.workspaces.insert(
            "inner_crate".to_string(),
            TomlWorkspace::new("crates/inner"),
        );

        let workspace = Workspace::new();
        workspace.parse_sub_config_project_paths(&mut config, PathBuf::from(rel_dir));

        let expected_root = PathBuf::from(format!("{}/./", rel_dir));
        let expected_inner = PathBuf::from(format!("{}/crates/inner", rel_dir));

        assert_eq!(
            PathBuf::from(config.workspaces.get("root_crate").unwrap().path.clone()),
            expected_root
        );
        assert_eq!(
            PathBuf::from(config.workspaces.get("inner_crate").unwrap().path.clone()),
            expected_inner
        );
    }

    #[tokio::test]
    async fn test_workspace_single_level_sub_config_loading() {
        let temp = Builder::new()
            .prefix("test_sub_single_")
            .tempdir_in(".")
            .expect("create tempdir");
        let rel_dir = temp.path().file_name().unwrap().to_str().unwrap();

        let child_crate_dir = temp.path().join("child_crate");
        std::fs::create_dir_all(&child_crate_dir).expect("create child crate dir");

        let cargo_toml_content = r#"[package]
name = "child-crate"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = "1.0.0"
"#;
        std::fs::write(child_crate_dir.join("Cargo.toml"), cargo_toml_content)
            .expect("write Cargo.toml");

        let sub_config_content = r#"workspace:
  - project: child-crate
    path: ./
"#;
        std::fs::write(child_crate_dir.join(".rrduconfig"), sub_config_content)
            .expect("write .rrduconfig");

        let mut workspace = Workspace::new();
        let mut root_config = RrduTomlConfig::default();
        root_config
            .configs
            .insert("child-sub".to_string(), format!("{}/child_crate", rel_dir));

        workspace
            .collect_projects(root_config)
            .expect("delegation to sub-config should succeed");

        assert_eq!(workspace.projects.len(), 1);
        assert_eq!(workspace.projects[0].name, "child-crate");
        assert_eq!(
            workspace.projects[0].path,
            PathBuf::from(format!("{}/child_crate/./", rel_dir))
        );
        assert!(
            workspace.collected_deps.contains_key("serde"),
            "Dependencies from child crate should be collected"
        );
    }

    #[tokio::test]
    async fn test_workspace_multi_level_nested_sub_configs() {
        let temp = Builder::new()
            .prefix("test_sub_multi_")
            .tempdir_in(".")
            .expect("create tempdir");
        let rel_dir = temp.path().file_name().unwrap().to_str().unwrap();

        // Structure:
        // <temp>/level1/
        //   .rrduconfig (defines direct-crate at "direct" and level2-sub at "level2" with sub-config: true)
        //   direct/Cargo.toml (dep: anyhow)
        //   level2/
        //     .rrduconfig (defines level2-crate at "./")
        //     Cargo.toml (dep: tokio)

        let level1_dir = temp.path().join("level1");
        let direct_dir = level1_dir.join("direct");
        let level2_dir = level1_dir.join("level2");

        std::fs::create_dir_all(&direct_dir).expect("create direct dir");
        std::fs::create_dir_all(&level2_dir).expect("create level2 dir");

        let direct_cargo = r#"[package]
name = "direct-crate"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1.0.0"
"#;
        std::fs::write(direct_dir.join("Cargo.toml"), direct_cargo)
            .expect("write direct Cargo.toml");

        let level2_cargo = r#"[package]
name = "level2-crate"
version = "0.1.0"
edition = "2024"

[dependencies]
tokio = "1.0.0"
"#;
        std::fs::write(level2_dir.join("Cargo.toml"), level2_cargo)
            .expect("write level2 Cargo.toml");

        let level2_config = r#"workspace:
  - project: level2-crate
    path: ./
"#;
        std::fs::write(level2_dir.join(".rrduconfig"), level2_config)
            .expect("write level2 .rrduconfig");

        let level1_config = r#"workspace:
  - project: direct-crate
    path: direct
  - project: level2-sub
    path: level2
    sub-config: true
"#;
        std::fs::write(level1_dir.join(".rrduconfig"), level1_config)
            .expect("write level1 .rrduconfig");

        let mut workspace = Workspace::new();
        let mut root_config = RrduTomlConfig::default();
        root_config
            .configs
            .insert("level1-sub".to_string(), format!("{}/level1", rel_dir));

        workspace
            .collect_projects(root_config)
            .expect("multi-level nested config delegation should succeed");

        assert_eq!(
            workspace.projects.len(),
            2,
            "Should have collected both direct-crate and level2-crate"
        );
        let names: Vec<String> = workspace.projects.iter().map(|p| p.name.clone()).collect();
        assert!(names.contains(&"direct-crate".to_string()));
        assert!(names.contains(&"level2-crate".to_string()));

        assert!(
            workspace.collected_deps.contains_key("anyhow"),
            "direct-crate dependency 'anyhow' should be registered"
        );
        assert!(
            workspace.collected_deps.contains_key("tokio"),
            "level2-crate dependency 'tokio' should be registered"
        );
    }

    #[tokio::test]
    async fn test_workspace_nested_sub_config_with_updater_exclusion() {
        let temp = Builder::new()
            .prefix("test_sub_exclude_")
            .tempdir_in(".")
            .expect("create tempdir");
        let rel_dir = temp.path().file_name().unwrap().to_str().unwrap();

        let child_crate_dir = temp.path().join("child_crate");
        std::fs::create_dir_all(&child_crate_dir).expect("create child crate dir");

        let cargo_toml_content = r#"[package]
name = "excluded-crate"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = "1.0.0"
"#;
        std::fs::write(child_crate_dir.join("Cargo.toml"), cargo_toml_content)
            .expect("write Cargo.toml");

        let sub_config_content = r#"workspace:
  - project: excluded-crate
    path: ./
updater:
  exclude:
    - excluded-crate
  version: 0.0.5
"#;
        std::fs::write(child_crate_dir.join(".rrduconfig"), sub_config_content)
            .expect("write .rrduconfig");

        let mut workspace = Workspace::new();
        let mut root_config = RrduTomlConfig::default();
        root_config.configs.insert(
            "sub-excluded".to_string(),
            format!("{}/child_crate", rel_dir),
        );

        workspace
            .collect_projects(root_config)
            .expect("nested config should load successfully");

        assert_eq!(workspace.projects.len(), 1);
        assert_eq!(workspace.projects[0].name, "excluded-crate");
        assert_eq!(
            workspace.projects[0].deps,
            ProjectDependency::ExcludedProject,
            "Excluded project in sub-config should be marked as ExcludedProject"
        );
        assert!(
            !workspace.collected_deps.contains_key("serde"),
            "Dependencies of excluded project should not be collected"
        );
    }

    #[tokio::test]
    async fn test_workspace_nested_sub_config_with_project_dep_exclusion() {
        let temp = Builder::new()
            .prefix("test_sub_dep_excl_")
            .tempdir_in(".")
            .expect("create tempdir");
        let rel_dir = temp.path().file_name().unwrap().to_str().unwrap();

        let child_crate_dir = temp.path().join("child_crate");
        std::fs::create_dir_all(&child_crate_dir).expect("create child crate dir");

        let cargo_toml_content = r#"[package]
name = "dep-excl-crate"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = "1.0.0"
"#;
        std::fs::write(child_crate_dir.join("Cargo.toml"), cargo_toml_content)
            .expect("write Cargo.toml");

        let sub_config_content = r#"workspace:
  - project: dep-excl-crate
    path: ./
    exclude:
      project:
        - serde
"#;
        std::fs::write(child_crate_dir.join(".rrduconfig"), sub_config_content)
            .expect("write .rrduconfig");

        let mut workspace = Workspace::new();
        let mut root_config = RrduTomlConfig::default();
        root_config.configs.insert(
            "sub-dep-excl".to_string(),
            format!("{}/child_crate", rel_dir),
        );

        workspace
            .collect_projects(root_config)
            .expect("nested config should load successfully");

        assert_eq!(workspace.projects.len(), 1);
        assert_eq!(workspace.projects[0].name, "dep-excl-crate");

        // Verify that serde dependency is marked as ExcludedInProject
        if let ProjectDependency::Map(sections) = &workspace.projects[0].deps {
            let section_map = sections
                .get(&DependencySection::Normal)
                .expect("dependencies section");
            if let DependencySectionMap::Map(deps) = section_map {
                let serde_entry = deps.get("serde").expect("serde entry");
                assert_eq!(
                    serde_entry.version(),
                    &DependencyVersion::Excluded(ExcludeReason::ExcludedInProject),
                    "serde should be excluded at project level"
                );
            } else {
                panic!("Expected DependencySectionMap::Map");
            }
        } else {
            panic!("Expected ProjectDependency::Map");
        }
    }

    #[tokio::test]
    async fn test_workspace_sub_config_not_found_error() {
        let temp = Builder::new()
            .prefix("test_sub_err_")
            .tempdir_in(".")
            .expect("create tempdir");
        let rel_dir = temp.path().file_name().unwrap().to_str().unwrap();

        let mut workspace = Workspace::new();
        let mut root_config = RrduTomlConfig::default();
        root_config.configs.insert(
            "non-existent".to_string(),
            format!("{}/missing_dir", rel_dir),
        );

        let result = workspace.collect_projects(root_config);
        assert!(
            result.is_err(),
            "Delegating to a non-existent sub-config path should return an error"
        );
    }
}
