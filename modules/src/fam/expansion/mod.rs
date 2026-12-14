//! PHASE 6 EXPANSION — 30 additional independently implemented modules.
//!
//! Final delivery expansion family. Every module here provides a real
//! implementation (algorithm + typed API + tests), registers through the
//! Module API Hub like every other family, and is honest about where its
//! work executes:
//!
//! - `render_x` (9): hierarchical-Z occlusion culling, indirect draw
//!   generation, virtual texture management, texture streaming, meshlet
//!   construction, PCSS/VSM advanced shadow filtering, compute-style
//!   particle simulation, impostor billboards, temporal upscaling.
//!   These are CPU-executed algorithm implementations (image/buffer
//!   libraries) that feed the renderer's control surfaces; they do NOT
//!   claim GPU shader execution — the existing GPU backend keeps its own
//!   shader paths (`engine/src/render/gpu`).
//! - `world_x` (5): biome blending, cave ecology, weather fronts,
//!   environmental disturbance/recovery, world chronicle.
//! - `physics_x` (5): buoyancy, particle↔body coupling, aerodynamics,
//!   force fields, explosions.
//! - `ai_anim_x` (4): influence maps, formation system, advanced
//!   locomotion (gait/foot planting), root motion.
//! - `gameplay_x` (5): achievements, tutorial, world map/fog-of-war,
//!   localization, game UI framework.
//! - `infra_x` (2): job system (task graph), object pooling.
//!
//! Nothing here duplicates an existing module id or API id (checked
//! against the full Phase 5/5.5 inventory).

pub mod ai_anim_x;
pub mod gameplay_x;
pub mod infra_x;
pub mod physics_x;
pub mod render_x;
pub mod world_x;

use everywhen_engine::modules::lifecycle::Module;

/// Register all 30 expansion modules. Returns the number registered.
pub fn register_expansion_family(
    engine: &mut everywhen_engine::Engine,
) -> everywhen_engine::Result<usize> {
    let mut n = 0;
    let mods: Vec<Box<dyn Module>> = vec![
        // rendering systems
        Box::new(render_x::HzbOcclusionModule::new()),
        Box::new(render_x::IndirectDrawModule::new()),
        Box::new(render_x::VirtualTextureModule::new()),
        Box::new(render_x::TextureStreamingModule::new()),
        Box::new(render_x::MeshletModule::new()),
        Box::new(render_x::ShadowFilterModule::new()),
        Box::new(render_x::ParticleSimModule::new()),
        Box::new(render_x::ImpostorModule::new()),
        Box::new(render_x::UpscalingModule::new()),
        // world systems
        Box::new(world_x::BiomeBlendModule::new()),
        Box::new(world_x::CaveEcologyModule::new()),
        Box::new(world_x::WeatherFrontModule::new()),
        Box::new(world_x::DisturbanceModule::new()),
        Box::new(world_x::ChronicleModule::new()),
        // physics systems
        Box::new(physics_x::BuoyancyModule::new()),
        Box::new(physics_x::ParticleCouplingModule::new()),
        Box::new(physics_x::AerodynamicsModule::new()),
        Box::new(physics_x::ForceFieldModule::new()),
        Box::new(physics_x::ExplosionModule::new()),
        // AI + animation
        Box::new(ai_anim_x::InfluenceMapModule::new()),
        Box::new(ai_anim_x::FormationModule::new()),
        Box::new(ai_anim_x::LocomotionModule::new()),
        Box::new(ai_anim_x::RootMotionModule::new()),
        // gameplay
        Box::new(gameplay_x::AchievementModule::new()),
        Box::new(gameplay_x::TutorialModule::new()),
        Box::new(gameplay_x::WorldMapModule::new()),
        Box::new(gameplay_x::LocalizationModule::new()),
        Box::new(gameplay_x::GameUiModule::new()),
        // infrastructure
        Box::new(infra_x::JobSystemModule::new()),
        Box::new(infra_x::PoolingModule::new()),
    ];
    for m in mods {
        engine.register_module(m)?;
        n += 1;
    }
    Ok(n)
}
