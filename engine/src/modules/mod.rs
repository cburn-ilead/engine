//! The EVERYWHEN unified module architecture (Phase 4E).
//!
//! The [`ApiHub`] is the single integration surface between modules:
//! modules publish typed public APIs and consume other modules' APIs
//! exclusively through validated hub handles.
//!
//! - [`api`] — the Module API Hub (typed publication + retrieval).
//! - [`manifest`] — module manifests (JSON), validation.
//! - [`lifecycle`] — the `Module` trait + states + contexts.
//! - [`registry`] — dependency resolution, ordering, unload safety.
//! - [`config`] — layered, validated, migratable module configuration.
//! - [`host`] — the engine-side coordinator.
//! - [`world`] — the core world/environment APIs modules write through.
//! - [`examples`] — reference modules (noise + consumers, templates).

pub mod api;
pub mod config;
pub mod examples;
pub mod host;
pub mod lifecycle;
pub mod manifest;
pub mod registry;
pub mod world;

pub use api::{
    ApiChange, ApiChangeKind, ApiClass, ApiDescriptor, ApiHandle, ApiHub, ApiId, ApiWatcher,
    ThreadSafety,
};
pub use host::{ModuleFilter, ModuleHost};
pub use lifecycle::{Module, ModuleContext, ModuleState, PassRegistrar, UpdateContext};
pub use manifest::{parse_manifest, ApiDecl, Dependency, ModuleId, ModuleManifest};
pub use registry::{ModuleInfo, ModuleRegistry, ResolutionReport};
pub use world::{EnvironmentApi, EnvironmentModule, WorldApi, WorldModule};

/// Quick guide to declaring an API + module (see `examples.rs` for real code):
///
/// ```ignore
/// // 1. Declare the API trait + identity.
/// pub trait NoiseApi: ModuleApi { fn fbm(&self, x: f32, y: f32) -> f32; }
/// everywhen_api!(NoiseApi, "everywhen.api.noise", 1, 0, 0);
///
/// // 2. Implement a module exposing it.
/// pub struct NoiseModule { manifest: ModuleManifest, ... }
/// impl Module for NoiseModule {
///     fn manifest(&self) -> &ModuleManifest { &self.manifest }
///     fn on_init(&mut self, ctx: &mut ModuleContext) -> Result<()> {
///         ctx.publish(Arc::new(NoiseImpl) as Arc<dyn NoiseApi>, "deterministic fbm noise")
///     }
/// }
///
/// // 3. Consumers retrieve it through the hub.
/// let noise = engine.modules().api::<dyn NoiseApi>()?;
/// let v = noise.fbm(0.3, 0.7);
/// ```
pub mod guide {}
