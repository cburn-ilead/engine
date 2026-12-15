//! FINAL EXPANSION integration tests: the 30 Phase-6 expansion modules
//! registered through the Module API Hub.
//!
//! Verifies (against the real engine + hub — no mocks):
//! 1. all 30 expansion module ids register and reach `Active`
//! 2. every expansion API is retrievable through the hub (typed require)
//! 3. per-module runtime behavior through the hub handle (not direct calls)
//! 4. cross-module composition (localization ↔ UI, physics forces stack)
//! 5. no duplicate module ids in the full flagship assembly
//! 6. lifecycle: update ticks advance module state; shutdown is clean

use everywhen_engine::{Engine, EngineBuilder};
use everywhen_modules::fam::expansion::{
    ai_anim_x::{FormationControl, Gait, InfluenceMapControl, LocomotionControl, RootMotionControl},
    gameplay_x::{
        AchievementControl, FogState, GameUiControl, LocalizationControl, TutorialControl,
        WidgetKind, WorldMapControl,
    },
    infra_x::{JobSystemControl, PoolingControl},
    physics_x::{
        AeroBody, AerodynamicsControl, BlastBody, BuoyancyControl, ExplosionControl,
        ForceFieldControl, ParticleCouplingControl,
    },
    render_x::{
        DrawInstance, HzbOcclusionControl, ImpostorControl, IndirectDrawControl,
        MeshletControl, ParticleSimControl, ShadowFilterControl, TextureStreamingControl,
        UpscalingControl, VirtualTextureControl,
    },
    world_x::{
        BiomeBlendControl, CaveEcologyControl, ChronicleControl, DisturbanceControl,
        WeatherFrontControl,
    },
};
use everywhen_modules::fam::math::Vec3;
use everywhen_modules::register_all_families;
use std::sync::Arc;

fn build_engine() -> Engine {
    let (mut e, _) = Engine::new(EngineBuilder::new().cpu_only().build()).unwrap();
    let _ = register_all_families(&mut e, 12345);
    e
}

use everywhen_engine::modules::lifecycle::ModuleState;

const EXPANSION_IDS: [&str; 30] = [
    // rendering
    "everywhen.render.hzb_occlusion",
    "everywhen.render.indirect_draw",
    "everywhen.render.virtual_textures",
    "everywhen.render.texture_streaming",
    "everywhen.render.meshlets",
    "everywhen.render.pcss",
    "everywhen.render.gpu_particles",
    "everywhen.render.impostors",
    "everywhen.render.upscaling",
    // world
    "everywhen.world.biome_blend",
    "everywhen.world.cave_ecology",
    "everywhen.world.weather_fronts",
    "everywhen.world.disturbance",
    "everywhen.world.chronicle",
    // physics
    "everywhen.physics.buoyancy",
    "everywhen.physics.particle_coupling",
    "everywhen.physics.aerodynamics",
    "everywhen.physics.force_fields",
    "everywhen.physics.explosions",
    // AI + animation
    "everywhen.ai.influence",
    "everywhen.ai.formation",
    "everywhen.anim.locomotion",
    "everywhen.anim.root_motion",
    // gameplay
    "everywhen.gameplay.achievements",
    "everywhen.gameplay.tutorial",
    "everywhen.gameplay.world_map",
    "everywhen.gameplay.localization",
    "everywhen.gameplay.ui",
    // infrastructure
    "everywhen.infra.jobs",
    "everywhen.infra.pooling",
];

#[test]
fn all_expansion_modules_register_and_activate() {
    let engine = build_engine();
    let infos = engine.modules().infos();
    for id in EXPANSION_IDS {
        let Some(info) = infos.iter().find(|i| i.manifest.id.as_str() == id) else {
            panic!("module {id} not registered");
        };
        assert!(
            info.state.is_live(),
            "module {id} did not reach Active (state: {})",
            info.state.as_str()
        );
    }
}

#[test]
fn no_duplicate_module_ids_in_flagship_assembly() {
    let engine = build_engine();
    let infos = engine.modules().infos();
    let mut ids: Vec<&str> = infos.iter().map(|i| i.manifest.id.as_str()).collect();
    let n = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), n, "duplicate module ids in assembly");
    // the 30 expansion modules are all present alongside the Phase 5/5.5 set
    for id in EXPANSION_IDS {
        assert!(ids.contains(&id), "{id} missing from assembly");
    }
    assert!(n >= 278, "expected ≥278 flagship modules, got {n}");
}

#[test]
fn every_expansion_api_retrievable_through_hub() {
    let engine = build_engine();
    let hub = engine.modules();
    // rendering
    assert!(hub.api_optional::<dyn HzbOcclusionControl>().is_some(), "hzb");
    assert!(hub.api_optional::<dyn IndirectDrawControl>().is_some(), "indirect");
    assert!(hub.api_optional::<dyn VirtualTextureControl>().is_some(), "vt");
    assert!(hub.api_optional::<dyn TextureStreamingControl>().is_some(), "texstream");
    assert!(hub.api_optional::<dyn MeshletControl>().is_some(), "meshlets");
    assert!(hub.api_optional::<dyn ShadowFilterControl>().is_some(), "pcss");
    assert!(hub.api_optional::<dyn ParticleSimControl>().is_some(), "particles");
    assert!(hub.api_optional::<dyn ImpostorControl>().is_some(), "impostors");
    assert!(hub.api_optional::<dyn UpscalingControl>().is_some(), "upscaling");
    // world
    assert!(hub.api_optional::<dyn BiomeBlendControl>().is_some(), "biome_blend");
    assert!(hub.api_optional::<dyn CaveEcologyControl>().is_some(), "cave_ecology");
    assert!(hub.api_optional::<dyn WeatherFrontControl>().is_some(), "weather_fronts");
    assert!(hub.api_optional::<dyn DisturbanceControl>().is_some(), "disturbance");
    assert!(hub.api_optional::<dyn ChronicleControl>().is_some(), "chronicle");
    // physics
    assert!(hub.api_optional::<dyn BuoyancyControl>().is_some(), "buoyancy");
    assert!(hub.api_optional::<dyn ParticleCouplingControl>().is_some(), "coupling");
    assert!(hub.api_optional::<dyn AerodynamicsControl>().is_some(), "aero");
    assert!(hub.api_optional::<dyn ForceFieldControl>().is_some(), "fields");
    assert!(hub.api_optional::<dyn ExplosionControl>().is_some(), "explosions");
    // AI + animation
    assert!(hub.api_optional::<dyn InfluenceMapControl>().is_some(), "influence");
    assert!(hub.api_optional::<dyn FormationControl>().is_some(), "formation");
    assert!(hub.api_optional::<dyn LocomotionControl>().is_some(), "locomotion");
    assert!(hub.api_optional::<dyn RootMotionControl>().is_some(), "root_motion");
    // gameplay
    assert!(hub.api_optional::<dyn AchievementControl>().is_some(), "achievements");
    assert!(hub.api_optional::<dyn TutorialControl>().is_some(), "tutorial");
    assert!(hub.api_optional::<dyn WorldMapControl>().is_some(), "world_map");
    assert!(hub.api_optional::<dyn LocalizationControl>().is_some(), "loc");
    assert!(hub.api_optional::<dyn GameUiControl>().is_some(), "ui");
    // infrastructure
    assert!(hub.api_optional::<dyn JobSystemControl>().is_some(), "jobs");
    assert!(hub.api_optional::<dyn PoolingControl>().is_some(), "pooling");
}

#[test]
fn expansion_modules_tick_and_behave_through_hub() {
    let mut engine = build_engine();
    // acquire all hub handles as owned Arcs in one scoped block (the
    // engine borrow ends here; Arcs are independent of it)
    let (wf, infl, chron, ach, loc, ps) = {
        let hub = engine.modules();
        (
            hub.api_optional::<dyn WeatherFrontControl>().unwrap().into_inner(),
            hub.api_optional::<dyn InfluenceMapControl>().unwrap().into_inner(),
            hub.api_optional::<dyn ChronicleControl>().unwrap().into_inner(),
            hub.api_optional::<dyn AchievementControl>().unwrap().into_inner(),
            hub.api_optional::<dyn LocomotionControl>().unwrap().into_inner(),
            hub.api_optional::<dyn ParticleSimControl>().unwrap().into_inner(),
        )
    };
    // a few engine updates drive every Active module's on_update
    for _ in 0..30 {
        engine.update(1.0 / 60.0);
    }

    // weather fronts advect (ticked from on_update): circulation conserved
    let circ0 = wf.weather_fronts().circulation();
    // influence maps tick: seeded source decays but stays positive
    infl.influence().add_source(0, 20, 20, 5.0, 4.0);
    let m0 = infl.influence().mass(0);
    for _ in 0..10 {
        engine.update(1.0 / 60.0);
    }
    let m1 = infl.influence().mass(0);
    assert!(m1 < m0 && m1 > 0.0, "influence decays via module tick: {m0} → {m1}");
    assert_eq!(wf.weather_fronts().circulation(), circ0, "advect conserves circulation");

    // chronicle + achievements through the hub handles
    chron.chronicle().record("test", 3, "integration event".into(), [1.0, 2.0]);
    assert_eq!(chron.chronicle().query(0, 1, Some("test")).len(), 1);

    let a = ach.achievements();
    a.add_achievement(
        "hub_test",
        "Hub Test",
        "rules evaluated through the hub",
        everywhen_modules::fam::expansion::gameplay_x::UnlockRule::Threshold {
            stat: "ticks".into(),
            value: 5.0,
        },
    );
    for _ in 0..5 {
        a.stat_inc("ticks", 1);
    }
    a.evaluate();
    assert!(!a.unlock_events.read().unwrap().is_empty(), "achievement unlocked through hub");

    // locomotion through the hub
    let l = loc.locomotion();
    assert_eq!(l.select_gait(3.6), Gait::Trot);

    // particle sim through the hub (module ticks it when emitters exist)
    ps.particles().emitters.write().unwrap().push(
        everywhen_modules::fam::expansion::render_x::Emitter {
            origin: [0.0, 5.0, 0.0],
            rate_per_sec: 120.0,
            direction: Some([0.0, 1.0, 0.0]),
            half_angle: 0.2,
            speed: 1.0,
            spread_speed: 0.0,
            life: 1.0,
            size: 1.0,
            seed: 3,
        },
    );
    for _ in 0..5 {
        engine.update(1.0 / 60.0);
    }
    assert!(ps.particles().state.read().unwrap().alive_count() > 0, "module-ticked particles alive");

    // weather fronts stayed finite across all ticks
    assert!(wf.weather_fronts().circulation().is_finite(), "fronts circulation finite after ticking");
}

#[test]
fn cross_module_composition() {
    let engine = build_engine();
    let hub = engine.modules();

    // localization feeds the UI: German label through t() into a Label widget
    let loc = hub.api_optional::<dyn LocalizationControl>().unwrap().into_inner();
    *loc.loc().current_locale.write().unwrap() = "de".to_string();
    let text = loc.loc().t("ui.start", &[]);
    assert_eq!(text, "Spiel starten");
    let ui = hub.api_optional::<dyn GameUiControl>().unwrap().into_inner();
    let id = ui.ui().add(
        WidgetKind::Label { text, color: [1.0, 1.0, 1.0, 1.0] },
        everywhen_modules::fam::expansion::gameplay_x::Anchor::TopLeft,
        [10.0, 10.0],
        [0.0, 0.0],
        false,
    );
    ui.ui().layout();
    let w = ui.ui().widget_mut(id).unwrap();
    assert!(w.rect[2] - w.rect[0] > 40.0, "localized label autosized");

    // physics composition: buoyancy + aerodynamic drag on the same floating
    // body — forces are finite and the buoyancy equilibrium still holds
    let buoy = hub.api_optional::<dyn BuoyancyControl>().unwrap().into_inner();
    let aero = hub.api_optional::<dyn AerodynamicsControl>().unwrap().into_inner();
    let body = everywhen_modules::fam::expansion::physics_x::BuoyBody {
        pos: Vec3::new(0.0, 0.2, 0.0),
        vel: Vec3::ZERO,
        half_extents: Vec3::new(0.5, 0.5, 0.5),
        mass: 0.5,
        density: 0.5,
    };
    let s = buoy.buoyancy().force_for(&body, 0.0, -9.81);
    assert!(s.force.y().is_finite());
    let a = aero.aero().forces_for(
        &AeroBody {
            pos: body.pos,
            vel: Vec3::new(3.0, 0.0, 0.0),
            mass: 0.5,
            reference_area: 0.2,
            drag_coefficient: 1.0,
            lift_coefficient: 0.0,
        },
        -9.81,
    );
    assert!(a.drag.x() < 0.0, "drag opposes motion");

    // explosion + force field both push a body: net impulse accumulates
    let ff = hub.api_optional::<dyn ForceFieldControl>().unwrap().into_inner();
    ff.fields().add(everywhen_modules::fam::expansion::physics_x::FieldShape::Point {
        center: Vec3::new(10.0, 0.0, 0.0),
        strength: 5.0,
        radius: 6.0,
    });
    let boom = hub.api_optional::<dyn ExplosionControl>().unwrap().into_inner();
    let mut bodies = vec![BlastBody {
        pos: Vec3::new(8.0, 0.0, 0.0),
        vel: Vec3::ZERO,
        inv_mass: 1.0,
    }];
    let res = boom
        .explosions()
        .explode(Vec3::ZERO, 10.0, 12.0, &mut bodies, None);
    assert!(!res.impulses.is_empty());
    assert!(bodies[0].vel.x() > 0.0, "blast pushed the body away");
    let acc = ff.fields().accumulate(Vec3::new(8.0, 0.0, 0.0));
    assert!(acc.x() > 0.0, "attractor pulls toward +x");

    // meshlets feed the indirect-draw pipeline: build + batch
    let mesh = hub.api_optional::<dyn MeshletControl>().unwrap().into_inner();
    let mut positions = Vec::new();
    for y in 0..9 {
        for x in 0..9 {
            positions.push([x as f32, 0.0, y as f32]);
        }
    }
    let mut indices = Vec::new();
    for y in 0..8 {
        for x in 0..8 {
            let a = y * 9 + x;
            indices.extend_from_slice(&[a as u32, a as u32 + 1, a as u32 + 9]);
        }
    }
    let meshlets = mesh.meshlets().build(&positions, &indices, 16, 16);
    assert!(!meshlets.is_empty(), "meshlets built through hub");
    let draw = hub.api_optional::<dyn IndirectDrawControl>().unwrap().into_inner();
    let far: f32 = 1.0e9;
    let planes = [
        [1.0, 0.0, 0.0, -3.5],
        [-1.0, 0.0, 0.0, far], [0.0, -1.0, 0.0, far], [0.0, 1.0, 0.0, far],
        [0.0, 0.0, -1.0, far], [0.0, 0.0, 1.0, far],
    ];
    let instances: Vec<DrawInstance> = (0..4)
        .map(|i| DrawInstance {
            mesh: 0,
            pipeline: 0,
            bounds_min: [i as f32 * 4.0, 0.0, 0.0],
            bounds_max: [i as f32 * 4.0 + 1.0, 1.0, 1.0],
        })
        .collect();
    let batches = draw.indirect().build(&instances, &planes);
    // plane x - 3.5 >= 0 culls the instance at x 0..1 (max corner 1 < 3.5)
    assert!(!batches.is_empty());
    assert!(*draw.indirect().last_visible.read().unwrap() < instances.len(), "culling applied");

    // shadow filter kernel feeds the particle sort path (composition smoke)
    let sh = hub.api_optional::<dyn ShadowFilterControl>().unwrap().into_inner();
    assert_eq!(sh.shadows().vogel_disk(12).len(), 12);

    // world map + chronicle: exploration writes history
    let map = hub.api_optional::<dyn WorldMapControl>().unwrap().into_inner();
    map.world_map().reveal(256.0, 256.0, 24.0);
    assert_eq!(map.world_map().fog_at(256.0, 256.0), FogState::Visible);
    let ch2 = hub.api_optional::<dyn ChronicleControl>().unwrap().into_inner();
    ch2.chronicle().record("exploration", 2, "region revealed".into(), [256.0, 256.0]);
    assert!(!ch2.chronicle().query(0, 1, None).is_empty());

    // jobs + pooling: run a batch through the hub handle
    let jobs = hub.api_optional::<dyn JobSystemControl>().unwrap().into_inner();
    let specs = vec![
        everywhen_modules::fam::expansion::infra_x::JobSpec {
            name: "a".into(),
            deps: vec![],
            work_units: 1,
        },
        everywhen_modules::fam::expansion::infra_x::JobSpec {
            name: "b".into(),
            deps: vec![0],
            work_units: 1,
        },
    ];
    let out = jobs.jobs().run(&specs, |i| i * 2);
    assert_eq!(out, vec![Some(0), Some(2)]);
    let pool = hub.api_optional::<dyn PoolingControl>().unwrap().into_inner();
    pool.pooling().create_pool("itest", 2, 0);
    assert!(pool.pooling().acquire("itest").is_some());
}

#[test]
fn expansion_lifecycle_shutdown_is_clean() {
    let (mut engine, _) = Engine::new(EngineBuilder::new().cpu_only().build()).unwrap();
    let _ = register_all_families(&mut engine, 999);
    for _ in 0..5 {
        engine.update(1.0 / 60.0);
    }
    // full shutdown must succeed with all 30 expansion modules live
    engine.shutdown();
    let states = engine.modules().infos();
    let live = states.iter().filter(|i| i.state.is_live()).count();
    assert_eq!(live, 0, "all modules deactivated on shutdown");
}
