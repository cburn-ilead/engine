//! Module lifecycle: the `Module` trait, lifecycle states and the context
//! handed to module callbacks.
//!
//! Lifecycle (enforced by the registry, in order):
//! 1. Discovery (`ModuleManifest` validated)
//! 2. Dependency resolution (topological, cycle-checked)
//! 3. Registration (module stored, state `Registered`)
//! 4. Initialization (`on_init` — publish APIs here)
//! 5. Activation (`on_activate`)
//! 6. Runtime updates (`on_update` per engine `update(dt)`)
//! 7. Deactivation (`on_deactivate`)
//! 8. Resource cleanup + unregistration (`on_shutdown`, APIs revoked)

use crate::diagnostics::Diagnostics;
use crate::events::EventBus;
use crate::modules::api::{ApiHub, ThreadSafety};
use crate::modules::config::ModuleConfigStore;
use crate::modules::manifest::{ApiDecl, ModuleId, ModuleManifest};
use std::sync::Arc;

/// Lifecycle state of a registered module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleState {
    /// Manifest registered, not yet resolved.
    Registered,
    /// Dependencies resolved, awaiting initialization.
    Resolved,
    /// `on_init` succeeded.
    Initialized,
    /// `on_activate` succeeded — module is live.
    Active,
    /// Temporarily disabled (Demo F path); re-enable possible.
    Suspended,
    /// Initialization failed (structural error recorded).
    Failed,
    /// Shut down and removed from the active set.
    Removed,
}

impl ModuleState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ModuleState::Registered => "registered",
            ModuleState::Resolved => "resolved",
            ModuleState::Initialized => "initialized",
            ModuleState::Active => "active",
            ModuleState::Suspended => "suspended",
            ModuleState::Failed => "failed",
            ModuleState::Removed => "removed",
        }
    }
    pub fn is_live(&self) -> bool {
        matches!(self, ModuleState::Active)
    }
}

/// The module trait. A minimal module implements `manifest` + `on_init`.
///
/// All other callbacks are optional. Configuration arrives through
/// `ctx.config()` (merged defaults/user/project) and `on_config_update`
/// when it changes at runtime.
pub trait Module: Send {
    fn manifest(&self) -> &ModuleManifest;

    /// Called once after dependency resolution. Publish APIs here via
    /// `ctx.publish(...)`. Failing init marks the module `Failed` —
    /// other modules continue (failure isolation).
    fn on_init(&mut self, ctx: &mut ModuleContext) -> crate::Result<()>;

    /// Called after all dependencies are initialized+active.
    fn on_activate(&mut self, _ctx: &mut ModuleContext) -> crate::Result<()> {
        Ok(())
    }

    /// Per-update tick (engine `update(dt)`).
    fn on_update(&mut self, _ctx: &UpdateContext, _dt: f32) {}

    /// Runtime configuration change (validated + migrated before delivery).
    fn on_config_update(&mut self, _ctx: &mut ModuleContext, _cfg: &serde_json::Value) {}

    /// Deactivation (module disabled or engine shutting down).
    fn on_deactivate(&mut self, _ctx: &mut ModuleContext) {}

    /// Final cleanup. APIs are revoked after this returns (lease-guarded).
    fn on_shutdown(&mut self, _ctx: &mut ModuleContext) {}
}

/// Registrar for render-graph passes (Level 2 module rendering integration).
pub trait PassRegistrar {
    fn register_pass(
        &mut self,
        desc: crate::hooks::PassDescriptor,
        f: crate::hooks::HookFn,
    ) -> crate::Result<()>;
}

impl PassRegistrar for crate::hooks::RenderHookList {
    fn register_pass(
        &mut self,
        desc: crate::hooks::PassDescriptor,
        f: crate::hooks::HookFn,
    ) -> crate::Result<()> {
        self.register(desc, f)
    }
}

/// Context for lifecycle callbacks (init/activate/config update). Provides
/// typed access to the hub, config, events and diagnostics. Render pass
/// registration requires an explicit registrar (kept out of update ticks).
pub struct ModuleContext<'a> {
    pub(crate) hub: ApiHub,
    pub(crate) config: serde_json::Value,
    pub(crate) events: &'a EventBus,
    pub(crate) diagnostics: &'a Diagnostics,
    pub(crate) registrar: Option<&'a mut dyn PassRegistrar>,
    pub(crate) module: ModuleId,
}

impl<'a> ModuleContext<'a> {
    /// The Module API Hub (cloneable handle).
    pub fn hub(&self) -> &ApiHub {
        &self.hub
    }

    /// This module's resolved configuration snapshot.
    pub fn config(&self) -> &serde_json::Value {
        &self.config
    }

    /// Engine event bus (subscribe/emit).
    pub fn events(&self) -> &EventBus {
        self.events
    }

    /// Engine diagnostics (deduplicated warnings).
    pub fn diagnostics(&self) -> &Diagnostics {
        self.diagnostics
    }

    /// This module's id.
    pub fn module_id(&self) -> &ModuleId {
        &self.module
    }

    /// Publish a typed API under its `ApiClass` identity.
    pub fn publish<A>(&mut self, api: Arc<A>, summary: &str) -> crate::Result<()>
    where
        A: ?Sized + crate::modules::api::ApiClass + Send + Sync + 'static,
    {
        self.hub.publish(self.module.as_str(), api, summary)
    }

    /// Publish with descriptor metadata (capability tag, thread-safety).
    pub fn publish_with<A>(
        &mut self,
        api: Arc<A>,
        summary: &str,
        capability: Option<&str>,
        thread_safety: ThreadSafety,
        async_ops: bool,
    ) -> crate::Result<()>
    where
        A: ?Sized + crate::modules::api::ApiClass + Send + Sync + 'static,
    {
        self.hub.publish_with(
            self.module.as_str(),
            api,
            summary,
            capability,
            thread_safety,
            async_ops,
        )
    }

    /// Register a render-graph pass (Level 2). Available in `on_init` /
    /// `on_activate` when the engine hands a registrar in.
    pub fn register_pass(
        &mut self,
        desc: crate::hooks::PassDescriptor,
        f: crate::hooks::HookFn,
    ) -> crate::Result<()> {
        match self.registrar.as_deref_mut() {
            Some(r) => r.register_pass(desc, f),
            None => Err(crate::Error::new(
                crate::error::ErrorCode::BackendUnsupported,
                "render-graph registration is not available in this lifecycle phase",
            )),
        }
    }

    pub(crate) fn new(
        module: &ModuleId,
        hub: &ApiHub,
        config: &ModuleConfigStore,
        events: &'a EventBus,
        diagnostics: &'a Diagnostics,
        registrar: Option<&'a mut dyn PassRegistrar>,
    ) -> Self {
        Self {
            hub: hub.clone(),
            config: config.resolved(module),
            events,
            diagnostics,
            registrar,
            module: module.clone(),
        }
    }
}

/// Lightweight context for per-update ticks.
pub struct UpdateContext<'a> {
    pub dt: f32,
    pub events: &'a EventBus,
    pub diagnostics: &'a Diagnostics,
}

/// Convenience: build an `ApiDecl` matching a published API.
pub fn api_decl(
    id: &str,
    version: crate::version::ApiVersion,
    summary: &str,
    capability: Option<&str>,
) -> ApiDecl {
    ApiDecl {
        id: id.to_string(),
        version,
        summary: summary.to_string(),
        capability: capability.map(|s| s.to_string()),
    }
}
