//! Headless simulation: scene loading, player movement and interaction,
//! kinematic doors, triggers, sounds, spawning with ID remapping, scene
//! transitions with cleanup, and play/stop isolation of the authored file.

use copperframe_assets::import::audio::wav_bytes;
use copperframe_assets::project::{AssetDatabase, Project};
use copperframe_core::EntityId;
use copperframe_game::actions::{ActionState, names};
use copperframe_game::audio::Audio;
use copperframe_game::{
    Behavior, BehaviorDescriptor, Ctx, Entity, FieldDescriptor, Game, GameEvent, Outcome, Registry,
    Simulation,
};
use copperframe_scene::{
    AudioSourceComponent, BehaviorComponent, BodyKind, ColliderComponent, ColliderShape,
    Entity as SceneEntity, MeshComponent, MeshSource, PrimitiveShape, RigidbodyComponent, Scene,
    Transform,
};
use glam::{Vec2, Vec3};

struct Door {
    open: bool,
    closed_y: Option<f32>,
}
impl Behavior for Door {
    fn fixed_update(&mut self, ctx: &mut Ctx, me: Entity) {
        let Some(mut t) = ctx.local(me) else { return };
        let closed = *self.closed_y.get_or_insert(t.translation.y);
        let target = if self.open { closed + 3.0 } else { closed };
        let step = 2.0 * ctx.dt();
        t.translation.y += (target - t.translation.y).clamp(-step, step);
        ctx.set_local(me, t);
    }
    fn on_message(&mut self, ctx: &mut Ctx, me: Entity, message: &str, _from: Option<Entity>) {
        if message == "toggle" {
            self.open = !self.open;
            ctx.play_sound(me);
        }
    }
}

struct Switch {
    target: Option<EntityId>,
}
impl Behavior for Switch {
    fn interaction_prompt(&self) -> Option<String> {
        Some("Pull lever".into())
    }
    fn on_interact(&mut self, ctx: &mut Ctx, me: Entity, _by: Entity) {
        if let Some(door) = self.target.and_then(|id| ctx.find(id)) {
            ctx.send(door, Some(me), "toggle");
        }
    }
}

struct Exit;
impl Behavior for Exit {
    fn on_trigger(&mut self, ctx: &mut Ctx, _me: Entity, other: Entity, entered: bool) {
        if entered
            && ctx
                .world()
                .get::<&copperframe_game::builtin::PlayerTag>(other)
                .is_ok()
        {
            ctx.finish("You escaped");
        }
    }
}

/// Logs its first landing and kicks itself up once.
struct Bouncer {
    kicked: bool,
}
impl Behavior for Bouncer {
    fn on_collision(&mut self, ctx: &mut Ctx, me: Entity, other: Entity, started: bool) {
        if started && !self.kicked {
            self.kicked = true;
            let name = ctx.name(other);
            ctx.log(GameEvent::Custom {
                name: "landed".into(),
                detail: name,
            });
            let up = Vec3::Y * 6.0 * ctx.mass(me);
            ctx.apply_impulse(me, up);
        }
    }
}

struct TestGame;
impl Game for TestGame {
    fn title(&self) -> String {
        "Test".into()
    }
    fn register(&self, r: &mut Registry) {
        r.register(BehaviorDescriptor {
            kind: "test.door",
            description: "door",
            fields: vec![],
            create: |_| {
                Ok(Box::new(Door {
                    open: false,
                    closed_y: None,
                }))
            },
        });
        r.register(BehaviorDescriptor {
            kind: "test.switch",
            description: "switch",
            fields: vec![FieldDescriptor::entity("target", "door")],
            create: |p| {
                Ok(Box::new(Switch {
                    target: p.entity("target"),
                }))
            },
        });
        r.register(BehaviorDescriptor {
            kind: "test.exit",
            description: "exit",
            fields: vec![],
            create: |_| Ok(Box::new(Exit)),
        });
        r.register(BehaviorDescriptor {
            kind: "test.bouncer",
            description: "bouncer",
            fields: vec![],
            create: |_| Ok(Box::new(Bouncer { kicked: false })),
        });
    }
}

fn boxed(name: &str, pos: Vec3, size: Vec3, body: BodyKind) -> SceneEntity {
    let mut e = SceneEntity::new(name);
    e.transform = Transform::from_translation(pos);
    e.transform.scale = size;
    e.mesh = Some(MeshComponent {
        source: MeshSource::Primitive {
            shape: PrimitiveShape::Cube,
            texture: None,
            tile_size: None,
        },
        material: Default::default(),
    });
    e.collider = Some(ColliderComponent::new(ColliderShape::Box {
        size: Vec3::ONE,
    }));
    e.rigidbody = match body {
        BodyKind::Static => None,
        BodyKind::Dynamic => Some(RigidbodyComponent::dynamic()),
        BodyKind::Kinematic => Some(RigidbodyComponent::kinematic()),
    };
    e
}

/// A corridor along -Z: player at z=4, lever at x=1.2 z=1 (facing it means
/// turning right), door across the corridor at z=-1, exit zone at z=-4.
fn build(root: &std::path::Path) -> (Project, Scene, [EntityId; 4]) {
    let _ = std::fs::remove_dir_all(root);
    let project = Project::create(root, "Sim").unwrap();
    let sound = root.join("assets/door.wav");
    let samples: Vec<f32> = (0..2205).map(|i| (i as f32 * 0.2).sin() * 0.3).collect();
    std::fs::write(&sound, wav_bytes(22050, &samples)).unwrap();
    let sound_id = AssetDatabase::register(&project, &sound).unwrap().id;

    let mut scene = Scene::new("Corridor");
    let floor = boxed(
        "Floor",
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(4.0, 1.0, 12.0),
        BodyKind::Static,
    );
    let wall_l = boxed(
        "Wall L",
        Vec3::new(-1.5, 1.5, 0.0),
        Vec3::new(0.2, 3.0, 12.0),
        BodyKind::Static,
    );
    let wall_r = boxed(
        "Wall R",
        Vec3::new(1.5, 1.5, 0.0),
        Vec3::new(0.2, 3.0, 12.0),
        BodyKind::Static,
    );
    let mut door = boxed(
        "Door",
        Vec3::new(0.0, 1.25, -1.0),
        Vec3::new(2.8, 2.5, 0.2),
        BodyKind::Kinematic,
    );
    door.behaviors = vec![BehaviorComponent::new("test.door")];
    let mut audio = AudioSourceComponent::new(sound_id);
    audio.spatial = true;
    door.audio = Some(audio);
    let mut lever = boxed(
        "Lever",
        Vec3::new(1.3, 1.2, 1.0),
        Vec3::new(0.2, 0.4, 0.6),
        BodyKind::Static,
    );
    lever.behaviors =
        vec![BehaviorComponent::new("test.switch").with("target", door.id.to_string())];
    let mut exit = SceneEntity::new("Exit");
    exit.transform = Transform::from_translation(Vec3::new(0.0, 1.0, -4.0));
    let mut zone = ColliderComponent::new(ColliderShape::Box {
        size: Vec3::new(2.5, 2.0, 1.0),
    });
    zone.sensor = true;
    exit.collider = Some(zone);
    exit.behaviors = vec![BehaviorComponent::new("test.exit")];
    let mut player = SceneEntity::new("Player");
    player.transform = Transform::from_translation(Vec3::new(0.0, 0.0, 4.0));
    player.behaviors = vec![BehaviorComponent::new("psx.player")];
    let ids = [player.id, door.id, lever.id, exit.id];
    scene.entities = vec![floor, wall_l, wall_r, door, lever, exit, player];
    assert!(scene.problems().is_empty(), "{:?}", scene.problems());
    let path = project.startup_scene_path();
    copperframe_scene::save_scene(&scene, &path).unwrap();
    (project, scene, ids)
}

fn run(sim: &mut Simulation, ticks: u32, held: &[&str], look: Vec2) {
    for _ in 0..ticks {
        sim.tick(&ActionState::scripted(held, &[], look));
    }
}

#[test]
fn walk_pull_lever_open_door_and_exit() {
    let root = std::env::temp_dir().join(format!("psx_sim_{}", std::process::id()));
    let (project, _scene, [player, door, _lever, _exit]) = build(&root);
    let scene_path = project.startup_scene_path();
    let authored = std::fs::read(&scene_path).unwrap();

    let mut sim = Simulation::new(project.clone(), Box::new(TestGame), Audio::silent());
    sim.load_scene_file(&scene_path).unwrap();
    assert!(sim.take_warnings().is_empty());
    assert_eq!(
        sim.body_count(),
        6,
        "the player capsule is created on its first tick"
    );
    run(&mut sim, 1, &[], Vec2::ZERO);
    assert_eq!(sim.body_count(), 7, "player capsule created on start");

    // Walk to z = 1.
    run(&mut sim, 72, &[names::MOVE_FORWARD], Vec2::ZERO);
    let p = sim.find(player).unwrap();
    let pos = sim
        .world()
        .get::<&copperframe_game::sim::Local>(p)
        .unwrap()
        .0
        .translation;
    assert!((pos.z - 1.0).abs() < 0.2 && pos.y.abs() < 0.05, "{pos:?}");
    // The closed door blocks the way.
    run(&mut sim, 120, &[names::MOVE_FORWARD], Vec2::ZERO);
    let pos = sim
        .world()
        .get::<&copperframe_game::sim::Local>(p)
        .unwrap()
        .0
        .translation;
    assert!(pos.z > -0.95, "door blocks: {pos:?}");
    // Back up, turn right 90° (look x = +90° over 9 ticks) to face the lever.
    run(&mut sim, 36, &[names::MOVE_BACK], Vec2::ZERO);
    run(&mut sim, 9, &[], Vec2::new(10.0, -2.0));
    run(&mut sim, 1, &[], Vec2::ZERO);
    assert_eq!(sim.hud().prompt.as_deref(), Some("[E] Pull lever"));
    sim.tick(&ActionState::scripted(&[], &[names::INTERACT], Vec2::ZERO));
    let events = sim.take_events();
    assert!(events.iter().any(|e| e.event
        == GameEvent::Interacted {
            entity: "Lever".into()
        }));
    assert!(events.iter().any(|e| e.event
        == GameEvent::SoundStarted {
            entity: "Door".into()
        }));
    // Door rises; turn back and walk to the exit.
    run(&mut sim, 120, &[], Vec2::ZERO);
    let d = sim.find(door).unwrap();
    let dy = sim
        .world()
        .get::<&copperframe_game::sim::Local>(d)
        .unwrap()
        .0
        .translation
        .y;
    assert!(dy > 4.0, "door opened: {dy}");
    run(&mut sim, 9, &[], Vec2::new(-10.0, 2.0));
    run(
        &mut sim,
        200,
        &[names::MOVE_FORWARD, names::RUN],
        Vec2::ZERO,
    );
    assert_eq!(
        sim.outcome(),
        Some(&Outcome::Finished {
            message: "You escaped".into()
        })
    );
    let events = sim.take_events();
    assert!(
        events.iter().any(
            |e| matches!(&e.event, GameEvent::TriggerEntered { sensor, .. } if sensor == "Exit")
        )
    );

    // Stopping never touched the authored scene.
    sim.shutdown();
    assert_eq!(sim.entity_count(), 0);
    assert_eq!(sim.body_count(), 0);
    assert_eq!(sim.emitter_count(), 0);
    assert_eq!(std::fs::read(&scene_path).unwrap(), authored);
    std::fs::remove_dir_all(&root).unwrap();
}

struct Spawner {
    template: Option<EntityId>,
    spawned: Option<EntityId>,
}
impl Behavior for Spawner {
    fn fixed_update(&mut self, ctx: &mut Ctx, _me: Entity) {
        if ctx.tick() == 2 {
            let t = Transform::from_translation(Vec3::new(5.0, 0.0, 0.0));
            self.spawned = self.template.and_then(|id| ctx.instantiate(id, t));
            ctx.state_mut().insert(
                "spawned".into(),
                serde_json::json!(self.spawned.map(|i| i.to_string())),
            );
        }
        if ctx.tick() == 4 {
            ctx.load_scene("scenes/second.scene.json");
        }
    }
}

struct SpawnGame;
impl Game for SpawnGame {
    fn title(&self) -> String {
        "Spawn".into()
    }
    fn register(&self, r: &mut Registry) {
        TestGame.register(r);
        r.register(BehaviorDescriptor {
            kind: "test.spawner",
            description: "spawner",
            fields: vec![FieldDescriptor::entity("template", "what")],
            create: |p| {
                Ok(Box::new(Spawner {
                    template: p.entity("template"),
                    spawned: None,
                }))
            },
        });
    }
}

#[test]
fn instantiate_remaps_references_and_scene_change_cleans_up() {
    let root = std::env::temp_dir().join(format!("psx_sim_spawn_{}", std::process::id()));
    let (project, mut scene, [_, door, lever, _]) = build(&root);
    // Template: the door with the lever re-parented under it.
    scene.get_mut(lever).unwrap().parent = Some(door);
    scene.get_mut(lever).unwrap().collider = None;
    let mut spawner = SceneEntity::new("Spawner");
    spawner.behaviors =
        vec![BehaviorComponent::new("test.spawner").with("template", door.to_string())];
    scene.entities.push(spawner);
    // The kinematic door is a root; fine for the template.
    assert!(scene.problems().is_empty(), "{:?}", scene.problems());
    let second = Scene::new("Second");
    copperframe_scene::save_scene(&second, &root.join("scenes/second.scene.json")).unwrap();

    let mut sim = Simulation::new(project, Box::new(SpawnGame), Audio::silent());
    let path = root.join("scenes/main.scene.json");
    sim.load_scene(scene.clone(), &path).unwrap();
    let before = (sim.entity_count(), sim.body_count(), sim.emitter_count());
    assert_eq!(sim.cached_assets().1, 1, "the door sound is decoded");
    run(&mut sim, 4, &[], Vec2::ZERO);
    // A copy of door + lever exists with fresh IDs.
    assert_eq!(sim.entity_count(), before.0 + 2);
    assert_eq!(
        sim.body_count(),
        before.1 + 1 + 1,
        "door copy body + player capsule"
    );
    assert_eq!(sim.emitter_count(), before.2 + 1);
    let new_door: EntityId = sim.state()["spawned"].as_str().unwrap().parse().unwrap();
    assert_ne!(new_door, door);
    let copy = sim.find(new_door).unwrap();
    let copy_pos = sim
        .world()
        .get::<&copperframe_game::sim::WorldMatrix>(copy)
        .unwrap()
        .current
        .w_axis;
    assert_eq!(copy_pos.x, 5.0);
    // The copied lever targets the copied door, not the original.
    let copied_lever = sim
        .world()
        .query::<(
            &copperframe_game::sim::Parent,
            &copperframe_game::sim::Source,
        )>()
        .iter()
        .find(|(p, _)| p.0 == copy)
        .map(|(_, s)| s.0.clone())
        .unwrap();
    assert_eq!(
        copied_lever.behaviors[0].params["target"],
        serde_json::json!(new_door.to_string())
    );

    // Tick 4 requests the second scene: everything from the first is gone,
    // game state survives.
    run(&mut sim, 1, &[], Vec2::ZERO);
    assert_eq!(sim.scene().unwrap().name, "Second");
    assert_eq!(sim.entity_count(), 0);
    assert_eq!(sim.body_count(), 0);
    assert_eq!(sim.emitter_count(), 0);
    assert!(sim.state().contains_key("spawned"));
    // The second scene uses no assets: cached models and sounds are freed.
    assert_eq!(sim.cached_assets(), (0, 0));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn unknown_behaviours_and_bad_parameters_refuse_to_load() {
    let root = std::env::temp_dir().join(format!("psx_sim_bad_{}", std::process::id()));
    let (project, mut scene, [player, ..]) = build(&root);
    scene
        .get_mut(player)
        .unwrap()
        .behaviors
        .push(BehaviorComponent::new("nope.missing"));
    scene.entities[0].behaviors = vec![BehaviorComponent::new("psx.player").with("speed", "x")];
    let mut sim = Simulation::new(project, Box::new(TestGame), Audio::silent());
    let err = sim
        .load_scene(scene, &root.join("scenes/main.scene.json"))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("nope.missing") && err.contains("speed"),
        "{err}"
    );
    assert_eq!(sim.entity_count(), 0);
    std::fs::remove_dir_all(&root).unwrap();
}

/// Plays `bend` once on its own entity at tick 3, with a short fade.
struct Waver;
impl Behavior for Waver {
    fn fixed_update(&mut self, ctx: &mut Ctx, me: Entity) {
        if ctx.tick() == 3 {
            assert!(!ctx.play_animation(me, "nope", 0.1, false));
            let ok = ctx.play_animation(me, "bend", 0.1, false);
            ctx.state_mut()
                .insert("played".into(), serde_json::json!(ok));
        }
    }
}

struct AnimGame;
impl Game for AnimGame {
    fn title(&self) -> String {
        "Anim".into()
    }
    fn register(&self, r: &mut Registry) {
        r.register(BehaviorDescriptor {
            kind: "test.waver",
            description: "waves",
            fields: vec![],
            create: |_| Ok(Box::new(Waver)),
        });
    }
}

#[test]
fn animated_models_play_crossfade_and_report_finished_clips() {
    use copperframe_assets::fixtures::Fixture;
    use copperframe_scene::{AnimatorComponent, LightComponent, ShadowComponent};

    let root = std::env::temp_dir().join(format!("psx_sim_anim_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let project = Project::create(&root, "Anim").unwrap();
    let file = root.join("assets/arm.glb");
    std::fs::write(&file, Fixture::skinned_arm().to_glb()).unwrap();
    let arm = AssetDatabase::register(&project, &file).unwrap().id;

    let mut scene = Scene::new("Arm");
    let mut actor = SceneEntity::new("Arm");
    actor.mesh = Some(MeshComponent {
        source: MeshSource::Model { asset: arm },
        material: Default::default(),
    });
    let mut idle = AnimatorComponent::new("lift");
    idle.autoplay = false;
    actor.animator = Some(idle);
    actor.shadow = Some(ShadowComponent::default());
    actor.behaviors = vec![BehaviorComponent::new("test.waver")];
    // A clip the model does not have is a load warning, not an error.
    let mut other = actor.clone();
    other.id = EntityId::new();
    other.name = "Other".into();
    other.behaviors.clear();
    other.animator = Some(AnimatorComponent::new("missing"));
    let mut lamp = SceneEntity::new("Lamp");
    lamp.transform = Transform::from_translation(Vec3::new(0.0, 2.0, 1.0));
    lamp.light = Some(LightComponent::default());
    scene.entities = vec![actor, other, lamp];
    assert!(scene.problems().is_empty(), "{:?}", scene.problems());

    let mut sim = Simulation::new(project, Box::new(AnimGame), Audio::silent());
    sim.load_scene(scene, &root.join("scenes/main.scene.json"))
        .unwrap();
    let warnings = sim.take_warnings();
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("missing") && w.contains("bend, lift")),
        "{warnings:?}"
    );
    assert_eq!(sim.lights(1.0).len(), 1);
    assert_eq!(sim.shadows(1.0).len(), 2);

    let palette = |sim: &Simulation, name: &str| {
        sim.draw_list()
            .into_iter()
            .find(|d| {
                sim.find(d.id).is_some_and(|e| {
                    sim.world()
                        .get::<&copperframe_game::sim::Name>(e)
                        .unwrap()
                        .0
                        == name
                })
            })
            .and_then(|d| d.joints)
            .unwrap()
    };
    let rest = palette(&sim, "Arm");
    run(&mut sim, 3, &[], Vec2::ZERO);
    // Held on `lift`'s first frame (autoplay off): still the rest pose.
    assert_eq!(palette(&sim, "Arm"), rest);
    run(&mut sim, 80, &[], Vec2::ZERO);
    assert_eq!(sim.state()["played"], serde_json::json!(true));
    assert_ne!(palette(&sim, "Arm"), rest);
    let finished: Vec<_> = sim
        .take_events()
        .into_iter()
        .filter_map(|e| match e.event {
            GameEvent::AnimationFinished { entity, clip } => Some((entity, clip)),
            _ => None,
        })
        .collect();
    assert_eq!(finished, vec![("Arm".to_owned(), "bend".to_owned())]);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn repeated_restarts_do_not_accumulate_entities_bodies_or_emitters() {
    let root = std::env::temp_dir().join(format!("psx_sim_restart_{}", std::process::id()));
    let (project, scene, _) = build(&root);
    let mut sim = Simulation::new(project, Box::new(TestGame), Audio::silent());
    sim.load_scene(scene, &root.join("scenes/main.scene.json"))
        .unwrap();
    run(&mut sim, 30, &["move_forward"], Vec2::ZERO);
    let first = (
        sim.entity_count(),
        sim.body_count(),
        sim.emitter_count(),
        sim.cached_assets(),
    );
    for _ in 0..50 {
        sim.restart(false).unwrap();
        run(&mut sim, 30, &["move_forward"], Vec2::ZERO);
        let now = (
            sim.entity_count(),
            sim.body_count(),
            sim.emitter_count(),
            sim.cached_assets(),
        );
        assert_eq!(now, first);
        assert!(sim.take_warnings().is_empty());
        sim.take_events();
    }
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rigidbodies_fall_collide_and_follow_project_gravity() {
    let root = std::env::temp_dir().join(format!("psx_sim_phys_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mut project = Project::create(&root, "Phys").unwrap();
    // Moon gravity from the project settings.
    project.file.physics.gravity = Vec3::new(0.0, -1.62, 0.0);
    project.save().unwrap();
    let mut scene = Scene::new("Drop");
    let floor = boxed(
        "Floor",
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(10.0, 1.0, 10.0),
        BodyKind::Static,
    );
    let mut ball = boxed(
        "Ball",
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::ONE,
        BodyKind::Dynamic,
    );
    ball.rigidbody = Some(RigidbodyComponent {
        mass: 3.0,
        ..RigidbodyComponent::dynamic()
    });
    ball.behaviors = vec![BehaviorComponent::new("test.bouncer")];
    let ball_id = ball.id;
    scene.entities = vec![floor, ball];
    let path = root.join("scenes/drop.scene.json");
    copperframe_scene::save_scene(&scene, &path).unwrap();

    let project = Project::open(&root).unwrap();
    let mut sim = Simulation::new(project, Box::new(TestGame), Audio::silent());
    sim.load_scene_file(&path).unwrap();
    assert!(sim.take_warnings().is_empty());
    let ball = sim.find(ball_id).unwrap();
    let y = |sim: &Simulation| {
        sim.world()
            .get::<&copperframe_game::sim::Local>(ball)
            .unwrap()
            .0
            .translation
            .y
    };
    // Under 1.62 m/s² it takes ~1.1 s (66 ticks) to fall the 1.5 m.
    run(&mut sim, 40, &[], Vec2::ZERO);
    assert!(y(&sim) > 1.0, "still falling slowly: {}", y(&sim));
    let mut landed_at = None;
    for t in 0..120 {
        run(&mut sim, 1, &[], Vec2::ZERO);
        if sim.take_events().iter().any(|e| {
            matches!(&e.event, GameEvent::Custom { name, detail } if name == "landed" && detail == "Floor")
        }) {
            landed_at = Some(t);
            break;
        }
    }
    assert!(landed_at.is_some(), "on_collision reported the landing");
    // The kick (6 m/s up) lifts it well above the floor.
    let mut peak = 0.0f32;
    for _ in 0..120 {
        run(&mut sim, 1, &[], Vec2::ZERO);
        peak = peak.max(y(&sim));
    }
    assert!(peak > 3.0, "kicked up by the impulse: {peak}");
    std::fs::remove_dir_all(&root).unwrap();
}

/// A seated scene: view A looks at a monitor (an interactable that
/// activates view B); a player stands behind and must not move while a
/// view is active.
#[test]
fn free_cursor_clicks_interactables_and_switches_fixed_views() {
    let root = std::env::temp_dir().join(format!("psx_sim_views_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let project = Project::create(&root, "Views").unwrap();
    let mut scene = Scene::new("Desk");
    let floor = boxed(
        "Floor",
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(20.0, 1.0, 20.0),
        BodyKind::Static,
    );
    let mut view_a = SceneEntity::new("View A");
    view_a.transform = Transform::from_translation(Vec3::new(0.0, 1.0, 0.0));
    view_a.behaviors = vec![BehaviorComponent::new("psx.view")];
    let mut view_b = SceneEntity::new("View B");
    view_b.transform = Transform::from_translation(Vec3::new(5.0, 1.0, 0.0));
    view_b.behaviors = vec![
        BehaviorComponent::new("psx.view")
            .with("active", false)
            .with("free_cursor", false),
    ];
    let mut monitor = boxed(
        "Monitor",
        Vec3::new(0.0, 1.0, -3.0),
        Vec3::new(1.0, 1.0, 0.2),
        BodyKind::Static,
    );
    monitor.behaviors = vec![
        BehaviorComponent::new("psx.interactable")
            .with("prompt", "Look at the map")
            .with("target", view_b.id.to_string())
            .with("event", "monitor_used"),
    ];
    let mut player = SceneEntity::new("Player");
    player.transform = Transform::from_translation(Vec3::new(0.0, 0.0, 5.0));
    player.behaviors = vec![BehaviorComponent::new("psx.player")];
    let ids = [view_a.id, view_b.id, monitor.id, player.id];
    scene.entities = vec![floor, view_a, view_b, monitor, player];
    let path = project.startup_scene_path();
    copperframe_scene::save_scene(&scene, &path).unwrap();

    let mut sim = Simulation::new(project, Box::new(TestGame), Audio::silent());
    sim.load_scene_file(&path).unwrap();
    let [a, b, monitor, player] = ids.map(|id| sim.find(id).unwrap());
    let centre = |held: &[&str], pressed: &[&str], at: Vec2| {
        ActionState::scripted(held, pressed, Vec2::ZERO).with_pointer(Some(at), 4.0 / 3.0)
    };
    let player_z = |sim: &Simulation| {
        sim.world()
            .get::<&copperframe_game::sim::Local>(player)
            .unwrap()
            .0
            .translation
            .z
    };
    let start_z = player_z(&sim);

    // View A starts active with a free cursor and owns the camera.
    for _ in 0..30 {
        sim.tick(&centre(&[names::MOVE_FORWARD], &[], Vec2::ZERO));
    }
    assert_eq!(sim.active_view(), Some(a));
    assert!(sim.cursor_free());
    assert!((player_z(&sim) - start_z).abs() < 1e-4, "the player walked");
    let cam = sim.camera(1.0);
    assert!((cam.position - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-4);

    // Pointing at the monitor hovers it; pointing at the corner does not.
    assert_eq!(sim.hovered(), Some(monitor));
    assert_eq!(sim.hud().prompt.as_deref(), Some("Look at the map"));
    sim.tick(&centre(&[], &[], Vec2::new(0.95, 0.95)));
    assert_eq!(sim.hovered(), None);
    assert_eq!(sim.hud().prompt, None);
    // The cursor outside the view points at nothing either.
    sim.tick(&ActionState::default());
    assert_eq!(sim.hovered(), None);

    // A click (the interact action) uses it: event, then view B is active
    // with a captured cursor.
    sim.tick(&centre(&[], &[names::INTERACT], Vec2::ZERO));
    sim.tick(&centre(&[], &[], Vec2::ZERO));
    sim.tick(&centre(&[], &[], Vec2::ZERO));
    assert!(sim.take_events().iter().any(|t| matches!(
        &t.event,
        GameEvent::Custom { name, detail } if name == "monitor_used" && detail == "Monitor"
    )));
    assert_eq!(sim.active_view(), Some(b));
    assert!(!sim.cursor_free());
    assert!((sim.camera(1.0).position - Vec3::new(5.0, 1.0, 0.0)).length() < 1e-4);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn pointer_rays_go_through_the_cursor() {
    use copperframe_game::sim::pointer_ray;
    let cam = copperframe_game::CameraState {
        position: Vec3::new(1.0, 2.0, 3.0),
        yaw: 0.0,
        pitch: 0.0,
        fov_deg: 90.0,
    };
    let (o, d) = pointer_ray(&cam, Vec2::ZERO, 1.0);
    assert_eq!(o, cam.position);
    assert!((d - Vec3::NEG_Z).length() < 1e-6);
    // fov 90 on a square view: the top-right corner is 45 degrees off
    // both axes.
    let (_, d) = pointer_ray(&cam, Vec2::ONE, 1.0);
    assert!((d - Vec3::new(1.0, 1.0, -1.0).normalize()).length() < 1e-5);
    // Turned left by 90 degrees, straight ahead is -X.
    let left = copperframe_game::CameraState {
        yaw: std::f32::consts::FRAC_PI_2,
        ..cam
    };
    let (_, d) = pointer_ray(&left, Vec2::ZERO, 1.0);
    assert!((d - Vec3::NEG_X).length() < 1e-5);
}

/// Clicking a `psx.dialogue` opens the box; the interact action finishes
/// each line, then moves on; the player waits; events mark each line.
#[test]
fn dialogue_types_out_advances_and_blocks_interaction() {
    let root = std::env::temp_dir().join(format!("psx_sim_talk_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let project = Project::create(&root, "Talk").unwrap();
    let mut scene = Scene::new("Radio");
    let mut view = SceneEntity::new("View");
    view.transform = Transform::from_translation(Vec3::new(0.0, 1.0, 0.0));
    view.behaviors = vec![BehaviorComponent::new("psx.view")];
    let mut radio = boxed(
        "Radio",
        Vec3::new(0.0, 1.0, -2.0),
        Vec3::new(0.6, 0.4, 0.3),
        BodyKind::Static,
    );
    radio.behaviors = vec![
        BehaviorComponent::new("psx.dialogue")
            .with("speaker", "Radio")
            .with("lines", "Can you hear me?|Stay put.")
            .with("event", "radio_used")
            .with("once", true),
    ];
    scene.entities = vec![view, radio];
    let path = project.startup_scene_path();
    copperframe_scene::save_scene(&scene, &path).unwrap();
    let mut sim = Simulation::new(project, Box::new(TestGame), Audio::silent());
    sim.load_scene_file(&path).unwrap();
    let at = |pressed: &[&str]| {
        ActionState::scripted(&[], pressed, Vec2::ZERO).with_pointer(Some(Vec2::ZERO), 4.0 / 3.0)
    };
    for _ in 0..3 {
        sim.tick(&at(&[]));
    }
    assert_eq!(sim.hud().prompt.as_deref(), Some("Talk"));
    sim.tick(&at(&[names::INTERACT]));
    sim.tick(&at(&[]));
    let d = sim.hud().dialogue.clone().expect("dialogue box");
    assert_eq!(
        (d.speaker.as_str(), d.text.as_str()),
        ("Radio", "Can you hear me?")
    );
    assert!(d.more && !d.complete());
    // Nothing is interactive while it shows.
    assert_eq!(sim.hud().prompt, None);
    assert_eq!(sim.hovered(), None);
    // First press completes the line, second shows the next.
    sim.tick(&at(&[names::INTERACT]));
    assert!(sim.hud().dialogue.as_ref().unwrap().complete());
    sim.tick(&at(&[names::INTERACT]));
    assert_eq!(sim.hud().dialogue.as_ref().unwrap().text, "Stay put.");
    // At 40 characters per second, 9 characters take under a second.
    for _ in 0..60 {
        sim.tick(&at(&[]));
    }
    assert!(sim.hud().dialogue.as_ref().unwrap().complete());
    sim.tick(&at(&[names::INTERACT]));
    assert!(sim.hud().dialogue.is_none());
    // `once`: no prompt any more.
    sim.tick(&at(&[]));
    assert_eq!(sim.hud().prompt, None);
    let events = sim.take_events();
    let has = |want: &GameEvent| events.iter().any(|t| &t.event == want);
    assert!(has(&GameEvent::Custom {
        name: "radio_used".into(),
        detail: "Radio".into()
    }));
    assert!(has(&GameEvent::Dialogue {
        speaker: "Radio".into(),
        text: "Can you hear me?".into()
    }));
    assert!(has(&GameEvent::Dialogue {
        speaker: "Radio".into(),
        text: "Stay put.".into()
    }));
    assert!(has(&GameEvent::DialogueFinished));
    std::fs::remove_dir_all(&root).unwrap();
}
