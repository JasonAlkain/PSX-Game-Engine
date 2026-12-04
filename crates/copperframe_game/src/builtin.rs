//! Behaviours provided by the engine (`psx.*`), reusable by any game.

use copperframe_core::EntityId;
use glam::{Vec2, Vec3};

use crate::actions::names;
use crate::api::{Behavior, BehaviorDescriptor, Entity, FieldDescriptor, Params, Registry};
use crate::sim::{CameraState, Ctx};

pub const PLAYER: &str = "psx.player";
pub const CAMERA_ZONE: &str = "psx.camera_zone";
pub const SPIN: &str = "psx.spin";
pub const VIEW: &str = "psx.view";
pub const INTERACTABLE: &str = "psx.interactable";
pub const DIALOGUE: &str = "psx.dialogue";

/// Messages `psx.view` understands.
pub const MSG_ACTIVATE: &str = "activate";
pub const MSG_DEACTIVATE: &str = "deactivate";

pub fn register(r: &mut Registry) {
    r.register_in(
        "Engine/Player",
        BehaviorDescriptor {
        kind: PLAYER,
        description: "First-person player: walks with a character capsule (move/run/jump actions), \
                      looks with the mouse, owns the camera and aims interactions. The entity's \
                      position is the player's feet; its yaw is the starting view direction.",
        fields: vec![
            FieldDescriptor::number("speed", 2.5, "walking speed (m/s)"),
            FieldDescriptor::number("run_speed", 4.5, "speed while holding run (m/s)"),
            FieldDescriptor::number(
                "jump_speed",
                0.0,
                "jump take-off speed (m/s); 0 disables jumping",
            ),
            FieldDescriptor::number("eye_height", 1.6, "camera height above the feet (m)"),
            FieldDescriptor::number("radius", 0.3, "capsule radius (m)"),
            FieldDescriptor::number("height", 1.75, "capsule height (m)"),
            FieldDescriptor::number("reach", 2.0, "interaction distance (m)"),
            FieldDescriptor::number("fov", 60.0, "vertical field of view (degrees)"),
        ],
        create: Player::create,
    });
    r.register_in(
        "Engine/Camera",
        BehaviorDescriptor {
        kind: CAMERA_ZONE,
        description: "Fixed camera: while the player is inside this entity's sensor collider, the \
                      view comes from the `camera` entity (looking along its -Z).",
        fields: vec![FieldDescriptor::entity(
            "camera",
            "entity whose transform is the camera; empty = this entity",
        )],
        create: CameraZone::create,
    });
    r.register_in(
        "Engine/Camera",
        BehaviorDescriptor {
            kind: VIEW,
            description: "Fixed view for seated or point-and-click scenes: while active, the camera \
                          sits at this entity looking along its -Z, the player (if any) stands \
                          still, and (with free_cursor) the mouse cursor is shown so a click \
                          interacts with what it points at. Activate a view with the message \
                          \"activate\" (for example from a psx.interactable) or its input action; \
                          \"deactivate\" returns to the player.",
            fields: vec![
                FieldDescriptor::bool("active", true, "the active view when the scene starts"),
                FieldDescriptor::bool(
                    "free_cursor",
                    true,
                    "show the mouse cursor and interact with what it points at; off = mouse look \
                     with a crosshair",
                ),
                FieldDescriptor::number(
                    "look_yaw",
                    0.0,
                    "how far the view may turn left and right (degrees); with a free cursor it \
                     follows the cursor towards the screen edges",
                ),
                FieldDescriptor::number(
                    "look_pitch",
                    0.0,
                    "how far the view may tilt up and down (degrees)",
                ),
                FieldDescriptor::number("fov", 60.0, "vertical field of view (degrees)"),
                FieldDescriptor::number("reach", 10.0, "how far away things can be used (m)"),
                FieldDescriptor::text(
                    "action",
                    "",
                    "input action that switches to this view (add it on the Input page); empty = \
                     none",
                ),
            ],
            create: View::create,
        },
    );
    r.register_in(
        "Engine/Interaction",
        BehaviorDescriptor {
            kind: INTERACTABLE,
            description: "Makes this entity usable (it needs a collider): aiming at it, or \
                          pointing at it with a free cursor, shows the prompt, and using it shows \
                          text, sends a message to another entity and/or logs an event.",
            fields: vec![
                FieldDescriptor::text("prompt", "Use", "shown while aiming or pointing at it"),
                FieldDescriptor::text("text", "", "shown on screen when used; empty = nothing"),
                FieldDescriptor::number("text_seconds", 3.0, "how long the text stays (s)"),
                FieldDescriptor::entity("target", "entity that receives the message"),
                FieldDescriptor::text(
                    "message",
                    MSG_ACTIVATE,
                    "message sent to the target (\"activate\" switches to a psx.view)",
                ),
                FieldDescriptor::text(
                    "event",
                    "",
                    "game event logged when used (headless tests can expect it); empty = none",
                ),
                FieldDescriptor::bool("once", false, "can only be used once"),
            ],
            create: Interactable::create,
        },
    );
    r.register_in(
        "Engine/Interaction",
        BehaviorDescriptor {
            kind: DIALOGUE,
            description: "Talks when used (it needs a collider): aiming or pointing at it shows \
                          the prompt, and using it opens a dialogue box with `lines` (separate \
                          lines with |). The interact action advances; the player waits until \
                          the last line closes.",
            fields: vec![
                FieldDescriptor::text("prompt", "Talk", "shown while aiming or pointing at it"),
                FieldDescriptor::text("speaker", "", "name shown above the text; empty = none"),
                FieldDescriptor::text(
                    "lines",
                    "Hello.|Goodbye.",
                    "what is said; | starts a new box",
                ),
                FieldDescriptor::text(
                    "event",
                    "",
                    "game event logged when the conversation starts; empty = none",
                ),
                FieldDescriptor::bool("once", false, "can only be talked to once"),
            ],
            create: Talker::create,
        },
    );
    r.register_in(
        "Engine/Motion",
        BehaviorDescriptor {
            kind: SPIN,
            description: "Rotates the entity about its local Y axis.",
            fields: vec![FieldDescriptor::number(
                "degrees_per_second",
                45.0,
                "rotation speed",
            )],
            create: |p| {
                Ok(Box::new(Spin {
                    rate: p.number("degrees_per_second").to_radians(),
                }))
            },
        },
    );
}

/// Marker component on the player entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerTag;

pub struct Player {
    speed: f32,
    run_speed: f32,
    jump_speed: f32,
    eye_height: f32,
    radius: f32,
    height: f32,
    reach: f32,
    fov: f32,
    yaw: f32,
    pitch: f32,
    vertical: f32,
    grounded: bool,
}

const GRAVITY: f32 = 9.81;

impl Player {
    fn create(p: &Params) -> Result<Box<dyn Behavior>, String> {
        let positive = |k: &str| {
            let v = p.number(k);
            if v > 0.0 && v.is_finite() {
                Ok(v)
            } else {
                Err(format!("{k} must be positive"))
            }
        };
        let radius = positive("radius")?;
        let height = positive("height")?;
        if height < radius * 2.0 {
            return Err("height must be at least twice the radius".into());
        }
        Ok(Box::new(Player {
            speed: positive("speed")?,
            run_speed: positive("run_speed")?,
            jump_speed: p.number("jump_speed").max(0.0),
            eye_height: positive("eye_height")?,
            radius,
            height,
            reach: positive("reach")?,
            fov: p.number("fov").clamp(10.0, 150.0),
            yaw: 0.0,
            pitch: 0.0,
            vertical: 0.0,
            grounded: false,
        }))
    }

    fn eye(&self, feet: Vec3) -> Vec3 {
        feet + Vec3::Y * self.eye_height
    }

    fn camera(&self, feet: Vec3) -> CameraState {
        CameraState {
            position: self.eye(feet),
            yaw: self.yaw,
            pitch: self.pitch,
            fov_deg: self.fov,
        }
    }
}

impl Behavior for Player {
    fn start(&mut self, ctx: &mut Ctx, me: Entity) {
        let world = ctx.world_matrix(me).unwrap_or_default();
        let (_, rotation, feet) = world.to_scale_rotation_translation();
        let f = rotation * Vec3::NEG_Z;
        self.yaw = (-f.x).atan2(-f.z);
        ctx.add_character(me, feet, self.radius, self.height);
        let _ = ctx.world_mut().insert_one(me, PlayerTag);
        // The player moves in world space: detach the rotation/scale from
        // its local transform so it holds just the feet position.
        if let Some(mut local) = ctx.local(me) {
            local.translation = feet;
            local.rotation = glam::Quat::IDENTITY;
            local.scale = Vec3::ONE;
            ctx.set_local(me, local);
        }
        ctx.set_camera(self.camera(feet));
    }

    fn fixed_update(&mut self, ctx: &mut Ctx, me: Entity) {
        if ctx.active_view().is_some() || ctx.dialogue_active() {
            // A fixed view owns the camera, or someone is talking; the
            // player waits where it is.
            return;
        }
        let input = ctx.input().clone();
        let look: Vec2 = input.look;
        self.yaw -= look.x.to_radians();
        self.pitch = (self.pitch + look.y.to_radians()).clamp(-1.45, 1.45);
        let forward = Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos());
        let right = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin());
        let wish = forward * input.axis(names::MOVE_BACK, names::MOVE_FORWARD)
            + right * input.axis(names::MOVE_LEFT, names::MOVE_RIGHT);
        let speed = if input.held(names::RUN) {
            self.run_speed
        } else {
            self.speed
        };
        let horizontal = wish.normalize_or_zero() * speed;
        if self.grounded {
            self.vertical = -0.5; // keep contact on slopes and steps
            if self.jump_speed > 0.0 && input.pressed(names::JUMP) {
                self.vertical = self.jump_speed;
            }
        } else {
            self.vertical = (self.vertical - GRAVITY * ctx.dt()).max(-30.0);
        }
        let desired = (horizontal + Vec3::Y * self.vertical) * ctx.dt();
        if let Some((feet, grounded)) = ctx.move_character(me, desired) {
            self.grounded = grounded;
            if grounded && self.vertical > 0.0 && desired.y <= 0.0 {
                self.vertical = 0.0;
            }
            let cam = self.camera(feet);
            ctx.set_camera(cam);
            ctx.aim(me, cam.position, cam.forward(), self.reach);
        }
    }
}

pub struct CameraZone {
    camera: Option<EntityId>,
}

impl CameraZone {
    fn create(p: &Params) -> Result<Box<dyn Behavior>, String> {
        Ok(Box::new(CameraZone {
            camera: p.entity("camera"),
        }))
    }
}

impl Behavior for CameraZone {
    fn on_trigger(&mut self, ctx: &mut Ctx, me: Entity, other: Entity, entered: bool) {
        if ctx.world().get::<&PlayerTag>(other).is_err() {
            return;
        }
        let cam = self.camera.and_then(|id| ctx.find(id)).unwrap_or(me);
        if entered {
            ctx.set_camera_override(Some(cam));
        } else if ctx.camera_override() == Some(cam) {
            ctx.set_camera_override(None);
        }
    }
}

struct Spin {
    rate: f32,
}

impl Behavior for Spin {
    fn fixed_update(&mut self, ctx: &mut Ctx, me: Entity) {
        if let Some(mut t) = ctx.local(me) {
            t.rotation =
                (glam::Quat::from_rotation_y(self.rate * ctx.dt()) * t.rotation).normalize();
            ctx.set_local(me, t);
        }
    }
}

/// Largest look angle a view accepts (degrees either way).
const MAX_VIEW_LOOK: f32 = 180.0;

pub struct View {
    start_active: bool,
    free_cursor: bool,
    look_yaw: f32,
    look_pitch: f32,
    fov: f32,
    reach: f32,
    action: String,
    /// Current look offsets from the entity's direction (radians).
    yaw: f32,
    pitch: f32,
    /// Whether this view was the active one last tick.
    was_active: bool,
}

impl View {
    fn create(p: &Params) -> Result<Box<dyn Behavior>, String> {
        let angle = |k: &str| {
            let v = p.number(k);
            if (0.0..=MAX_VIEW_LOOK).contains(&v) {
                Ok(v.to_radians())
            } else {
                Err(format!("{k} must be between 0 and {MAX_VIEW_LOOK} degrees"))
            }
        };
        let reach = p.number("reach");
        if reach <= 0.0 {
            return Err("reach must be positive".into());
        }
        Ok(Box::new(View {
            start_active: p.bool("active"),
            free_cursor: p.bool("free_cursor"),
            look_yaw: angle("look_yaw")?,
            look_pitch: angle("look_pitch")?,
            fov: p.number("fov").clamp(10.0, 150.0),
            reach,
            action: p.text("action").trim().to_owned(),
            yaw: 0.0,
            pitch: 0.0,
            was_active: false,
        }))
    }

    fn activate(&mut self, ctx: &mut Ctx, me: Entity) {
        ctx.set_active_view(Some(me));
        // A camera zone's override would hide the view.
        ctx.set_camera_override(None);
    }
}

impl Behavior for View {
    fn start(&mut self, ctx: &mut Ctx, me: Entity) {
        if self.start_active && ctx.active_view().is_none() {
            self.activate(ctx, me);
        }
    }

    fn fixed_update(&mut self, ctx: &mut Ctx, me: Entity) {
        if !self.action.is_empty()
            && ctx.input().pressed(&self.action)
            && ctx.active_view() != Some(me)
        {
            self.activate(ctx, me);
        }
        let active = ctx.active_view() == Some(me);
        if !active {
            if self.was_active && ctx.active_view().is_none() {
                // Deactivated back to the player: mouse look again.
                ctx.set_cursor_free(false);
            }
            self.was_active = false;
            return;
        }
        if !self.was_active {
            // Newly active: start looking straight ahead.
            self.yaw = 0.0;
            self.pitch = 0.0;
            ctx.set_cursor_free(self.free_cursor);
            self.was_active = true;
        }
        let input = ctx.input().clone();
        if ctx.cursor_free() {
            // Turn towards the cursor near the screen edges, smoothly.
            if let Some(p) = input.pointer {
                let target_yaw = -p.x.clamp(-1.0, 1.0) * self.look_yaw;
                let target_pitch = p.y.clamp(-1.0, 1.0) * self.look_pitch;
                let k = (8.0 * ctx.dt()).min(1.0);
                self.yaw += (target_yaw - self.yaw) * k;
                self.pitch += (target_pitch - self.pitch) * k;
            }
        } else {
            self.yaw = (self.yaw - input.look.x.to_radians()).clamp(-self.look_yaw, self.look_yaw);
            self.pitch =
                (self.pitch + input.look.y.to_radians()).clamp(-self.look_pitch, self.look_pitch);
        }
        let Some(world) = ctx.world_matrix(me) else {
            return;
        };
        let base = CameraState::from_matrix(world, self.fov);
        let cam = CameraState {
            yaw: base.yaw + self.yaw,
            pitch: (base.pitch + self.pitch).clamp(-1.55, 1.55),
            ..base
        };
        ctx.set_camera(cam);
        ctx.aim(me, cam.position, cam.forward(), self.reach);
    }

    fn on_message(&mut self, ctx: &mut Ctx, me: Entity, message: &str, _from: Option<Entity>) {
        match message {
            MSG_ACTIVATE => self.activate(ctx, me),
            MSG_DEACTIVATE if ctx.active_view() == Some(me) => {
                ctx.set_active_view(None);
                ctx.set_cursor_free(false);
                self.was_active = false;
            }
            _ => {}
        }
    }

    fn on_destroy(&mut self, ctx: &mut Ctx, me: Entity) {
        if ctx.active_view() == Some(me) {
            ctx.set_active_view(None);
            ctx.set_cursor_free(false);
        }
    }
}

pub struct Interactable {
    prompt: String,
    text: String,
    text_seconds: f32,
    target: Option<EntityId>,
    message: String,
    event: String,
    once: bool,
    used: bool,
}

impl Interactable {
    fn create(p: &Params) -> Result<Box<dyn Behavior>, String> {
        let prompt = p.text("prompt").trim().to_owned();
        if prompt.is_empty() {
            return Err("prompt must not be empty (it is what makes the entity usable)".into());
        }
        Ok(Box::new(Interactable {
            prompt,
            text: p.text("text").to_owned(),
            text_seconds: p.number("text_seconds").max(0.1),
            target: p.entity("target"),
            message: p.text("message").trim().to_owned(),
            event: p.text("event").trim().to_owned(),
            once: p.bool("once"),
            used: false,
        }))
    }
}

impl Behavior for Interactable {
    fn interaction_prompt(&self) -> Option<String> {
        (!(self.once && self.used)).then(|| self.prompt.clone())
    }

    fn on_interact(&mut self, ctx: &mut Ctx, me: Entity, _by: Entity) {
        if self.once && self.used {
            return;
        }
        self.used = true;
        if !self.text.is_empty() {
            ctx.show_message(self.text.clone(), self.text_seconds);
        }
        if !self.message.is_empty()
            && let Some(target) = self.target.and_then(|id| ctx.find(id))
        {
            ctx.send(target, Some(me), self.message.clone());
        }
        if !self.event.is_empty() {
            let detail = ctx.name(me);
            ctx.log(crate::api::GameEvent::Custom {
                name: self.event.clone(),
                detail,
            });
        }
    }
}

pub struct Talker {
    prompt: String,
    speaker: String,
    lines: Vec<String>,
    event: String,
    once: bool,
    used: bool,
}

impl Talker {
    fn create(p: &Params) -> Result<Box<dyn Behavior>, String> {
        let prompt = p.text("prompt").trim().to_owned();
        if prompt.is_empty() {
            return Err("prompt must not be empty (it is what makes the entity usable)".into());
        }
        let lines: Vec<String> = p
            .text("lines")
            .split('|')
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            return Err("lines must hold at least one line".into());
        }
        Ok(Box::new(Talker {
            prompt,
            speaker: p.text("speaker").trim().to_owned(),
            lines,
            event: p.text("event").trim().to_owned(),
            once: p.bool("once"),
            used: false,
        }))
    }
}

impl Behavior for Talker {
    fn interaction_prompt(&self) -> Option<String> {
        (!(self.once && self.used)).then(|| self.prompt.clone())
    }

    fn on_interact(&mut self, ctx: &mut Ctx, me: Entity, _by: Entity) {
        if (self.once && self.used) || ctx.dialogue_active() {
            return;
        }
        self.used = true;
        if !self.event.is_empty() {
            let detail = ctx.name(me);
            ctx.log(crate::api::GameEvent::Custom {
                name: self.event.clone(),
                detail,
            });
        }
        for line in &self.lines {
            ctx.say(self.speaker.clone(), line.clone());
        }
    }
}
