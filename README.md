# vivarium

A realtime 3D ecosystem simulation with multiple interacting species, built with [Bevy](https://bevyengine.org/).

## Live on the Web
- https://an.org/vivarium/

## What happens here?

Insects swarm through the air with Brownian motion. Birds flock and hunt them with cone-of-sight predation, then nest on tree branches, lay eggs, and raise hatchlings. Squirrels climb the L-system trees along a navigation graph, detect unguarded hatchlings, and stalk them — triggering parent birds to rush back and defend. Wind bends the trees and drifts the insects.

## Running

### Native (Desktop)
```bash
cargo run
```

### Web Development
```bash
trunk serve
```

### Web Build & Deploy
```bash
./build.sh   # trunk build --release + brotli compression
./up.sh       # upload to GCS
```

## Demos

```bash
cargo run --example nesting_demo     # bird lifecycle: hunt, nest, incubate, hatch
cargo run --example predation_demo   # squirrel vs hatchling, parent bird defense
```

## Architecture

ECS composition with logic/visual separation. Spawn an animal with its marker component, a `Transform` and a `Velocity`: required components fill in the rest, and observers in `VivariumPlugin` give it meshes. The light, ground and on-screen text are BSN scenes (`src/stage.rs`, `src/wind.rs`).

Each frame runs these steps in order (`VivariumSystems` in `src/lib.rs`):

```
Sense      wind_update, rebuild_spatial_index
Steer      brownian_motion, swarm_cohesion, flocking, hunt, bird_fly_to_target
Move       movement, boundary_force, face_velocity, wind_tree
React      eating, bird_lifecycle, hatchling_alert
Squirrels  hatchling_detection, behavior, movement, flee
Present    camera, sound, on-screen text
```

Systems that touch the same data run in the order listed, and the rest may run in parallel (`chain_weak`). A test fails if a new system has no defined order. To see the names of the systems it reports, run:

```bash
cargo test --features bevy/debug --test app_structure_tests
```

3D spatial index (HashMap grid with 27-cell neighborhood queries) enables efficient neighbor lookups. L-system trees provide navigation graphs for squirrel pathfinding.

## Tests

```bash
cargo test
```
