# EVERYWHEN ENGINE

> **Repository status (2026-12-15):** this GitHub tree currently holds the
> workspace root files, module-system entry points, expansion infrastructure
> module + tests, and the delivery documents (11 files, byte-exact)
> — the complete 373-file project (including the 30-module final expansion,
> all sources, docs and binary artifacts) is delivered in
> `everywhen-engine-complete.zip` / `everywhen-engine-source.tar.gz`
> (checksums: `everywhen-engine-SHA256SUMS.txt`) and can be populated into
> this repository with one command — see **`REPOPULATE.md`**. Exact delivery
> state and honest limitations: **`EVERYWHEN_FINAL_DELIVERY_REPORT.md`**.

A headless-capable, plugin-extensible, ~280-module 3D engine: external
developers, studios, technical artists, editors and AI agents integrate it
as a rendering & scene SERVICE — the core never requires a window or GUI
framework.

```
everywhen/
├── engine/            everywhen-engine — the window-free core
│   └── src/render/    CPU software renderer + wgpu GPU backend (shared API)
│   └── src/modules/   the Module API Hub (registry, typed APIs, lifecycle)
├── modules/           everywhen-modules — the module ecosystem
│   └── src/sys/       adapted legacy CPU subsystems (Phase 4E)
│   └── src/fam/       Phase 5 module families (world, physics, anim, AI,
│                      gameplay, audio, net, render, tools, infra)
│   └── src/fam/expansion/  Phase 6 final expansion (30 modules: HZB
│                      occlusion, indirect draws, virtual textures,
│                      texture streaming, meshlets, PCSS/VSM, compute-style
│                      particles, impostors, temporal upscaling, biome
│                      blending, cave ecology, weather fronts, disturbance
│                      & recovery, chronicle, buoyancy, particle coupling,
│                      aerodynamics, force fields, explosions, influence
│                      maps, formations, locomotion, root motion,
│                      achievements, tutorial, world map, localization,
│                      game UI, job system, pooling)
├── abi/               everywhen-abi — C ABI (cdylib) + include/everywhen.h
├── ai/                everywhen-ai — AI tools, JSON-RPC, everywhen-cli
├── editor/            everywhen-studio — the editor (egui, 37 tests)
├── samples/starter_viewer/    standalone viewer (external consumer)
├── examples/          A rust_previewer · B c_integration · C headless_render
│                      · D live_updates · E plugin_example
│                      · phase4e_demos (A–G) · phase5_integrated_demo
│                      · phase55_scenarios (12 cross-system scenarios)
│                      · gpu_bench · module_count
├── docs/              the SDK documentation set + module guides
├── templates/         module/API/manifest/test creation templates
└── artifacts/         actual rendered output images + reports
```

## Quick start

```bash
cargo test --workspace                    # full suite, CPU backend
cargo run -p example-phase5_integrated_demo   # flagship: world + weather +
                                             # physics + AI + audio + persistence
cargo run -p example-phase55_scenarios        # 12 cross-system scenarios
cargo run -p example-module_count             # module inventory (278 flagship)
cargo run -p example-gpu_bench                # repeatable GPU benchmark
cargo run -p example-phase4e_demos           # Demos A-G (module API hub)
cargo run -p everywhen-ai --bin everywhen-cli -- render demo out.png --cpu
cargo run -p example-rust_previewer
cd examples/c_integration && make && ./everywhen_c_example out.png
cargo build -p starter-viewer             # windowed viewer (needs a display)
cargo test -p everywhen-studio            # editor test suite (needs Xvfb)
```

## Module system

Every subsystem registers through the **Module API Hub** with a validated
manifest (unique id, version, provided APIs, dependencies, capabilities,
config schema), a typed `Arc<dyn Trait>` API published to the hub, and the
full lifecycle (register → resolve → init → activate → update → deactivate
→ shutdown). Assemblies:

- **Flagship** (`everywhen_modules::register_all_families`) — 278 modules
  across 13 families (world, physics, animation, AI, gameplay, audio,
  network, rendering, tools, infrastructure + Phase 5.5 + the 30-module
  final expansion).
- **Legacy** (`everywhen_modules::register_all`) — the 15 Phase-4E adapted
  subsystems (alternative assembly; the two paths together are rejected
  loudly on API collision).
- **C ABI** — 17 exported functions in `abi/` for non-Rust integration.

## EVERYWHEN visual invariant

Monochrome surface albedo; FULL-RGB lighting, emission, fog, sky and
reflections; never a global framebuffer desaturation. Enforced at the
material/architecture level (see PHASE5_DELIVERY_REPORT.md).

## GPU requirements

The renderer runs on three backends behind one API: the CPU software
rasterizer (always available, headless), and the wgpu GPU backend
(Vulkan). On Linux the GPU path needs Vulkan 1.x drivers; in headless CI
the llvmpipe/lavapipe software Vulkan ICD is a valid fallback (see
`scripts/rtx5070ti_validation.sh` for the physical-GPU benchmark
procedure — RTX 5070 Ti was NOT physically validated in the sandbox).

## Phase reports

- `PHASE5_DELIVERY_REPORT.md` — the complete honest inventory (5-level
  classification), architecture/rendering/world/testing/performance
  reports, known limitations and next steps.
- `PHASE55_FINAL_REPORT.md` — Phase 5.5: fracture correctness fixes, 12
  cross-system scenarios, independent workstream verification.
- `EVERYWHEN_FINAL_DELIVERY_REPORT.md` — final delivery: the 30-module
  expansion, full regression results, packaging and GitHub delivery.
