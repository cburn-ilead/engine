//! Module manifests: machine-readable module identity + contracts.
//!
//! JSON is the manifest format (serde-native, no new dependencies). A
//! manifest describes identity, versioning, provided APIs, dependencies,
//! capabilities, config schema and integration points. Manifests are
//! validated structurally before a module may register.

use crate::error::{Error, ErrorCode};
use crate::version::{ApiVersion, PUBLIC_API_VERSION};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Stable module identifier (reverse-domain style: `everywhen.geometry`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ModuleId(pub String);

impl ModuleId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ModuleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// API a module declares it will publish.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiDecl {
    /// Stable API id (must match the API trait's `ApiClass::ID`).
    pub id: String,
    /// Semantic version (must match the API trait's `ApiClass::VERSION`).
    pub version: ApiVersion,
    #[serde(default)]
    pub summary: String,
    /// Capability tag used for discovery.
    #[serde(default)]
    pub capability: Option<String>,
}

/// Dependency on another module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub module: ModuleId,
    /// Minimum provider module version (major must match).
    version: ApiVersion_placeholder,
    /// `false` = optional dependency.
    #[serde(default = "default_true")]
    pub required: bool,
}

fn default_true() -> bool {
    true
}

/// Module manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleManifest {
    pub id: ModuleId,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub version: ApiVersion,
    /// Public engine API version this module was built against.
    #[serde(default = "default_engine_api")]
    pub engine_api: ApiVersion,
    /// APIs the module publishes.
    #[serde(default)]
    pub provides: Vec<ApiDecl>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    /// Capability tags (discovery, e.g. `terrain-generation`).
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Engine features the module requires (`gpu`, `dynamic-plugins`...).
    #[serde(default)]
    pub features: Vec<String>,
    /// JSON-schema-lite description of the module's configuration.
    #[serde(default)]
    pub config_schema: Option<serde_json::Value>,
    /// Config schema revision (migrations run when stored configs are older).
    #[serde(default)]
    pub config_version: u32,
    /// Lower initializes earlier (default 0; range -1000..1000).
    #[serde(default)]
    pub init_priority: i32,
    /// Empty = all platforms.
    #[serde(default)]
    pub platforms: Vec<String>,
    /// Integration points the module uses (`render-graph`, `events`, `world`).
    #[serde(default)]
    pub integration_points: Vec<String>,
}

fn default_engine_api() -> ApiVersion {
    PUBLIC_API_VERSION
}

impl ModuleManifest {
    /// Build a minimal valid manifest.
    pub fn new(id: impl Into<String>, name: impl Into<String>, version: ApiVersion) -> Self {
        Self {
            id: ModuleId::new(id),
            name: name.into(),
            description: String::new(),
            version,
            engine_api: PUBLIC_API_VERSION,
            provides: Vec::new(),
            dependencies: Vec::new(),
            capabilities: Vec::new(),
            features: Vec::new(),
            config_schema: None,
            config_version: 1,
            init_priority: 0,
            platforms: Vec::new(),
            integration_points: Vec::new(),
        }
    }

    /// Structural validation (identity, versions, self-dependency, dupes).
    pub fn validate(&self) -> crate::Result<()> {
        let id = self.id.as_str();
        if id.is_empty()
            || !id.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-' || c == '_'
            })
        {
            return Err(Error::with_detail(
                ErrorCode::InvalidDescriptor,
                format!("invalid module id '{id}' (expected reverse-domain style)"),
                serde_json::json!({"module": id}),
            ));
        }
        if self.name.is_empty() {
            return Err(Error::with_detail(
                ErrorCode::InvalidDescriptor,
                format!("module '{id}' manifest has empty name"),
                serde_json::json!({"module": id}),
            ));
        }
        if self.id == ModuleId::new(id) && self.dependencies.iter().any(|d| d.module == self.id) {
            return Err(Error::with_detail(
                ErrorCode::InvalidDescriptor,
                format!("module '{id}' depends on itself"),
                serde_json::json!({"module": id}),
            ));
        }
        if !(Self::PRIORITY_MIN..=Self::PRIORITY_MAX).contains(&self.init_priority) {
            return Err(Error::with_detail(
                ErrorCode::InvalidDescriptor,
                format!(
                    "module '{id}' init_priority {} outside {}..{}",
                    self.init_priority,
                    Self::PRIORITY_MIN,
                    Self::PRIORITY_MAX
                ),
                serde_json::json!({"module": id}),
            ));
        }
        // Engine compatibility: same major, module minor <= engine minor.
        let api = PUBLIC_API_VERSION;
        if self.engine_api.major != api.major || self.engine_api.minor > api.minor {
            return Err(Error::with_detail(
                ErrorCode::UnsupportedCapability,
                format!(
                    "module '{id}' requires engine API {} (engine provides {})",
                    self.engine_api.as_string(),
                    api.as_string()
                ),
                serde_json::json!({
                    "module": id,
                    "required": [self.engine_api.major, self.engine_api.minor, self.engine_api.patch],
                    "engine": [api.major, api.minor, api.patch]
                }),
            ));
        }
        let mut seen = HashSet::new();
        for p in &self.provides {
            if p.id.is_empty() || !seen.insert(p.id.clone()) {
                return Err(Error::with_detail(
                    ErrorCode::InvalidDescriptor,
                    format!("module '{id}' has duplicate/empty provides entry"),
                    serde_json::json!({"module": id}),
                ));
            }
        }
        let mut deps = HashSet::new();
        for d in &self.dependencies {
            if !deps.insert(d.module.clone()) {
                return Err(Error::with_detail(
                    ErrorCode::InvalidDescriptor,
                    format!("module '{id}' declares dependency '{}' twice", d.module),
                    serde_json::json!({"module": id, "dependency": d.module.as_str()}),
                ));
            }
        }
        Ok(())
    }

    pub const PRIORITY_MIN: i32 = -1000;
    pub const PRIORITY_MAX: i32 = 1000;

    /// Required dependencies.
    pub fn required_dependencies(&self) -> Vec<&Dependency> {
        self.dependencies.iter().filter(|d| d.required).collect()
    }
}

/// Parse a JSON module manifest (the on-disk format).
pub fn parse_manifest(json: &str) -> crate::Result<ModuleManifest> {
    let m: ModuleManifest = serde_json::from_str(json).map_err(|e| {
        Error::with_detail(
            ErrorCode::InvalidDescriptor,
            format!("invalid module manifest: {e}"),
            serde_json::json!({"parse_error": e.to_string()}),
        )
    })?;
    m.validate()?;
    Ok(m)
}

/// Serialize a manifest to JSON.
pub fn manifest_to_json(m: &ModuleManifest) -> crate::Result<String> {
    serde_json::to_string_pretty(m)
        .map_err(|e| Error::new(ErrorCode::Internal, format!("manifest serialization: {e}")))
}
