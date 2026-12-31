use crate::edge::{self, Style, SWING_ANCHOR};
use crate::render::{
    BirdPose, FoodAppearance, PetKind, RenderParams, CANVAS_SIZE, FOOD_FOOT_Y, FOOD_SIZE, FOOT_Y, PRIMATE_VARIANTS,
    BAMBOO_CHEW_DURATION, BANANA_RELEASE_X, BANANA_RELEASE_Y, BANANA_WINDUP,
    GOAT_SPARRING_IMPACT, LEDGE_HANG_DEPTH, SIDE_CLIMB_REACH, NECK_DISPLAY_DURATION,
};
use crate::win32::{
    adjacent_work_area, climb_path_clear, find_ledge_targets, find_perch_targets, get_virtual_screen, get_visual_rect, get_work_area, work_area_at,
    pick_perch_x, pick_unoccluded_x, PerchTarget,
    validate_hanging_ledge, validate_perch, GetTickCount64, HWND, RECT,
};

pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new_with_salt(salt: u64) -> Self {
        let mut seed = unsafe { GetTickCount64() }
            ^ (salt.wrapping_mul(0xBF58_476D_1CE4_E5B9))
            ^ 0x9E37_79B9_7F4A_7C15;
        if seed == 0 {
            seed = 1;
        }
        let mut r = Self(seed);
        let _ = r.next_u64();
        let _ = r.next_u64();
        r
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn f32_01(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32_01()
    }

    pub(crate) fn usize_below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() as usize) % n
        }
    }

    pub(crate) fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (1..values.len()).rev() {
            values.swap(i, self.usize_below(i + 1));
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum PerchAction {
    Idle,
    Walk { dir: f32, speed: f32 },
    Hop { dir: f32, hops_left: u8, hop_phase: f32 },
    Peck,
    ChewBamboo,
    Preen,
    WingStretch,
    Sing,
    Sleep,
    Spar { start: f32, windup: f32, contact: f32, partner: HWND },
}

#[derive(Debug)]
enum State {
    DropJump(DropJump),
    Flying {
        waypoint_x: f32,
        waypoint_y: f32,
        waypoint_timer: f32,
        search_perch_timer: f32,
        cross_screen: bool,
    },
    ApproachingPerch {
        hwnd: HWND,
        monitor: usize,
        is_taskbar: bool,
        hanging: bool,
        target_x: f32,
        target_y: f32,
        offset_x: f32,
        timeout: f32,
    },
    Perched {
        hwnd: HWND,
        is_taskbar: bool,
        offset_x: f32,
        last_win_x: i32,
        last_win_y: i32,
        hidden: bool,
        action: PerchAction,
        action_time: f32,
        action_duration: f32,
        walk_phase: f32,
        look_cooldown: f32,
        perch_timer: f32,
    },
    Falling { start_y: f32, floor_y: f32, work_left: f32, work_right: f32 },
    Recovering { remaining: f32 },
    ScreenEdge { work: RECT, right: bool, action: EdgeAction },
    EdgeLeap(EdgeLeap),
    EdgeBranch { branch: edge::Branch, rest: Option<f32> },
    SilkSwing {
        hwnd: HWND,
        offset_x: f32,
        anchor_x: f32,
        anchor_y: f32,
        elapsed: f32,
        depth: f32,
    },
    Hanging {
        taskbar: bool,
        hwnd: HWND,
        offset_x: f32,
        elapsed: f32,
        duration: f32,
    },
    Cycling {
        tricycle: bool,
        left: f32,
        right: f32,
        floor_y: f32,
        elapsed: f32,
        pedal_phase: f32,
    },
    CarryingPet {
        partner: HWND,
        carrier: bool,
        start_x: f32,
        carrier_x: f32,
        floor_y: f32,
        direction: f32,
        elapsed: f32,
    },
    GroundSpar { start: f32, windup: f32, contact: f32, elapsed: f32, partner: HWND },
    ChewingBone { elapsed: f32 },
    TuggingBone {
        partner: HWND,
        start_x: f32,
        bone_x: f32,
        direction: f32,
        elapsed: f32,
        owns_bone: bool,
        wins: bool,
    },
    PandaStanding { elapsed: f32 },
    SkeletonDig { elapsed: f32 },
    GroundForage { elapsed: f32 },
    Grounded {
        search_delay: f32,
        walk_phase: f32,
        chew_time: Option<f32>,
    },
    Climbing {
        route: ClimbRoute,
        stage: ClimbStage,
        walk_phase: f32,
    },
    Dragged,
}

#[derive(Clone, Copy, Debug)]
enum EdgeAction {
    Approach { phase: f32 },
    Climb { phase: f32, descending: bool },
    AcrossTop { phase: f32 },
    BranchRest { branch: edge::Branch, remaining: f32 },
    FlyToRope,
    Swing { elapsed: f32 },
}

#[derive(Clone, Copy, Debug)]
struct EdgeLeap {
    target: PerchTarget,
    offset_x: i32,
    start: (f32, f32),
    elapsed: f32,
    duration: f32,
}

impl EdgeLeap {
    fn point(self, landing: (f32, f32), progress: f32) -> (f32, f32) {
        (
            self.start.0 + (landing.0 - self.start.0) * progress,
            self.start.1 + (landing.1 - self.start.1) * progress
                - 4.0 * 38.0 * progress * (1.0 - progress),
        )
    }
}

#[derive(Clone, Copy, Debug)]
enum Landing {
    Window(PerchTarget),
    Branch(edge::Branch),
    Floor,
}

#[derive(Clone, Copy, Debug)]
struct DropJump {
    start: (f32, f32),
    end: (i32, i32),
    landing: Landing,
    elapsed: f32,
    duration: f32,
    lift: f32,
}

impl DropJump {
    fn point(&self, t: f32) -> (f32, f32) {
        let x = self.start.0 + (self.end.0 as f32 - self.start.0) * t;
        let y = self.start.1 + (self.end.1 as f32 - self.start.1) * t;
        (x, y - self.lift * 4.0 * t * (1.0 - t))
    }
}

const EDGE_ROPE_LENGTH: f32 = 57.0;

#[derive(Clone, Copy, Debug)]
struct ClimbRoute {
    target: PerchTarget,
    right_edge: bool,
    landing_offset: f32,
}

impl ClimbRoute {
    fn edge_x(self, rect: RECT, kind: PetKind) -> f32 {
        let inset = if matches!(kind, PetKind::Monkey | PetKind::Panda | PetKind::Goat) { -SIDE_CLIMB_REACH } else { 13 };
        if self.right_edge { (rect.right - inset) as f32 } else { (rect.left + inset) as f32 }
    }

    fn top_y(self, rect: RECT) -> f32 {
        rect.top as f32 + if self.target.hanging { LEDGE_HANG_DEPTH } else { 0.0 }
    }
}

#[derive(Clone, Copy, Debug)]
enum ClimbStage {
    Approach,
    Mount { start_y: f32, time: f32 },
    Ascend,
    Cross,
}

const MAX_EDGE_REACH: f32 = 94.0;

const SILK_DURATION: f32 = 5.2;
const MAX_SILK_DEPTH: f32 = 72.0;

fn silk_offset(elapsed: f32, depth: f32) -> (f32, f32) {
    let descent = (elapsed / 1.1).clamp(0.0, 1.0);
    let ascent = ((SILK_DURATION - elapsed) / 1.4).clamp(0.0, 1.0);
    let payout = descent.min(ascent);
    let eased = payout * payout * (3.0 - 2.0 * payout);
    let frequency = 3.5 - 1.2 * (depth / MAX_SILK_DEPTH);
    let angle = (elapsed * frequency).sin() * 0.43 * eased;
    let length = depth * eased;
    (length * angle.sin(), length * angle.cos())
}

const WORM_LIFE: f32 = 24.0;
const WORM_REVEAL_TIME: f32 = 1.2;
const CHICKEN_FORAGE_DURATION: f32 = 1.38;
const DOG_CHEW_DURATION: f32 = 5.2;
const DOG_TUG_DURATION: f32 = 2.9;

fn dog_tug_shift(elapsed: f32) -> f32 {
    let t = (elapsed - 0.58).max(0.0);
    (t * 11.0).sin() * 4.25
}
const LEDGE_THROW_FLIGHT_TIME: f32 = 0.92;

struct LedgeThrow {
    time: f32,
    origin: Option<(f32, f32)>,
    direction: f32,
}

impl LedgeThrow {
    fn position(&self) -> Option<(f32, f32)> {
        let (x, y) = self.origin?;
        let t = self.time;
        Some((x + self.direction * 185.0 * t, y - 173.0 * t + 315.0 * t * t))
    }
}

#[derive(Debug)]
struct FoodItem {
    kind: PetKind,
    crawling: bool,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    target_hwnd: Option<HWND>,
    is_taskbar: bool,
    offset_x: f32,
    floor_y: f32,
    grounded: bool,
    eat_progress: f32,
    life: f32,
}

#[derive(Clone, Copy)]
pub struct PerchClaim {
    hwnd: HWND,
    x: f32,
    kind: PetKind,
    pet_hwnd: HWND,
    sparring: bool,
    interaction_partner: Option<HWND>,
    branch: Option<edge::Branch>,
    floor_y: Option<i32>,
}

const PERCH_SPACING: f32 = 56.0;
const SPAR_DURATION: f32 = 1.8;
const ROLL_DURATION: f32 = 0.78;
const CARRY_DURATION: f32 = 3.8;
const PANDA_STAND_DURATION: f32 = 2.25;
const SKELETON_DIG_DURATION: f32 = 4.4;
fn spar_offset(time: f32, start: f32, windup: f32, contact: f32) -> f32 {
    let (from, to, begin, end) = if time < 0.55 {
        (start, windup, 0.0, 0.55)
    } else if time < GOAT_SPARRING_IMPACT {
        (windup, contact, 0.55, GOAT_SPARRING_IMPACT)
    } else {
        (contact, start, GOAT_SPARRING_IMPACT, SPAR_DURATION)
    };
    let t = ((time - begin) / (end - begin)).clamp(0.0, 1.0);
    from + (to - from) * t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy)]
struct ForestFlight {
    speed: f32,
    response: f32,
    sway: f32,
    frequency: f32,
    beat: f32,
    glide: f32,
}

fn forest_flight(kind: PetKind) -> Option<ForestFlight> {
    // Speed and lateral velocity in px/s, angular rates in rad/s.
    let (speed, response, sway, frequency, beat, glide) = match kind {
        PetKind::Bird => (172., 3.6, 29., 4.1, 23., 0.42),
        PetKind::Owl => (148., 3.1, 21., 2.6, 17.5, 0.28),
        PetKind::Eagle => (208., 2.3, 25., 2.1, 16.5, 0.36),
        PetKind::Pterodactyl => (181., 2.0, 28., 1.4, 9., 0.89),
        PetKind::Bat => (183., 5.2, 68., 5.3, 27., 0.12),
        PetKind::Butterfly => (83., 5.0, 61., 4.5, 17., 0.18),
        PetKind::Bee => (124., 7.0, 32., 6.1, 15., 0.),
        _ => return None,
    };
    Some(ForestFlight { speed, response, sway, frequency, beat, glide })
}

impl ForestFlight {
    fn motion(self, time: f32, vx: f32, vy: f32) -> (f32, f32) {
        let phase = time * self.frequency + 0.55 * (time * 1.37).sin();
        let cruise = (vx.abs() / self.speed).min(1.) * (1. + vy / 90.).clamp(0., 1.);
        let glide = self.glide * cruise * (0.5 + 0.8 * (phase * 0.76).sin()).clamp(0., 1.);
        let rate = self.beat * (1. - 0.42 * glide + 0.23 * (-vy / self.speed).clamp(0., 1.));
        (rate, 1. - glide)
    }
}

pub struct Bird {
    pub forest_scene: bool,
    wing_amplitude: f32,
    /// Bottom-center (feet) coordinate in screen pixels.
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    facing_right: bool,
    state: State,
    rng: Rng,
    primate_variant: usize,
    silk_length_ratio: f32,
    edge_style: Style,
    edge_cooldown: f32,
    edge_leap_probe: f32,
    last_title_monitor: Option<usize>,

    anim_time: f32,
    roll_elapsed: Option<f32>,
    flap_phase: f32,
    blink_timer: f32,
    blink_duration: f32,
    chirp_timer: f32,
    heart_timer: f32,
    food: Option<FoodItem>,
    ledge_throw: Option<LedgeThrow>,
    spar_cooldown: f32,
    hunt_timer: f32,
    auto_trick_timer: f32,

    pub pet_kind: PetKind,
    pub fly_only: bool,
    pub border_only: bool,
    pub palette_idx: usize,
    pub paused: bool,
    drag_grab_dx: f32,
    drag_grab_dy: f32,
    fish_seam: Option<FishSeamSwim>,
}

#[derive(Clone, Copy, Debug)]
struct FishSeamSwim {
    lane: f32,
    min_pos: f32,
    max_pos: f32,
    dir: f32,
    horizontal: bool,
}

// A planted hoof moves down four local pixels per radian of ascent.
fn goat_stride(phase: f32) -> (f32, f32) {
    let rate = 13.0 + 3.2 * (phase * 2.0).sin();
    (4.0 * rate, rate)
}

impl Bird {
    fn prefers_perch(kind: PetKind) -> bool {
        matches!(kind, PetKind::Bird | PetKind::Eagle | PetKind::Duck | PetKind::Owl)
    }

    #[cfg(test)]
    pub fn new_with_options(salt: u64, pet_kind: PetKind, fly_only: bool, palette_idx: usize) -> Self {
        Self::new_in_work_area(salt, pet_kind, fly_only, palette_idx, get_work_area())
    }

    pub fn new_in_work_area(salt: u64, pet_kind: PetKind, fly_only: bool, palette_idx: usize, work: RECT) -> Self {
        let mut rng = Rng::new_with_salt(salt);
        let start_x = rng.range(
            (work.left + 120) as f32,
            (work.right - 120).max(work.left + 220) as f32,
        );
        let start_y = rng.range(
            (work.top + 110) as f32,
            (work.top + 260).min(work.bottom - 120).max(work.top + 120) as f32,
        );
        let wp_x = rng.range(
            (work.left + 120) as f32,
            (work.right - 120).max(work.left + 200) as f32,
        );
        let wp_y = rng.range(
            (work.top + 110) as f32,
            (work.bottom - 140).max(work.top + 200) as f32,
        );
        let dir = if wp_x >= start_x { 1.0 } else { -1.0 };

        let hunt_timer = rng.range(9.0, 16.0);
        let auto_trick_timer = rng.range(14.0, 32.0);
        let flying = pet_kind.can_fly();
        Self {
            x: start_x,
            y: if matches!(pet_kind, PetKind::Fish | PetKind::Ghost | PetKind::Whale | PetKind::Dolphin) || pet_kind.is_space() { (work.bottom - 6) as f32 }
                else if flying { start_y } else { (work.bottom - 8) as f32 },
            vx: dir * rng.range(95.0, 145.0),
            vy: rng.range(-30.0, 20.0),
            facing_right: dir > 0.0,
            state: if flying { State::Flying {
                waypoint_x: wp_x,
                waypoint_y: wp_y,
                waypoint_timer: rng.range(1.6, 3.2),
                search_perch_timer: if Self::prefers_perch(pet_kind) { 0.0 } else { rng.range(0.35, 3.8) },
                cross_screen: false,
            } } else { State::Grounded { search_delay: rng.range(0.3, 2.6), walk_phase: 0.0, chew_time: None } },
            primate_variant: if pet_kind == PetKind::Monkey { rng.usize_below(PRIMATE_VARIANTS) } else { 0 },
            rng,
            silk_length_ratio: 0.0,
            edge_style: Style::Off,
            edge_cooldown: 8.0 + (salt % 6) as f32,
            edge_leap_probe: 0.0,
            last_title_monitor: None,
            anim_time: 0.0,
            roll_elapsed: None,
            flap_phase: 0.0,
            blink_timer: 2.5,
            blink_duration: 0.0,
            chirp_timer: 0.6,
            heart_timer: 0.0,
            food: None,
            ledge_throw: None,
            spar_cooldown: 0.0,
            hunt_timer,
            auto_trick_timer,
            pet_kind,
            fly_only,
            forest_scene: false,
            wing_amplitude: 1.,
            border_only: false,
            palette_idx,
            paused: false,
            drag_grab_dx: 0.0,
            drag_grab_dy: 0.0,
            fish_seam: None,
        }
    }

    pub fn set_pet_kind(&mut self, kind: PetKind) {
        let changed = self.pet_kind != kind;
        let became_flyer = !self.pet_kind.can_fly() && kind.can_fly();
        self.pet_kind = kind;
        if kind == PetKind::Monkey {
            self.primate_variant = self.rng.usize_below(PRIMATE_VARIANTS);
        }
        if changed {
            self.roll_elapsed = None;
            if let State::Perched { action, action_time, action_duration, .. } = &mut self.state {
                if matches!(action, PerchAction::Spar { .. } | PerchAction::ChewBamboo) {
                    *action = PerchAction::Idle;
                    *action_time = 0.0;
                    *action_duration = 2.0;
                }
            }
        }
        if changed {
            self.ledge_throw = None;
        }
        if changed
            && (matches!(
                self.state,
                State::ScreenEdge { .. } | State::EdgeLeap(_) | State::EdgeBranch { .. } | State::SilkSwing { .. } | State::Hanging { .. } | State::Cycling { .. }
                    | State::GroundSpar { .. } | State::CarryingPet { .. } | State::PandaStanding { .. } | State::SkeletonDig { .. } | State::GroundForage { .. } | State::ChewingBone { .. } | State::TuggingBone { .. }
                    | State::ApproachingPerch { hanging: true, .. }
            )
                || kind == PetKind::Fish
                || matches!(kind, PetKind::Whale | PetKind::Dolphin)
                || kind.is_space()
                || (!kind.can_fly() && matches!(self.state, State::Flying { .. } | State::ApproachingPerch { .. }))
                || (became_flyer && matches!(self.state, State::Grounded { .. } | State::Climbing { .. }))
                || (matches!(kind, PetKind::Spider)
                    && matches!(self.state, State::Falling { .. } | State::Recovering { .. })))
        {
            self.take_off_to_reperch();
        }
        self.chirp_timer = 1.0;
    }

    pub fn food_render_info(&self) -> Option<(FoodAppearance, i32, i32, f32)> {
        if let Some(throw) = &self.ledge_throw {
            if let Some((x, y)) = throw.position() {
                let center = FOOD_SIZE as f32 * 0.5;
                let opacity = ((LEDGE_THROW_FLIGHT_TIME - throw.time) / 0.17).clamp(0.0, 1.0);
                return Some((
                    if self.pet_kind == PetKind::Panda {
                        FoodAppearance::ThrownBamboo { angle: throw.direction * throw.time * 9.5 }
                    } else {
                        FoodAppearance::ThrownBanana { angle: throw.direction * throw.time * 9.5 }
                    },
                    (x - center).round() as i32,
                    (y - center).round() as i32,
                    opacity,
                ));
            }
        }
        let bone_x = match self.state {
            State::ChewingBone { .. } if self.food.is_none() => {
                Some(self.x + if self.facing_right { 31.0 } else { -31.0 })
            }
            State::TuggingBone { owns_bone: true, bone_x, elapsed, .. } => {
                Some(bone_x + dog_tug_shift(elapsed))
            }
            _ => None,
        };
        if let Some(x) = bone_x {
            return Some((
                FoodAppearance::Treat(PetKind::Dog),
                (x - FOOD_SIZE as f32 * 0.5).round() as i32,
                (self.y - FOOD_FOOT_Y).round() as i32,
                0.93,
            ));
        }
        let f = self.food.as_ref()?;
        let wx = (f.x - (FOOD_SIZE as f32) * 0.5).round() as i32;
        let wy = (f.y - FOOD_FOOT_Y).round() as i32;
        let scale = (1.0 - f.eat_progress * 0.82).clamp(0.18, 1.0);
        let appearance = if f.crawling {
            FoodAppearance::Worm {
                age: WORM_LIFE - f.life,
                facing_right: f.vx > 0.0,
            }
        } else {
            FoodAppearance::Treat(f.kind)
        };
        Some((appearance, wx, wy, scale))
    }

    pub fn drop_food(&mut self, self_hwnd: HWND) {
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        let work = get_work_area();

        if let State::Perched {
            hwnd,
            is_taskbar,
            action,
            action_time,
            action_duration,
            ..
        } = &mut self.state
        {
            let hwnd_val = *hwnd;
            let tb = *is_taskbar;
            if let Some(rc) = get_visual_rect(hwnd_val) {
                let safe_left = (if tb { rc.left + 85 } else { rc.left + 50 }) as f32;
                let safe_right = (if tb { rc.right - 225 } else { rc.right - 160 }) as f32;
                let mut target_x = self.x + dir * self.rng.range(48.0, 74.0);
                if target_x < safe_left || target_x > safe_right {
                    target_x = (self.x - dir * 56.0).clamp(safe_left, safe_right);
                }
                let drop_x = target_x.clamp(safe_left, safe_right);
                self.food = Some(FoodItem {
                    kind: self.pet_kind,
                    crawling: false,
                    x: drop_x,
                    y: (rc.top as f32 - 44.0).max(work.top as f32 + 24.0),
                    vx: 0.0,
                    vy: -65.0,
                    target_hwnd: Some(hwnd_val),
                    is_taskbar: tb,
                    offset_x: drop_x - rc.left as f32,
                    floor_y: rc.top as f32,
                    grounded: false,
                    eat_progress: 0.0,
                    life: 22.0,
                });
                // Wake up immediately if sleeping!
                if matches!(action, PerchAction::Sleep) {
                    *action = PerchAction::Idle;
                    *action_time = 0.0;
                    *action_duration = 1.0;
                }
                self.chirp_timer = 0.7;
                return;
            }
        }

        // Flying or other state: drop food below the pet onto nearest ledge or taskbar
        let mut floor_y = work.bottom as f32;
        let mut target_hwnd = None;
        let mut is_taskbar = true;
        let mut offset_x = 0.0;
        let drop_x = (self.x + dir * 28.0).clamp((work.left + 60) as f32, (work.right - 60) as f32);

        for t in find_perch_targets(self_hwnd) {
            if drop_x >= t.safe_left as f32
                && drop_x <= t.safe_right as f32
                && t.y as f32 >= self.y - 10.0
                && (t.y as f32) < floor_y
            {
                floor_y = t.y as f32;
                target_hwnd = Some(t.hwnd);
                is_taskbar = t.is_taskbar;
                offset_x = drop_x - t.rect.left as f32;
            }
        }

        self.food = Some(FoodItem {
            kind: self.pet_kind,
            crawling: false,
            x: drop_x,
            y: self.y - 12.0,
            vx: dir * 24.0,
            vy: -55.0,
            target_hwnd,
            is_taskbar,
            offset_x,
            floor_y,
            grounded: false,
            eat_progress: 0.0,
            life: 22.0,
        });
        self.chirp_timer = 0.7;
    }

    #[allow(dead_code)]
    pub fn set_fly_only(&mut self, fly_only: bool) {
        self.fly_only = fly_only;
        if fly_only {
            self.take_off();
        } else if let State::Flying { search_perch_timer, .. } = &mut self.state {
            *search_perch_timer = self.rng.range(0.3, 2.8);
        }
    }

    pub fn window_top_left(&self) -> (i32, i32) {
        let mut wx = (self.x - (CANVAS_SIZE as f32) * 0.5).round() as i32;
        let mut wy = (self.y - FOOT_Y).round() as i32;
        if self.pet_kind == PetKind::Fish && self.food.is_none() && self.fish_seam.is_none() && matches!(self.state, State::Flying { .. }) {
            let work = edge::work_area(self.x.round() as i32, self.y.round() as i32);
            // Shift only the transparent margin. Ease back to full canvas clearance at turns.
            let shift = |dorsal, remaining: i32| {
                let center = if dorsal { 48 } else { CANVAS_SIZE - 48 };
                let margin = center - crate::render::fish_clearance(self.palette_idx, dorsal);
                (margin as f32 * (remaining as f32 / 48.).clamp(0., 1.)).round() as i32
            };
            if self.vx == 0. && self.vy != 0. {
                let room = (wy - work.top).min(work.bottom - wy - CANVAS_SIZE);
                if wx == work.left {
                    wx -= shift(self.vy < 0., room);
                } else if wx + CANVAS_SIZE == work.right {
                    wx += shift(self.vy > 0., room);
                }
            } else {
                let room = (wx - work.left).min(work.right - wx - CANVAS_SIZE);
                if wy == work.top {
                    wy -= shift(true, room);
                } else if wy + CANVAS_SIZE == work.bottom {
                    wy += shift(false, room);
                }
            }
        }
        (wx, wy)
    }

    pub fn change_color(&mut self, palette_idx: usize) {
        self.palette_idx = palette_idx;
        self.chirp_timer = 1.0;
    }

    /// Gently poke/pet the bird (left click without dragging).
    pub fn start_roll(&mut self) {
        if self.pet_kind != PetKind::Snake && !matches!(self.state, State::Dragged) {
            self.roll_elapsed = Some(0.0);
        }
    }

    pub fn poke(&mut self) {
        if self.pet_kind == PetKind::Ghost {
            self.chirp_timer = 1.25;
            return;
        }
        if self.pet_kind == PetKind::Monkey {
            self.start_ledge_throw();
            return;
        }
        if self.pet_kind == PetKind::Panda {
            if let State::Grounded { chew_time, .. } = &mut self.state {
                *chew_time = Some(0.0);
                return;
            }
        }
        if let State::Perched {
            action,
            action_time,
            action_duration,
            ..
        } = &mut self.state
        {
            *action_time = 0.0;
            if self.pet_kind == PetKind::Panda {
                *action = PerchAction::ChewBamboo;
                *action_duration = BAMBOO_CHEW_DURATION;
                return;
            }
            if self.pet_kind.has_neck_display() {
                *action = PerchAction::WingStretch;
                *action_duration = NECK_DISPLAY_DURATION;
                return;
            }
            let pick = self.rng.usize_below(3);
            match pick {
                0 => {
                    *action = PerchAction::Sing;
                    *action_duration = self.rng.range(2.2, 3.6);
                }
                1 => {
                    *action = PerchAction::WingStretch;
                    *action_duration = self.rng.range(1.3, 2.0);
                    self.chirp_timer = 1.0;
                }
                _ => {
                    let dir = if self.facing_right { 1.0 } else { -1.0 };
                    *action = PerchAction::Hop {
                        dir,
                        hops_left: 2,
                        hop_phase: 1.0,
                    };
                    *action_duration = 4.0;
                    self.chirp_timer = 0.8;
                }
            }
        }
    }

    fn start_ledge_throw(&mut self) {
        if self.ledge_throw.is_none() {
            self.ledge_throw = Some(LedgeThrow { time: -BANANA_WINDUP, origin: None, direction: 1.0 });
        }
    }

    fn update_ledge_throw(&mut self, dt: f32) {
        let Some(throw) = &mut self.ledge_throw else {
            return;
        };
        throw.time += dt;
        if throw.time >= 0.0 && throw.origin.is_none() {
            throw.direction = if self.facing_right { 1.0 } else { -1.0 };
            throw.origin = Some((self.x + throw.direction * BANANA_RELEASE_X, self.y - BANANA_RELEASE_Y));
        }
        if throw.time >= LEDGE_THROW_FLIGHT_TIME {
            self.ledge_throw = None;
        }
    }

    pub fn start_drag(&mut self, cursor_x: i32, cursor_y: i32) {
        self.drag_grab_dx = self.x - cursor_x as f32;
        self.drag_grab_dy = self.y - cursor_y as f32;
        self.vx = 0.0;
        self.vy = 0.0;
        self.state = State::Dragged;
    }

    pub fn update_drag(&mut self, cursor_x: i32, cursor_y: i32) {
        if matches!(self.state, State::Dragged) {
            let new_x = cursor_x as f32 + self.drag_grab_dx;
            let new_y = cursor_y as f32 + self.drag_grab_dy;
            let dx = new_x - self.x;
            if dx.abs() > 1.0 {
                self.facing_right = dx > 0.0;
            }
            self.x = new_x;
            self.y = new_y;
        }
    }

    pub fn end_drag(&mut self, self_hwnd: HWND, claims: &[Option<PerchClaim>]) {
        if !matches!(self.state, State::Dragged) { return; }
        if matches!(self.pet_kind, PetKind::Fish | PetKind::Ghost | PetKind::Whale | PetKind::Dolphin) || self.border_only {
            self.fish_seam = None;
            self.take_off();
            // Whales and dolphins resume along the ocean surface after release. Choose
            // the nearer horizontal edge so their first swim carries them out of the
            // window instead of inheriting take_off's random flight waypoint.
            if matches!(self.pet_kind, PetKind::Whale | PetKind::Dolphin) {
                let work = edge::work_area(self.x.round() as i32, self.y.round() as i32);
                let left = (work.left + CANVAS_SIZE / 2 + 8) as f32;
                let right = (work.right - CANVAS_SIZE / 2 - 8).max(work.left + CANVAS_SIZE / 2 + 8) as f32;
                let dir = if self.x - left <= right - self.x { -1.0 } else { 1.0 };
                self.vx = dir * 100.0;
                self.vy = 0.0;
                self.facing_right = dir > 0.0;
            }
            return;
        }
        let cursor = ((self.x - self.drag_grab_dx).round() as i32,
                      (self.y - self.drag_grab_dy).round() as i32);
        self.jump_near(self_hwnd, claims, cursor);
    }

    fn jump_near(&mut self, hwnd: HWND, claims: &[Option<PerchClaim>], (cx, cy): (i32, i32)) {
        let work = work_area_at(cx, cy);
        let floor = work.bottom - 1;
        let left = work.left + 40;
        let right = (work.right - 40).max(left);
        let preferred = cx.clamp(left, right);
        let floor_x = (0..=right-left).flat_map(|d| [preferred-d, preferred+d])
            .find(|&x| (left..=right).contains(&x) && claims.iter().flatten().all(|c| {
                c.floor_y != Some(floor) || (c.x - x as f32).abs() >= PERCH_SPACING
            })).unwrap_or(preferred);
        let distance = |x: i32, y: i32| ((x-cx) as f32).hypot((y-cy) as f32);
        let mut best = (distance(floor_x, floor), Landing::Floor, (floor_x, floor));
        if self.edge_style != Style::Off {
            for b in edge::branches() {
                if !(work.left..work.right).contains(&b.x) || !(work.top..work.bottom).contains(&b.y)
                    || claims.iter().flatten().any(|c| c.branch == Some(b)) { continue; }
                let d = distance(b.x, b.y);
                if d < best.0 { best = (d, Landing::Branch(b), (b.x,b.y)); }
            }
        }
        // The floor already covers the taskbar, including secondary displays.
        for mut target in find_ledge_targets(hwnd, self.pet_kind.hangs_from_ledge()) {
            if target.is_taskbar || !(work.top..work.bottom).contains(&target.y) { continue; }
            target.safe_left = target.safe_left.max(left);
            target.safe_right = target.safe_right.min(right);
            if target.safe_left > target.safe_right { continue; }
            let Some(x) = pick_perch_x(hwnd, &target, cx, |x| {
                claims.iter().flatten().all(|c| c.hwnd != target.hwnd || (c.x-x as f32).abs() >= PERCH_SPACING)
            }) else { continue };
            let d = distance(x, target.y);
            if d < best.0 {
                let y = target.y + if target.hanging { LEDGE_HANG_DEPTH as i32 } else { 0 };
                best = (d, Landing::Window(target), (x,y));
            }
        }
        let (_, landing, end) = best;
        let dx = end.0 as f32 - self.x;
        let length = dx.hypot(end.1 as f32 - self.y);
        if dx.abs() > 2.0 { self.facing_right = dx > 0.0; }
        let headroom = (self.y.min(end.1 as f32) - work.top as f32 - 54.0).max(0.0);
        self.state = State::DropJump(DropJump {
            start: (self.x,self.y), end, landing, elapsed: 0.0,
            duration: (0.20 + length / 240.0).min(2.6),
            lift: (12.0 + length * 0.13).min(48.0).min(headroom),
        });
    }

    fn advance_drop(&mut self, hwnd: HWND, claims: &[Option<PerchClaim>], mut jump: DropJump, dt: f32) {
        jump.elapsed += dt;
        let t = (jump.elapsed / jump.duration).min(1.0);
        if t < 1.0 {
            (self.x,self.y) = jump.point(t);
            self.state = State::DropJump(jump);
            return;
        }
        let (x,y) = jump.end;
        let retry = |pet: &mut Self| pet.jump_near(hwnd, claims, (pet.x.round() as i32, pet.y.round() as i32));
        match jump.landing {
            Landing::Window(target) => {
                let rect = if target.hanging { validate_hanging_ledge(hwnd, target.hwnd, x) }
                    else { validate_perch(hwnd, target.hwnd, false, x) };
                if rect != Some(target.rect) || claims.iter().flatten().any(|c|
                    c.hwnd == target.hwnd && (c.x-x as f32).abs() < PERCH_SPACING) { return retry(self); }
                self.x = x as f32;
                self.y = target.y as f32;
                self.last_title_monitor = Some(target.monitor);
                let offset = (x-target.rect.left) as f32;
                if target.hanging {
                    self.start_hanging(target.hwnd, offset, false);
                } else {
                    self.state = self.make_perched_state(target.hwnd, false, offset, target.rect.left, target.y);
                }
            }
            Landing::Branch(branch) => {
                if self.edge_style == Style::Off || !edge::has_branch(branch)
                    || claims.iter().flatten().any(|c| c.branch == Some(branch)) { return retry(self); }
                self.x = x as f32;
                self.y = y as f32;
                self.facing_right = branch.faces_inward();
                self.state = State::EdgeBranch { branch, rest: Some(self.rng.range(12.0, 25.0)) };
            }
            Landing::Floor => {
                if work_area_at(x,y).bottom - 1 != y { return retry(self); }
                self.x = x as f32;
                self.y = y as f32;
                self.edge_cooldown = 3.0;
                self.state = State::Grounded { search_delay: 3.0, walk_phase: 0.0, chew_time: None };
            }
        }
        self.vx = 0.0;
        self.vy = 0.0;
        if self.fly_only && self.pet_kind.can_fly() { self.take_off(); }
    }

    fn make_perched_state(
        &mut self,
        hwnd: HWND,
        is_taskbar: bool,
        offset_x: f32,
        win_x: i32,
        win_y: i32,
    ) -> State {
        State::Perched {
            hwnd,
            is_taskbar,
            offset_x,
            last_win_x: win_x,
            last_win_y: win_y,
            hidden: false,
            action: PerchAction::Idle,
            action_time: 0.0,
            action_duration: self.rng.range(1.6, 3.0),
            walk_phase: 0.0,
            look_cooldown: self.rng.range(1.5, 3.5),
            perch_timer: if self.pet_kind.has_bat_behavior() {
                self.rng.range(55.0, 85.0)
            } else if is_taskbar {
                self.rng.range(2.0, 5.0)
            } else {
                self.rng.range(18.0, 35.0)
            },
        }
    }

    fn choose_next_perch_action(
        &mut self,
        prev: PerchAction,
        cur_x: f32,
        safe_left: f32,
        safe_right: f32,
    ) -> (PerchAction, f32) {
        if self.pet_kind.has_bat_behavior() {
            return (PerchAction::Idle, self.rng.range(2.0, 4.0));
        }
        if self.pet_kind == PetKind::Ghost {
            return match self.rng.usize_below(4) {
                0 => (PerchAction::WingStretch, 2.3),
                1 => (PerchAction::Preen, 2.2),
                2 => (PerchAction::Sing, 1.5),
                _ => (PerchAction::Idle, self.rng.range(1.8, 3.0)),
            };
        }
        let can_walk = (safe_right - safe_left) >= 60.0;
        let prefer_dir = if cur_x < safe_left + 45.0 {
            1.0
        } else if cur_x > safe_right - 45.0 {
            -1.0
        } else if self.rng.f32_01() < 0.5 {
            1.0
        } else {
            -1.0
        };

        // Weighted random selection so walking & expressive actions happen frequently
        let roll = self.rng.f32_01();
        if can_walk && roll < 0.34 {
            let speed = self.rng.range(36.0, 62.0);
            let dur = self.rng.range(2.2, 5.2);
            (PerchAction::Walk { dir: prefer_dir, speed }, dur)
        } else if can_walk && roll < 0.46 {
            let hops = (1 + self.rng.usize_below(3)) as u8;
            (
                PerchAction::Hop {
                    dir: prefer_dir,
                    hops_left: hops,
                    hop_phase: 1.0,
                },
                5.0,
            )
        } else if roll < 0.58 && self.pet_kind == PetKind::Panda {
            (PerchAction::ChewBamboo, BAMBOO_CHEW_DURATION)
        } else if roll < 0.58 {
            (PerchAction::Peck, self.rng.range(1.4, 2.5))
        } else if roll < 0.69 {
            (PerchAction::Preen, self.rng.range(2.0, 3.6))
        } else if roll < 0.85 && self.pet_kind.has_neck_display() {
            (PerchAction::WingStretch, NECK_DISPLAY_DURATION)
        } else if roll < 0.78 {
            (PerchAction::Sing, self.rng.range(2.2, 3.8))
        } else if roll < 0.85 {
            (PerchAction::WingStretch, self.rng.range(1.2, 2.0))
        } else if roll < 0.93 && !matches!(prev, PerchAction::Sleep) {
            (PerchAction::Sleep, self.rng.range(6.5, 13.0))
        } else {
            (PerchAction::Idle, self.rng.range(1.8, 4.2))
        }
    }

    pub fn take_off(&mut self) {
        self.take_off_with_delay(3.5);
    }

    pub fn set_edge_style(&mut self, style: Style) {
        if self.edge_style != style && matches!(self.state, State::ScreenEdge { .. } | State::EdgeLeap(_)) {
            self.take_off();
        }
        if style == Style::Off && matches!(self.state, State::EdgeBranch { .. }) {
            self.take_off();
        }
        self.edge_style = style;
    }

    pub fn can_clean_ground(&self) -> bool {
        !self.paused && matches!(self.state, State::Grounded { chew_time: None, .. })
    }

    pub fn start_screen_edge(&mut self, work: RECT, manual: bool) {
        if self.edge_style == Style::Off || !edge::can_use(self.pet_kind) || self.fly_only
            || matches!(self.state, State::Dragged | State::ScreenEdge { .. } | State::EdgeLeap(_) | State::EdgeBranch { .. })
            || !edge::has_work_area(work)
        {
            return;
        }
        let right = self.x > (work.left as f32 + work.right as f32) * 0.5;
        let action = if self.pet_kind.has_bat_behavior() {
            if !manual && (!matches!(self.state, State::Flying { .. })
                || self.y > (work.top + work.height() / 2) as f32)
            {
                return;
            }
            EdgeAction::FlyToRope
        } else {
            if !manual && (!matches!(self.state, State::Grounded { chew_time: None, .. })
                || (self.x - edge::screen_x(work, right, 0.0)).abs() > 155.0
                || (self.y - work.bottom as f32).abs() > 3.0)
            {
                return;
            }
            // Give a monkey that chooses to walk enough time to cross the seam.
            if !manual && self.pet_kind == PetKind::Monkey && self.facing_right == right
                && adjacent_work_area(self.x.floor() as i32, self.y as i32, right).is_some()
                && self.rng.usize_below(2) == 0
            {
                self.edge_cooldown = 4.0;
                return;
            }
            EdgeAction::Approach { phase: 0.0 }
        };
        self.roll_elapsed = None;
        self.ledge_throw = None;
        self.edge_cooldown = self.rng.range(10.0, 19.0);
        self.edge_leap_probe = self.rng.range(0.7, 1.4);
        self.state = State::ScreenEdge { work, right, action };
    }

    fn edge_climb_x(&self, work: RECT, right: bool, y: f32) -> f32 {
        let stem = edge::stem(self.edge_style, y - work.top as f32 - (FOOT_Y - 47.0));
        let grip = if self.pet_kind == PetKind::Snake {
            stem.max(5.0) + 7.0
        } else if matches!(self.edge_style, Style::Meadow | Style::Farm) {
            stem + 4.0
        } else {
            stem + SIDE_CLIMB_REACH as f32
        };
        edge::screen_x(work, right, grip)
    }

    pub fn edge_swing_line(&self) -> Option<((f32, f32), (f32, f32), Style)> {
        let State::ScreenEdge { work, right, action: EdgeAction::Swing { .. } } = self.state else {
            return None;
        };
        let anchor = (edge::screen_x(work, right, SWING_ANCHOR.0), work.top as f32 + SWING_ANCHOR.1);
        let pet_window = self.window_top_left();
        let grip = (pet_window.0 as f32 + CANVAS_SIZE as f32 * 0.5,
            pet_window.1 as f32 + FOOT_Y - LEDGE_HANG_DEPTH);
        Some((anchor, grip, self.edge_style))
    }

    pub fn hangs_under_top_vine(&self) -> bool {
        !self.pet_kind.has_bat_behavior()
            && matches!(self.state, State::ScreenEdge { action: EdgeAction::AcrossTop { .. }, .. })
    }

    fn stays_on_perch(&self) -> bool {
        !self.fly_only && Self::prefers_perch(self.pet_kind)
    }

    pub fn attached_to_hidden_edge(&self) -> bool {
        match self.state {
            State::Perched { hidden, .. } => hidden,
            State::ScreenEdge { work, .. } => !edge::has_work_area(work),
            State::EdgeBranch { branch, rest: Some(_) } => !edge::has_branch(branch),
            _ => false,
        }
    }

    fn start_edge_leap(&mut self, self_hwnd: HWND, claims: &[Option<PerchClaim>]) -> bool {
        let State::ScreenEdge { work, action, .. } = self.state else { return false };
        if !matches!(action, EdgeAction::Climb { .. } | EdgeAction::AcrossTop { .. } | EdgeAction::Swing { .. }) {
            return false;
        }
        let start = (self.x, self.y);
        let chosen = find_perch_targets(self_hwnd).into_iter()
            .filter(|target| !target.is_taskbar && (work.top..work.bottom).contains(&target.y))
            .filter_map(|target| {
                let dy = target.y as f32 - start.1;
                if !(-26.0..=140.0).contains(&dy)
                    || (dy < 0.0 && (target.rect.left as f32..=target.rect.right as f32).contains(&start.0))
                {
                    return None;
                }
                let x = pick_perch_x(self_hwnd, &target, start.0.round() as i32, |x| {
                    let dx = (x as f32 - start.0).abs();
                    (work.left + 44..work.right - 44).contains(&x)
                        && (20.0..=225.0).contains(&dx) && dx.hypot(dy) <= 245.0
                        && !claims.iter().flatten().any(|claim| {
                            claim.pet_hwnd != self_hwnd && claim.hwnd == target.hwnd
                                && (claim.x - x as f32).abs() < PERCH_SPACING
                        })
                })?;
                let distance = (x as f32 - start.0).hypot(dy);
                let leap = EdgeLeap {
                    target,
                    offset_x: x - target.rect.left,
                    start,
                    elapsed: 0.0,
                    duration: (distance / 330.0).clamp(0.38, 0.73),
                };
                let landing = (x as f32, target.y as f32);
                let path = [start, leap.point(landing, 0.33), leap.point(landing, 0.66), landing];
                path.windows(2).all(|segment| {
                    let screen_point = |(x, y): (f32, f32)| (x.round() as i32, y.round() as i32);
                    climb_path_clear(self_hwnd, target.hwnd, screen_point(segment[0]), screen_point(segment[1]))
                }).then_some((leap, x, distance))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((leap, x, _)) = chosen {
            self.facing_right = x as f32 > self.x;
            self.paused = false;
            self.roll_elapsed = None;
            self.state = State::EdgeLeap(leap);
            return true;
        }
        false
    }

    fn advance_edge_leap(&mut self, self_hwnd: HWND, mut leap: EdgeLeap, dt: f32) {
        let hwnd = leap.target.hwnd;
        let landing = get_visual_rect(hwnd).and_then(|current| {
            let x = current.left + leap.offset_x;
            let original_x = leap.target.rect.left + leap.offset_x;
            if (x - original_x).abs() > 35 || (current.top - leap.target.y).abs() > 35
                || x > current.right - 155
            {
                return None;
            }
            validate_perch(self_hwnd, hwnd, false, x).map(|rect| (x, rect))
        });
        let Some((x, rect)) = landing else {
            self.take_off();
            return;
        };
        leap.elapsed += dt;
        let progress = (leap.elapsed / leap.duration).min(1.0);
        let next = leap.point((x as f32, rect.top as f32), progress);
        if !climb_path_clear(self_hwnd, hwnd, (self.x.round() as i32, self.y.round() as i32),
            (next.0.round() as i32, next.1.round() as i32))
        {
            self.take_off();
            return;
        }
        (self.x, self.y) = next;
        if progress == 1.0 {
            self.last_title_monitor = Some(leap.target.monitor);
            self.state = self.make_perched_state(hwnd, false, (x - rect.left) as f32, rect.left, rect.top);
        } else {
            self.state = State::EdgeLeap(leap);
        }
    }

    fn advance_screen_edge(&mut self, work: RECT, right: bool, action: EdgeAction, dt: f32, claims: &[Option<PerchClaim>]) {
        if !edge::has_work_area(work) {
            self.take_off();
            return;
        }
        let floor = (work.bottom - 1) as f32;
        let anchor_x = edge::screen_x(work, right, SWING_ANCHOR.0);
        let anchor_y = work.top as f32 + SWING_ANCHOR.1;
        let action = match action {
            EdgeAction::Approach { phase } => {
                let target = self.edge_climb_x(work, right, floor);
                let dx = target - self.x;
                self.facing_right = dx > 0.0;
                self.x += dx.clamp(-170.0 * dt, 170.0 * dt);
                self.y += (floor - self.y).clamp(-220.0 * dt, 220.0 * dt);
                if self.x == target && self.y == floor {
                    self.facing_right = right != (self.pet_kind == PetKind::Snake);
                    EdgeAction::Climb { phase, descending: false }
                } else {
                    EdgeAction::Approach { phase: phase + dt * 15.0 }
                }
            }
            EdgeAction::Climb { phase, descending } => {
                let (speed, stride_rate) = if matches!(self.edge_style, Style::Meadow | Style::Farm) {
                    (58.0, 10.5)
                } else {
                    match self.pet_kind {
                        PetKind::Goat => goat_stride(phase),
                        PetKind::Rabbit => (68.0 + 42.0 * phase.sin().max(0.0), 12.0),
                        PetKind::Cat | PetKind::MonitorLizard => (109.0, 15.0),
                        PetKind::Monkey => (134.0, 13.0),
                        PetKind::Panda => (113.0, 13.0),
                        PetKind::Spider => (121.0, 21.5),
                        _ => (97.0, 13.0),
                    }
                };
                let previous_y = self.y;
                let top = (work.top + FOOT_Y as i32 + 9) as f32;
                self.y = if descending { (self.y + speed * dt).min(floor) }
                    else { (self.y - speed * dt).max(top) };
                self.x = self.edge_climb_x(work, right, self.y);
                self.facing_right = right != (self.pet_kind == PetKind::Snake);
                if descending && self.y == floor {
                    self.facing_right = !right;
                    self.state = State::Grounded { search_delay: 2.0, walk_phase: phase, chew_time: None };
                    return;
                }
                let phase = phase + dt * if descending { -stride_rate } else { stride_rate };
                if !descending && edge::rests_on_limb(self.pet_kind) {
                    let landing = edge::branches_in(work).find(|branch| {
                        branch.faces_inward() != right && (self.y..previous_y).contains(&(branch.y as f32))
                            && !claims.iter().flatten().any(|claim| claim.branch == Some(*branch))
                    });
                    if let Some(branch) = landing {
                        self.y = branch.y as f32;
                        self.x = branch.x as f32;
                        self.facing_right = !right;
                        EdgeAction::BranchRest { branch, remaining: self.rng.range(3.0, 6.0) }
                    } else {
                        EdgeAction::Climb { phase, descending: self.y == top }
                    }
                } else if !descending && self.y == top {
                    EdgeAction::AcrossTop { phase }
                } else {
                    EdgeAction::Climb { phase, descending }
                }
            }
            EdgeAction::BranchRest { branch, remaining } => {
                if remaining > dt {
                    EdgeAction::BranchRest { branch, remaining: remaining - dt }
                } else {
                    self.facing_right = right;
                    self.x = self.edge_climb_x(work, right, self.y);
                    EdgeAction::Climb { phase: 0.0, descending: true }
                }
            }
            EdgeAction::AcrossTop { phase } => {
                let bat = self.pet_kind.has_bat_behavior();
                let speed = match self.pet_kind {
                    PetKind::Monkey => 152.0,
                    PetKind::Panda => 121.0,
                    PetKind::Snake => 112.0,
                    PetKind::Spider => 132.0,
                    _ => 148.0,
                };
                let target_x = if bat { edge::screen_x(work, !right, SWING_ANCHOR.0) }
                    else { self.edge_climb_x(work, !right, (work.top + FOOT_Y as i32 + 9) as f32) };
                self.x += (target_x - self.x).clamp(-speed * dt, speed * dt);
                let grip_y = match self.pet_kind {
                    PetKind::Bat => FOOT_Y - LEDGE_HANG_DEPTH,
                    PetKind::Snake => 49.0,
                    _ => CANVAS_SIZE as f32 * 0.5 - SIDE_CLIMB_REACH as f32,
                };
                let stem_y = edge::top_stem(self.edge_style, work, self.x);
                let stem_y = if self.pet_kind == PetKind::Snake { stem_y.max(work.top as f32 + 5.0) }
                    else { stem_y };
                let target_y = stem_y + FOOT_Y - grip_y;
                self.y += (target_y - self.y).clamp(-165.0 * dt, 165.0 * dt);
                self.facing_right = if bat { !right } else { right };
                let stride_rate = if self.pet_kind == PetKind::Spider { 21.5 } else { 13.0 };
                let phase = phase + dt * stride_rate;
                if self.x == target_x {
                    if bat {
                        self.take_off_to_reperch();
                    } else {
                        self.state = State::ScreenEdge {
                            work, right: !right, action: EdgeAction::Climb { phase, descending: true },
                        };
                    }
                    return;
                }
                EdgeAction::AcrossTop { phase }
            }
            EdgeAction::FlyToRope => {
                let dx = anchor_x - self.x;
                let dy = anchor_y + EDGE_ROPE_LENGTH + LEDGE_HANG_DEPTH - self.y;
                let distance = dx.hypot(dy);
                let step = 275.0 * dt;
                self.facing_right = dx > 0.0;
                self.flap_phase += 17.0 * dt;
                if distance <= step {
                    self.x = anchor_x;
                    self.y = anchor_y + EDGE_ROPE_LENGTH + LEDGE_HANG_DEPTH;
                    EdgeAction::Swing { elapsed: 0.0 }
                } else {
                    self.x += dx * step / distance;
                    self.y += dy * step / distance;
                    action
                }
            }
            EdgeAction::Swing { elapsed } => {
                let elapsed = elapsed + dt;
                let direction = if right { -1.0 } else { 1.0 };
                let angle = direction * (0.36 * (elapsed * 3.35).sin() + 0.13)
                    * (elapsed * 3.0).min(1.0);
                let length = EDGE_ROPE_LENGTH * ((6.8 - elapsed) / 1.0).clamp(0.0, 1.0);
                self.x = anchor_x + length * angle.sin();
                self.y = anchor_y + length * angle.cos() + LEDGE_HANG_DEPTH;
                if elapsed >= 6.8 { EdgeAction::AcrossTop { phase: 0.0 } }
                else { EdgeAction::Swing { elapsed } }
            }
        };
        self.state = State::ScreenEdge { work, right, action };
    }

    pub fn start_cycling(&mut self, tricycle: bool) {
        if !matches!(self.pet_kind, PetKind::Monkey | PetKind::Panda)
            || (tricycle && self.pet_kind != PetKind::Monkey)
            || matches!(self.state, State::Dragged)
        {
            return;
        }
        if let State::Cycling { tricycle: current, .. } = &mut self.state {
            *current = tricycle;
            return;
        }
        let work = work_area_at(self.x.round() as i32, self.y.round() as i32);
        let (left, right) = ((work.left + 44) as f32, (work.right - 44) as f32);
        if right - left < 70.0 {
            return;
        }
        let floor_y = (work.bottom - 5) as f32;
        self.x = self.x.clamp(left, right);
        self.y = self.y.min(floor_y);
        self.vy = self.vy.max(0.0);
        self.ledge_throw = None;
        self.state = State::Cycling { tricycle, left, right, floor_y, elapsed: 0.0, pedal_phase: 0.0 };
    }

    fn take_off_to_reperch(&mut self) {
        let delay = self.rng.range(0.6, 2.8);
        self.take_off_with_delay(delay);
    }

    fn is_forest_raptor(&self) -> bool {
        self.forest_scene && matches!(self.pet_kind, PetKind::Owl | PetKind::Eagle)
    }

    fn start_forest_cross_flight(&mut self) -> bool {
        if !self.is_forest_raptor() || self.border_only || self.food.is_some() {
            return false;
        }
        let scr = get_virtual_screen();
        if scr.width() < 240 || scr.height() < 180 {
            return false;
        }
        let mid_x = (scr.left + scr.right) as f32 * 0.5;
        let margin_x = 90.0_f32.min(scr.width() as f32 * 0.2);
        let (target_min_x, target_max_x) = if self.x < mid_x {
            ((scr.right as f32 - margin_x - 120.0).max(mid_x + 40.0), scr.right as f32 - margin_x)
        } else {
            (scr.left as f32 + margin_x, (scr.left as f32 + margin_x + 120.0).min(mid_x - 40.0))
        };
        let wp_x = self.rng.range(target_min_x.min(target_max_x), target_min_x.max(target_max_x));
        let min_y = (scr.top + 100) as f32;
        let max_y = (scr.top + (scr.height() * 68 / 100))
            .max(scr.top + 160)
            .min(scr.bottom - 120) as f32;
        let wp_y = self.rng.range(min_y, max_y.max(min_y + 10.0));
        let speed = forest_flight(self.pet_kind).map_or(170.0, |f| f.speed);
        let dx = wp_x - self.x;
        let dy = wp_y - self.y;
        let dist = dx.hypot(dy).max(1.0);
        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
        self.vx = (dx / dist) * speed * 0.85;
        self.vy = ((dy / dist) * speed * 0.6 - 55.0).clamp(-140.0, 90.0);
        self.facing_right = dir > 0.0;
        self.chirp_timer = 0.7;
        let travel_time = (dist / speed).clamp(3.0, 12.0);
        self.state = State::Flying {
            waypoint_x: wp_x,
            waypoint_y: wp_y,
            waypoint_timer: travel_time + 1.8,
            search_perch_timer: travel_time,
            cross_screen: true,
        };
        true
    }

    fn take_off_with_delay(&mut self, search_delay: f32) {
        if !self.pet_kind.can_fly() {
            let work = work_area_at(self.x.round() as i32, self.y.round() as i32);
            if self.y >= (work.bottom - 9) as f32 {
                self.state = State::Grounded { search_delay, walk_phase: 0.0, chew_time: None };
            } else {
                self.start_fall();
                self.vx = 0.0;
            }
            return;
        }
        let work = get_work_area();
        let wp_x = self.rng.range(
            (work.left + 100) as f32,
            (work.right - 100).max(work.left + 200) as f32,
        );
        let wp_y = self.rng.range(
            (work.top + 100) as f32,
            (work.bottom - 140).max(work.top + 200) as f32,
        );
        let dir = if wp_x >= self.x { 1.0 } else { -1.0 };
        self.vx = dir * self.rng.range(115.0, 170.0);
        self.vy = -self.rng.range(80.0, 130.0);
        self.facing_right = dir > 0.0;
        self.chirp_timer = 0.85;
        self.state = State::Flying {
            waypoint_x: wp_x,
            waypoint_y: wp_y,
            waypoint_timer: self.rng.range(2.0, 4.0),
            search_perch_timer: if self.stays_on_perch() { 0.0 } else { search_delay },
            cross_screen: false,
        };
    }

    pub fn seek_nearest_perch(&mut self, self_hwnd: HWND) {
        if !self.pet_kind.can_fly() {
            self.take_off_with_delay(0.0);
            return;
        }
        if !self.approach_perch(self_hwnd, true, false, &[]) {
            self.take_off_to_reperch();
        }
    }

    pub fn schedule_perch_search(&mut self) {
        let delay = self.rng.range(0.4, 3.8);
        self.take_off_with_delay(delay);
    }

    pub fn perch_claim(&self, pet_hwnd: HWND) -> Option<PerchClaim> {
        let (hwnd, x, sparring) = match self.state {
            State::Grounded { .. } => (std::ptr::null_mut(), self.x, false),
            State::DropJump(jump) => (match jump.landing {
                Landing::Window(target) => target.hwnd,
                _ => std::ptr::null_mut(),
            }, jump.end.0 as f32, false),
            State::Perched { hwnd, action, .. } => (hwnd, self.x, matches!(action, PerchAction::Spar { .. })),
            State::GroundSpar { .. } => (std::ptr::null_mut(), self.x, true),
            State::CarryingPet { .. } | State::TuggingBone { .. } => (std::ptr::null_mut(), self.x, false),
            State::Hanging { hwnd, .. } => (hwnd, self.x, false),
            State::ApproachingPerch { hwnd, target_x, .. } => (hwnd, target_x, false),
            State::SilkSwing { hwnd, anchor_x, .. } => (hwnd, anchor_x, false),
            State::Climbing { route, .. } => (route.target.hwnd, route.target.rect.left as f32 + route.landing_offset, false),
            State::EdgeLeap(leap) => (leap.target.hwnd, (leap.target.rect.left + leap.offset_x) as f32, false),
            State::ScreenEdge { action: EdgeAction::BranchRest { branch, .. }, .. } |
            State::EdgeBranch { branch, .. } => (std::ptr::null_mut(), branch.x as f32, false),
            _ => return None,
        };
        let interaction_partner = match self.state {
            State::CarryingPet { partner, .. } | State::TuggingBone { partner, .. } => Some(partner),
            _ => None,
        };
        let floor_y = match self.state {
            State::Grounded { .. } => Some(self.y.round() as i32),
            State::DropJump(DropJump { landing: Landing::Floor, end, .. }) => Some(end.1),
            _ => None,
        };
        let branch = match self.state {
            State::DropJump(DropJump { landing: Landing::Branch(branch), .. }) => Some(branch),
            State::ScreenEdge { action: EdgeAction::BranchRest { branch, .. }, .. } |
            State::EdgeBranch { branch, .. } => Some(branch),
            _ => None,
        };
        Some(PerchClaim { hwnd, x, kind: self.pet_kind, pet_hwnd, sparring, interaction_partner, branch, floor_y })
    }

    pub fn seek_edge_branch(&mut self, claims: &[Option<PerchClaim>]) -> bool {
        if matches!(self.pet_kind, PetKind::Fish | PetKind::Whale | PetKind::Dolphin) || self.pet_kind.is_space() || self.border_only { return false; }
        if self.edge_style == Style::Off || self.fly_only || !self.pet_kind.can_fly()
            || matches!(self.state, State::Dragged | State::EdgeBranch { .. })
        {
            return false;
        }
        let Some(branch) = self.nearest_branch(claims) else { return false };
        self.state = State::EdgeBranch { branch, rest: None };
        true
    }

    fn nearest_branch(&self, claims: &[Option<PerchClaim>]) -> Option<edge::Branch> {
        edge::branches().into_iter()
            .filter(|branch| !claims.iter().flatten().any(|claim| claim.branch == Some(*branch)))
            .min_by(|a, b| {
                let distance = |branch: &edge::Branch| {
                    (branch.x as f32 - self.x).hypot(branch.y as f32 - self.y)
                };
                distance(a).total_cmp(&distance(b))
            })
    }

    pub fn try_start_bone_tug(&mut self, self_hwnd: HWND, other: &mut Self, other_hwnd: HWND) -> bool {
        if self.pet_kind != PetKind::Dog || other.pet_kind != PetKind::Dog
            || self.paused || other.paused || self.food.is_some() || other.food.is_some()
            || self.spar_cooldown > 0.0 || other.spar_cooldown > 0.0
        {
            return false;
        }
        let (owner, owner_hwnd, challenger, challenger_hwnd) = match (&self.state, &other.state) {
            (State::ChewingBone { .. }, State::Grounded { .. }) => (self, self_hwnd, other, other_hwnd),
            (State::Grounded { .. }, State::ChewingBone { .. }) => (other, other_hwnd, self, self_hwnd),
            _ => return false,
        };
        let gap = challenger.x - owner.x;
        let work = work_area_at(owner.x as i32, owner.y as i32);
        if !(52.0..=119.0).contains(&gap.abs()) || (owner.y - challenger.y).abs() > 2.0
            || challenger.x < work.left as f32 || challenger.x >= work.right as f32
            || owner.rng.usize_below(3) != 0
        {
            return false;
        }
        let direction = gap.signum();
        let bone_x = (owner.x + challenger.x) * 0.5;
        let owner_wins = owner.rng.usize_below(2) == 0;
        for (dog, partner, dir, owns_bone, wins) in [
            (owner, challenger_hwnd, direction, true, owner_wins),
            (challenger, owner_hwnd, -direction, false, !owner_wins),
        ] {
            dog.state = State::TuggingBone {
                partner, start_x: dog.x, bone_x, direction: dir, elapsed: 0.0, owns_bone, wins,
            };
            dog.facing_right = dir > 0.0;
            dog.spar_cooldown = dog.rng.range(11.0, 18.0);
        }
        true
    }

    pub fn try_start_carry(&mut self, rider_hwnd: HWND, carrier: &mut Self, carrier_hwnd: HWND) -> bool {
        if !matches!(self.pet_kind, PetKind::Monkey | PetKind::Panda) || carrier.pet_kind != self.pet_kind
            || !matches!(self.state, State::Grounded { chew_time: None, .. })
            || !matches!(carrier.state, State::Grounded { chew_time: None, .. })
            || self.paused || carrier.paused || self.food.is_some() || carrier.food.is_some()
            || self.spar_cooldown > 0.0 || carrier.spar_cooldown > 0.0
        {
            return false;
        }
        let gap = carrier.x - self.x;
        let work = work_area_at(carrier.x as i32, carrier.y as i32);
        if !(25.0..=100.0).contains(&gap.abs()) || (carrier.y - self.y).abs() > 2.0
            || self.x < work.left as f32 || self.x >= work.right as f32
        {
            return false;
        }
        let direction = if carrier.x < (work.left + work.right) as f32 * 0.5 { 1.0 } else { -1.0 };
        if (carrier.x + direction * 130.0) < (work.left + 40) as f32
            || (carrier.x + direction * 130.0) > (work.right - 40) as f32
            || self.rng.usize_below(3) != 0
        {
            return false;
        }
        let carrier_x = carrier.x;
        let floor_y = carrier.y;
        for (pet, partner, is_carrier) in [(self, carrier_hwnd, false), (carrier, rider_hwnd, true)] {
            pet.state = State::CarryingPet {
                partner,
                carrier: is_carrier,
                start_x: pet.x,
                carrier_x,
                floor_y,
                direction,
                elapsed: 0.0,
            };
            pet.ledge_throw = None;
            pet.spar_cooldown = pet.rng.range(10.0, 16.0);
            pet.facing_right = direction > 0.0;
        }
        true
    }

    pub fn try_start_spar(&mut self, self_hwnd: HWND, other: &mut Self, other_hwnd: HWND) -> bool {
        if self.pet_kind != other.pet_kind || !matches!(self.pet_kind, PetKind::Goat | PetKind::Monkey)
            || self.paused || other.paused || self.spar_cooldown > 0.0 || other.spar_cooldown > 0.0
            || self.food.is_some() || other.food.is_some()
        {
            return false;
        }
        if self.pet_kind == PetKind::Monkey
            && matches!(self.state, State::Grounded { .. })
            && matches!(other.state, State::Grounded { .. })
        {
            let gap = other.x - self.x;
            let work = work_area_at(self.x as i32, self.y as i32);
            if !(45.0..=135.0).contains(&gap.abs())
                || (self.y - other.y).abs() > 2.0
                || other.x < work.left as f32 || other.x >= work.right as f32
            {
                return false;
            }
            let midpoint = (self.x + other.x) * 0.5;
            let direction = gap.signum();
            for (pet, partner, dir) in [(self, other_hwnd, direction), (other, self_hwnd, -direction)] {
                pet.state = State::GroundSpar {
                    start: pet.x,
                    windup: (pet.x - dir * 7.0).clamp(work.left as f32, (work.right - 1) as f32),
                    contact: midpoint - dir * 22.0,
                    elapsed: 0.0,
                    partner,
                };
                pet.facing_right = dir > 0.0;
                pet.spar_cooldown = pet.rng.range(10.0, 16.0);
            }
            return true;
        }
        let State::Perched { hwnd, is_taskbar, .. } = self.state else { return false; };
        let State::Perched { hwnd: other_ledge, .. } = other.state else { return false; };
        let gap = other.x - self.x;
        if hwnd != other_ledge || !(PERCH_SPACING..=195.0).contains(&gap.abs()) {
            return false;
        }
        let Some(rect) = validate_perch(self_hwnd, hwnd, is_taskbar, self.x.round() as i32) else {
            return false;
        };
        let (safe_left, safe_right) = if is_taskbar { (80.0, rect.width() as f32 - 220.0) }
            else { (44.0, rect.width() as f32 - 155.0) };
        if safe_right - safe_left < 54.0 {
            return false;
        }
        let dir = gap.signum();
        let midpoint = (self.x + other.x) * 0.5 - rect.left as f32;
        let reach = if self.pet_kind == PetKind::Monkey { 22.0 } else { 26.5 };
        let contact = midpoint - dir * reach;
        let other_contact = midpoint + dir * reach;
        for (pet_hwnd, x, finish) in [(self_hwnd, self.x, contact), (other_hwnd, other.x, other_contact)] {
            let end = rect.left as f32 + finish;
            for probe in [(x + end) * 0.5, end] {
                if validate_perch(pet_hwnd, hwnd, is_taskbar, probe.round() as i32).is_none() {
                    return false;
                }
            }
        }
        self.start_spar(other_hwnd, rect.left, dir, contact, safe_left, safe_right);
        other.start_spar(self_hwnd, rect.left, -dir, other_contact, safe_left, safe_right);
        true
    }

    fn start_spar(&mut self, partner: HWND, window_left: i32, dir: f32, contact: f32, left: f32, right: f32) {
        if let State::Perched { action, action_time, action_duration, .. } = &mut self.state {
            let start = self.x - window_left as f32;
            let windup = (start - dir * 7.0).clamp(left, right);
            *action = PerchAction::Spar { start, windup, contact, partner };
            *action_time = 0.0;
            *action_duration = SPAR_DURATION;
            self.spar_cooldown = self.rng.range(10.0, 16.0);
            self.facing_right = dir > 0.0;
        }
    }

    fn nearest_perch(&self, self_hwnd: HWND, allow_taskbar: bool, rotate_monitors: bool) -> Option<(PerchTarget, i32)> {
        find_ledge_targets(self_hwnd, self.pet_kind.hangs_from_ledge())
            .into_iter()
            .filter(|target| allow_taskbar || !target.is_taskbar)
            .filter_map(|target| {
                let x = pick_unoccluded_x(self_hwnd, &target, self.x.round() as i32)?;
                Some((target, x))
            })
            .min_by(|(a, ax), (b, bx)| {
                let da = (*ax as f32 - self.x).hypot(a.y as f32 - self.y);
                let db = (*bx as f32 - self.x).hypot(b.y as f32 - self.y);
                let monitor_order = match self.last_title_monitor {
                    Some(last) if rotate_monitors => {
                        let rank = |monitor| (monitor == last, monitor <= last, monitor);
                        rank(a.monitor).cmp(&rank(b.monitor))
                    }
                    _ => std::cmp::Ordering::Equal,
                };
                a.is_taskbar.cmp(&b.is_taskbar)
                    .then(monitor_order)
                    .then_with(|| da.total_cmp(&db))
            })
    }

    fn choose_flock_perch(
        &mut self,
        self_hwnd: HWND,
        allow_taskbar: bool,
        claims: &[Option<PerchClaim>],
    ) -> Option<(PerchTarget, i32)> {
        let mut spots = Vec::new();
        // Keep at least half the flock available for other ledges.
        let window_capacity = claims.len() / 2;
        for target in find_ledge_targets(self_hwnd, self.pet_kind.hangs_from_ledge()) {
            if target.is_taskbar && !allow_taskbar {
                continue;
            }
            let local = claims.iter().flatten().filter(|claim| claim.hwnd == target.hwnd);
            let occupancy = local.clone().count();
            if self.pet_kind == PetKind::Goat && (target.is_taskbar || occupancy < window_capacity.max(2)) {
                if let Some(mate) = local.clone().find(|claim| claim.kind == PetKind::Goat && !claim.sparring) {
                    let dir = if mate.x < self.x { 1.0 } else { -1.0 };
                    let desired = (mate.x + dir * 82.0).round() as i32;
                    if let Some(x) = pick_perch_x(self_hwnd, &target, desired, |x| {
                        (PERCH_SPACING..=140.0).contains(&(mate.x - x as f32).abs())
                            && local.clone().all(|claim| (claim.x - x as f32).abs() >= PERCH_SPACING)
                    }) {
                        return Some((target, x));
                    }
                }
            }
            let preferred = self.rng.range(target.safe_left as f32, target.safe_right as f32).round() as i32;
            if let Some(x) = pick_perch_x(self_hwnd, &target, preferred, |x| {
                local.clone().all(|claim| (claim.x - x as f32).abs() >= PERCH_SPACING)
            }) {
                spots.push((target, x, occupancy));
            }
        }

        let empty_title = spots.iter().any(|(target, _, occupancy)| !target.is_taskbar && *occupancy == 0);
        let mut chosen = None;
        let mut total_weight = 0.0;
        for (target, x, occupancy) in spots {
            if empty_title && (target.is_taskbar || occupancy != 0) {
                continue;
            }
            let distance = (x as f32 - self.x).hypot(target.y as f32 - self.y);
            let monitor_weight = if Some(target.monitor) == self.last_title_monitor { 1.0 } else { 3.0 };
            let ledge_weight = if target.is_taskbar { 0.35 } else { 1.0 };
            let weight = monitor_weight * ledge_weight
                / ((1.0 + distance / 900.0) * (1.0 + occupancy as f32 * 2.0));
            total_weight += weight;
            if self.rng.f32_01() * total_weight < weight {
                chosen = Some((target, x));
            }
        }
        chosen
    }

    fn choose_climb_route(&self, self_hwnd: HWND, work: RECT, claims: &[Option<PerchClaim>]) -> Option<ClimbRoute> {
        let floor_y = (work.bottom - 1) as f32;
        let visible_work = edge::work_area(work.left + work.width() / 2, work.top + work.height() / 2);
        let capacity = (claims.len() / 2).max(1);
        let mut best = None;
        let mut best_cost = f32::INFINITY;
        for target in find_ledge_targets(self_hwnd, self.pet_kind.hangs_from_ledge()) {
            if target.is_taskbar || target.rect.bottom as f32 + MAX_EDGE_REACH < floor_y
                || target.y < work.top || target.y >= work.bottom
            {
                continue;
            }
            let local = claims.iter().flatten().filter(|claim| claim.hwnd == target.hwnd);
            let mate = self.pet_kind == PetKind::Goat
                && local.clone().any(|claim| claim.kind == PetKind::Goat);
            if local.clone().count() >= if mate { capacity.max(2) } else { capacity } {
                continue;
            }
            for right_edge in [false, true] {
                let mut route = ClimbRoute { target, right_edge, landing_offset: 0.0 };
                let edge = route.edge_x(target.rect, self.pet_kind);
                if !(visible_work.left as f32 + 22.0..=visible_work.right as f32 - 22.0).contains(&edge) {
                    continue;
                }
                let top = route.top_y(target.rect);
                let foot = floor_y.min((target.rect.bottom - 7) as f32);
                if top + 8.0 >= foot {
                    continue;
                }
                let preferred = if mate {
                    let mate_x = local.clone().find(|c| c.kind == PetKind::Goat).map_or(edge, |c| c.x);
                    if edge < mate_x { mate_x - 82.0 } else { mate_x + 82.0 }
                } else { edge };
                let Some(landing) = pick_perch_x(self_hwnd, &target, preferred.round() as i32, |x| {
                    local.clone().all(|claim| (claim.x - x as f32).abs() >= PERCH_SPACING)
                }) else {
                    continue;
                };
                let cost = (edge - self.x).abs() + (floor_y - top) * 0.48
                    + (landing as f32 - edge).abs() * 0.32 - if mate { 450.0 } else { 0.0 };
                if cost < best_cost
                    && climb_path_clear(self_hwnd, target.hwnd, (edge as i32, foot as i32), (edge as i32, top as i32))
                    && climb_path_clear(self_hwnd, target.hwnd, (edge as i32, top as i32), (landing, top as i32))
                {
                    route.landing_offset = (landing - target.rect.left) as f32;
                    best = Some(route);
                    best_cost = cost;
                }
            }
        }
        best
    }

    fn advance_climb(&mut self, self_hwnd: HWND, mut route: ClimbRoute, mut stage: ClimbStage,
        mut walk_phase: f32, dt: f32, claims: &[Option<PerchClaim>])
    {
        let target = route.target;
        let Some(rect) = get_visual_rect(target.hwnd) else {
            self.take_off_with_delay(1.0);
            return;
        };
        let (left, right) = ((rect.left + 44) as f32, (rect.right - 155) as f32);
        if right <= left || (rect.left - target.rect.left).abs() + (rect.top - target.rect.top).abs() > 95 {
            self.take_off_with_delay(1.0);
            return;
        }
        let landing = (rect.left as f32 + route.landing_offset).clamp(left, right);
        let valid = if target.hanging {
            validate_hanging_ledge(self_hwnd, target.hwnd, landing.round() as i32)
        } else {
            validate_perch(self_hwnd, target.hwnd, false, landing.round() as i32)
        };
        if valid.is_none() {
            self.take_off_with_delay(1.0);
            return;
        }
        let edge = route.edge_x(rect, self.pet_kind);
        let top = route.top_y(rect);
        let work = edge::work_area(edge.round() as i32, rect.top);
        let floor = (work.bottom - 1) as f32;
        let foot = floor.min((rect.bottom - 7) as f32);
        if top + 8.0 >= foot || floor - foot > MAX_EDGE_REACH
            || !(work.left as f32 + 22.0..=work.right as f32 - 22.0).contains(&edge)
        {
            self.take_off_with_delay(1.0);
            return;
        }
        let (climb_speed, cycle_rate) = match self.pet_kind {
            PetKind::Monkey => (126.0, 13.5),
            PetKind::Spider => (121.0, 21.5),
            PetKind::Snake => (94.0, 10.0),
            PetKind::Worm => (45.0 + 31.0 * walk_phase.cos().max(0.0), 7.5),
            PetKind::MonitorLizard => (113.0, 16.0),
            PetKind::Panda => (112.0, 12.5),
            PetKind::Rabbit => (14.0 + 132.0 * walk_phase.sin().max(0.0).powf(0.85), 8.2),
            PetKind::Goat => goat_stride(walk_phase),
            PetKind::Chicken | PetKind::Rooster | PetKind::Chick => (71.0 + 40.0 * walk_phase.cos().max(0.0), 15.0),
            PetKind::TRex => (81.0, 10.25),
            PetKind::Cat => (115.0, 15.25),
            PetKind::Fox => (106.0, 15.0),
            _ => (97.0, 13.7),
        };
        match stage {
            ClimbStage::Approach => {
                let dx = edge - self.x;
                self.facing_right = dx >= 0.0;
                self.x += dx.clamp(-94.0 * dt, 94.0 * dt);
                self.y = floor;
                walk_phase += dt * 18.0;
                if dx.abs() <= 94.0 * dt {
                    self.facing_right = !route.right_edge;
                    stage = if floor - foot > 2.0 {
                        ClimbStage::Mount { start_y: floor, time: 0.0 }
                    } else { ClimbStage::Ascend };
                }
            }
            ClimbStage::Mount { start_y, time } => {
                let time = time + dt;
                let fraction = (time / 0.38).clamp(0.0, 1.0);
                self.x = edge;
                self.y = start_y + (foot - start_y) * (1.0 - (1.0 - fraction).powi(2));
                walk_phase += dt * cycle_rate;
                stage = if fraction >= 1.0 { ClimbStage::Ascend } else { ClimbStage::Mount { start_y, time } };
            }
            ClimbStage::Ascend | ClimbStage::Cross => {
                let old_top = route.top_y(target.rect);
                let old_x = self.x + (rect.left - target.rect.left) as f32;
                let old_y = self.y + top - old_top;
                let (next_x, next_y) = if matches!(stage, ClimbStage::Ascend) {
                    (edge, (old_y - climb_speed * dt).max(top))
                } else {
                    (old_x + (landing - old_x).clamp(-94.0 * dt, 94.0 * dt), top)
                };
                if !climb_path_clear(self_hwnd, target.hwnd, (old_x as i32, old_y as i32), (next_x as i32, next_y as i32)) {
                    self.take_off_with_delay(1.0);
                    return;
                }
                self.x = next_x;
                self.y = next_y;
                walk_phase += dt * if matches!(stage, ClimbStage::Ascend) { cycle_rate } else { 18.0 };
                if matches!(stage, ClimbStage::Ascend) {
                    if next_y <= top {
                        stage = ClimbStage::Cross;
                    }
                } else if (next_x - landing).abs() < 0.1 {
                    if claims.iter().flatten().any(|claim| claim.hwnd == target.hwnd
                        && (claim.x - landing).abs() < PERCH_SPACING && !claim.sparring)
                    {
                        self.take_off_with_delay(0.7);
                        return;
                    }
                    self.last_title_monitor = Some(target.monitor);
                    if target.hanging {
                        self.y = rect.top as f32;
                        self.start_hanging(target.hwnd, landing - rect.left as f32, false);
                    } else {
                        self.state = self.make_perched_state(target.hwnd, false, landing - rect.left as f32, rect.left, rect.top);
                    }
                    return;
                }
            }
        }
        route.target.rect = rect;
        self.state = State::Climbing { route, stage, walk_phase };
    }

    fn approach_perch(
        &mut self,
        self_hwnd: HWND,
        allow_taskbar: bool,
        rotate_monitors: bool,
        claims: &[Option<PerchClaim>],
    ) -> bool {
        if matches!(self.pet_kind, PetKind::Fish | PetKind::Whale | PetKind::Dolphin) || self.border_only { return false; }
        if !self.pet_kind.can_fly() {
            self.take_off_with_delay(0.0);
            return true;
        }
        let local = self.stays_on_perch();
        let chosen = if local {
            find_ledge_targets(self_hwnd, false).into_iter()
                .filter(|target| allow_taskbar || !target.is_taskbar)
                .filter_map(|target| {
                    let x = pick_perch_x(self_hwnd, &target, self.x.round() as i32, |x| {
                        claims.iter().flatten().all(|claim| claim.hwnd != target.hwnd
                            || (claim.x - x as f32).abs() >= PERCH_SPACING)
                    })?;
                    Some((target, x))
                })
                .min_by_key(|(target, x)| (*x as f32 - self.x).hypot(target.y as f32 - self.y).to_bits())
        } else if claims.len() > 1 {
            self.choose_flock_perch(self_hwnd, allow_taskbar, claims)
        } else {
            self.nearest_perch(self_hwnd, allow_taskbar, rotate_monitors)
        };
        if local && self.edge_style != Style::Off {
            if let Some(branch) = self.nearest_branch(claims) {
                let distance = (branch.x as f32 - self.x).hypot(branch.y as f32 - self.y);
                if chosen.as_ref().is_none_or(|(target, x)| distance < (*x as f32 - self.x).hypot(target.y as f32 - self.y)) {
                    self.state = State::EdgeBranch { branch, rest: None };
                    return true;
                }
            }
        }
        if !local && (chosen.is_none() || rotate_monitors && self.rng.usize_below(4) == 0)
            && self.seek_edge_branch(claims)
        {
            return true;
        }
        let Some((target, x)) = chosen else {
            return false;
        };
        self.state = State::ApproachingPerch {
            hwnd: target.hwnd,
            monitor: target.monitor,
            is_taskbar: target.is_taskbar,
            hanging: target.hanging,
            target_x: x as f32,
            target_y: target.y as f32,
            offset_x: (x - target.rect.left) as f32,
            timeout: 8.0 + (x as f32 - self.x).hypot(target.y as f32 - self.y) / 180.0,
        };
        true
    }

    pub fn activate_perch_trick(&mut self, self_hwnd: HWND) {
        if matches!(self.state, State::ScreenEdge { .. }) {
            self.start_edge_leap(self_hwnd, &[]);
            return;
        }
        if self.pet_kind == PetKind::Panda && matches!(self.state, State::Grounded { .. }) {
            self.try_hang_from_taskbar(self_hwnd);
            return;
        }
        if matches!(self.state, State::Hanging { .. }) {
            self.paused = false;
            self.take_off_to_reperch();
            return;
        }
        let State::Perched { hwnd, offset_x, is_taskbar: false, .. } = self.state else {
            return;
        };
        self.paused = false;
        match self.pet_kind {
            PetKind::Spider => self.start_silk_swing(),
            PetKind::Ghost => {
                self.take_off_to_reperch();
                self.chirp_timer = 1.25;
            }
            kind if kind.hangs_from_ledge() => {
                let work = work_area_at(self.x.round() as i32, self.y.round() as i32);
                if self.y + LEDGE_HANG_DEPTH + 7.0 > work.bottom as f32 {
                    self.take_off_to_reperch();
                    return;
                }
                self.start_hanging(hwnd, offset_x, false);
            }
            _ => self.start_fall(),
        }
    }

    fn try_hang_from_taskbar(&mut self, self_hwnd: HWND) -> bool {
        let Some(target) = find_perch_targets(self_hwnd).into_iter().find(|target| {
            target.is_taskbar && target.rect.bottom - target.rect.top >= 38
                && (target.y as f32 - self.y).abs() <= 6.0
                && (target.safe_left as f32..=target.safe_right as f32).contains(&self.x)
        }) else {
            return false;
        };
        self.paused = false;
        self.y = target.y as f32;
        self.start_hanging(target.hwnd, self.x - target.rect.left as f32, true);
        true
    }

    fn start_hanging(&mut self, hwnd: HWND, offset_x: f32, taskbar: bool) {
        self.y += LEDGE_HANG_DEPTH;
        self.state = State::Hanging {
            taskbar,
            hwnd,
            offset_x,
            elapsed: 0.0,
            duration: if self.pet_kind.has_bat_behavior() {
                self.rng.range(75.0, 120.0)
            } else {
                self.rng.range(5.0, 10.0)
            },
        };
    }

    fn start_silk_swing(&mut self) {
        let State::Perched { hwnd, offset_x, .. } = self.state else {
            return;
        };
        let work = work_area_at(self.x.round() as i32, self.y.round() as i32);
        let clearance = (work.bottom as f32 - self.y - 8.0).clamp(0.0, MAX_SILK_DEPTH);
        // Keep consecutive swings visibly different even on the same ledge.
        self.silk_length_ratio = (self.silk_length_ratio + self.rng.range(0.25, 0.75)).fract();
        self.state = State::SilkSwing {
            hwnd,
            offset_x,
            anchor_x: self.x,
            anchor_y: self.y,
            elapsed: 0.0,
            depth: clearance * (0.30 + 0.70 * self.silk_length_ratio),
        };
    }

    fn start_fall(&mut self) {
        let work = work_area_at(self.x.round() as i32, self.y.round() as i32);
        let floor_y = (work.bottom - 8) as f32;
        self.y = self.y.min(floor_y);
        self.facing_right = true;
        self.vx = 70.0;
        self.vy = 35.0;
        self.chirp_timer = 0.0;
        self.state = State::Falling {
            start_y: self.y,
            floor_y,
            work_left: (work.left + 44) as f32,
            work_right: (work.right - 44) as f32,
        };
    }

    fn update_hunt_event(&mut self, dt: f32, self_hwnd: HWND) {
        if !matches!(
            self.pet_kind,
            PetKind::Bird | PetKind::Eagle | PetKind::Duck | PetKind::Chicken
                | PetKind::Rooster | PetKind::Chick | PetKind::Owl
        )
            || !matches!(self.state, State::Flying { .. } | State::ApproachingPerch { .. } | State::Perched { .. })
        {
            return;
        }

        if let Some(food) = &self.food {
            if food.crawling
                && food.life <= WORM_LIFE - WORM_REVEAL_TIME
                && !matches!(self.state, State::Flying { .. })
            {
                self.take_off_to_reperch();
            }
            return;
        }

        self.hunt_timer -= dt;
        if self.hunt_timer > 0.0 {
            return;
        }

        let prefer_taskbar = self.rng.f32_01() < 0.35;
        let mut targets = find_perch_targets(self_hwnd);
        if targets.is_empty() {
            self.hunt_timer = 3.0;
            return;
        }
        let first = self.rng.usize_below(targets.len());
        targets.rotate_left(first);
        targets.sort_by_key(|target| target.is_taskbar != prefer_taskbar);
        for target in targets {
            let preferred = self.rng.range(target.safe_left as f32, target.safe_right as f32);
            let Some(x) = pick_unoccluded_x(self_hwnd, &target, preferred.round() as i32) else {
                continue;
            };
            let dir = if x > (target.safe_left + target.safe_right) / 2 { -1.0 } else { 1.0 };
            self.food = Some(FoodItem {
                kind: self.pet_kind,
                crawling: true,
                x: x as f32,
                y: target.y as f32,
                vx: dir * self.rng.range(24.0, 40.0),
                vy: 0.0,
                target_hwnd: Some(target.hwnd),
                is_taskbar: target.is_taskbar,
                offset_x: (x - target.rect.left) as f32,
                floor_y: target.y as f32,
                grounded: true,
                eat_progress: 0.0,
                life: WORM_LIFE,
            });
            self.hunt_timer = self.rng.range(20.0, 42.0);
            return;
        }
        self.hunt_timer = 3.0;
    }

    fn fish_seam_lane(work: RECT, seam: edge::FishSeam, left: f32, right: f32, top: f32, bottom: f32) -> (f32, f32, f32) {
        if seam.horizontal {
            let lane_y = (((seam.rect.top + seam.rect.bottom) as f32) * 0.5 + (FOOT_Y - 48.0)).clamp(top, bottom);
            let min_x = if seam.rect.left <= work.left + 48 { left } else { (seam.rect.left as f32).clamp(left, right) };
            let max_x = if seam.rect.right >= work.right - 48 { right } else { (seam.rect.right as f32).clamp(left, right) };
            (lane_y, min_x, max_x)
        } else {
            let lane_x = (((seam.rect.left + seam.rect.right) as f32) * 0.5).clamp(left, right);
            let min_y = if seam.rect.top <= work.top + 48 { top } else { (seam.rect.top as f32 + (FOOT_Y - 48.0)).clamp(top, bottom) };
            let max_y = if seam.rect.bottom >= work.bottom - 48 { bottom } else { (seam.rect.bottom as f32 + (FOOT_Y - 48.0)).clamp(top, bottom) };
            (lane_x, min_y, max_y)
        }
    }

    pub fn set_border_only(&mut self, enabled: bool) {
        self.border_only = enabled;
        if enabled {
            self.food = None;
            self.fish_seam = None;
            if matches!(
                self.state,
                State::Perched { is_taskbar: false, .. }
                    | State::ApproachingPerch { is_taskbar: false, .. }
                    | State::Flying { .. }
            ) {
                self.take_off();
            }
        } else if matches!(self.state, State::Flying { .. }) && self.pet_kind != PetKind::Fish {
            self.schedule_perch_search();
        }
    }

    pub fn relocate_to_work_area(&mut self, work: RECT) {
        let margin = (CANVAS_SIZE / 2 + 16).min((work.width() / 4).max(16));
        let min_x = (work.left + margin) as f32;
        let max_x = (work.right - margin).max(work.left + margin) as f32;
        self.x = self.rng.range(min_x, max_x);
        self.y = (work.bottom - 6) as f32;
        self.fish_seam = None;
        self.food = None;
        if self.pet_kind.can_fly() {
            self.take_off();
        } else {
            self.vx = 0.0;
            self.vy = 0.0;
            self.state = State::Grounded {
                search_delay: self.rng.range(0.5, 2.5),
                walk_phase: 0.0,
                chew_time: None,
            };
        }
    }

    fn uses_perimeter(&self) -> bool {
        matches!(self.pet_kind, PetKind::Fish | PetKind::Ghost) || self.border_only
    }

    /// Arctic whale swims exclusively along the bottom taskbar sea surface!
    fn swim_ocean_surface(&mut self, dt: f32) {
        let work = edge::work_area(self.x.round() as i32, self.y.round() as i32);
        let left = (work.left + CANVAS_SIZE / 2 + 8) as f32;
        let right = (work.right - CANVAS_SIZE / 2 - 8).max(work.left + CANVAS_SIZE / 2 + 8) as f32;
        let surface_y = (work.bottom - 5) as f32;
        let speed = 46.0 + 5.0 * (self.palette_idx % 3) as f32;

        // If dragged up onto the screen, dive smoothly back down to the sea surface!
        let dy = surface_y - self.y;
        if dy.abs() > 4.0 {
            let dive_speed = (speed * 2.4).max(110.0);
            self.y += dy.clamp(-dive_speed * dt, dive_speed * dt);
        } else {
            self.y = surface_y;
        }

        let dir = if self.vx.abs() > 1.0 {
            self.vx.signum()
        } else if self.facing_right {
            1.0
        } else {
            -1.0
        };
        self.x += dir * speed * dt;
        if self.x <= left {
            self.x = left;
            self.vx = speed;
            self.facing_right = true;
        } else if self.x >= right {
            self.x = right;
            self.vx = -speed;
            self.facing_right = false;
        } else {
            self.vx = dir * speed;
            self.facing_right = dir >= 0.0;
        }
        self.vy = 0.0;
    }

    fn swim_perimeter(&mut self, dt: f32) {
        let work = edge::work_area(self.x.round() as i32, self.y.round() as i32);
        // Positions are measured at the sprite's feet. Keep the entire fish inside the work area.
        let left = (work.left + CANVAS_SIZE / 2) as f32;
        let top = work.top as f32 + FOOT_Y;
        let w = (work.width() - CANVAS_SIZE).max(1) as f32;
        let h = (work.bottom as f32 - 7. - top).max(1.);
        let right = left + w;
        let bottom = top + h;
        let speed = if self.pet_kind == PetKind::Ghost {
            62. + 6. * (self.palette_idx % 5) as f32
        } else if matches!(self.pet_kind, PetKind::Spaceship | PetKind::Rocket | PetKind::Comet) {
            76. + 6. * (self.palette_idx % 4) as f32
        } else if self.pet_kind.is_space() {
            58. + 5. * (self.palette_idx % 4) as f32
        } else {
            52. + 6. * (self.palette_idx % 6) as f32
        };
        let seams = edge::fish_seams_in(work);
        self.edge_cooldown = (self.edge_cooldown - dt).max(0.0);

        // If currently swimming inside a window seam, keep following it while it still exists.
        if let Some(mut active) = self.fish_seam {
            let live = seams.iter().find_map(|&s| {
                if s.horizontal != active.horizontal { return None; }
                let (lane, min_p, max_p) = Self::fish_seam_lane(work, s, left, right, top, bottom);
                ((lane - active.lane).abs() <= 24.0 && max_p - min_p >= 20.0).then_some((lane, min_p, max_p))
            });
            if let Some((lane, min_p, max_p)) = live {
                active.lane = lane;
                active.min_pos = min_p;
                active.max_pos = max_p;
                let step = speed * dt;
                if active.horizontal {
                    let dy = active.lane - self.y;
                    self.y += dy.clamp(-step, step);
                    self.x += active.dir * step;
                    self.vx = active.dir * speed;
                    self.vy = 0.0;
                    self.facing_right = active.dir >= 0.0;
                    // Optional turn at an intersecting vertical seam.
                    if self.edge_cooldown <= 0.0 {
                        if let Some((vx_lane, vy_min, vy_max)) = seams.iter().filter(|s| !s.horizontal).find_map(|&s| {
                            let (lx, y0, y1) = Self::fish_seam_lane(work, s, left, right, top, bottom);
                            ((self.x - lx).abs() <= 8.0 && self.y >= y0 + 16.0 && self.y <= y1 - 16.0).then_some((lx, y0, y1))
                        }) {
                            if self.rng.usize_below(3) == 0 {
                                let dir = if self.rng.usize_below(2) == 0 { 1.0 } else { -1.0 };
                                self.x = vx_lane;
                                self.fish_seam = Some(FishSeamSwim { lane: vx_lane, min_pos: vy_min, max_pos: vy_max, dir, horizontal: false });
                                self.edge_cooldown = self.rng.range(2.0, 4.5);
                                return;
                            }
                            self.edge_cooldown = 0.8;
                        }
                    }
                    if self.x <= active.min_pos || self.x >= active.max_pos {
                        self.x = self.x.clamp(active.min_pos, active.max_pos);
                        self.fish_seam = None;
                        self.edge_cooldown = self.rng.range(1.6, 4.0);
                    } else {
                        self.fish_seam = Some(active);
                    }
                } else {
                    let dx = active.lane - self.x;
                    self.x += dx.clamp(-step, step);
                    self.y += active.dir * step;
                    self.vx = 0.0;
                    self.vy = active.dir * speed;
                    self.facing_right = true;
                    // Optional turn at an intersecting horizontal seam.
                    if self.edge_cooldown <= 0.0 {
                        if let Some((hy_lane, hx_min, hx_max)) = seams.iter().filter(|s| s.horizontal).find_map(|&s| {
                            let (ly, x0, x1) = Self::fish_seam_lane(work, s, left, right, top, bottom);
                            ((self.y - ly).abs() <= 8.0 && self.x >= x0 + 16.0 && self.x <= x1 - 16.0).then_some((ly, x0, x1))
                        }) {
                            if self.rng.usize_below(3) == 0 {
                                let dir = if self.rng.usize_below(2) == 0 { 1.0 } else { -1.0 };
                                self.y = hy_lane;
                                self.fish_seam = Some(FishSeamSwim { lane: hy_lane, min_pos: hx_min, max_pos: hx_max, dir, horizontal: true });
                                self.edge_cooldown = self.rng.range(2.0, 4.5);
                                return;
                            }
                            self.edge_cooldown = 0.8;
                        }
                    }
                    if self.y <= active.min_pos || self.y >= active.max_pos {
                        self.y = self.y.clamp(active.min_pos, active.max_pos);
                        self.fish_seam = None;
                        self.edge_cooldown = self.rng.range(1.6, 4.0);
                    } else {
                        self.fish_seam = Some(active);
                    }
                }
                return;
            }
            self.fish_seam = None;
        }

        let cx = (self.x - left).clamp(0., w);
        let cy = (self.y - top).clamp(0., h);
        let perimeter = 2. * (w + h);
        // Closest point on the outer perimeter.
        let (perim_dist, along, perim_x, perim_y) = [
            ((self.y - bottom).abs().hypot(self.x - (left + cx)), w + h + w - cx, left + cx, bottom),
            ((self.y - top).abs().hypot(self.x - (left + cx)), cx, left + cx, top),
            ((self.x - right).abs().hypot(self.y - (top + cy)), w + cy, right, top + cy),
            ((self.x - left).abs().hypot(self.y - (top + cy)), perimeter - cy, left, top + cy),
        ].into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();

        // Also check if a window seam is even closer (e.g. when released inside a window near a seam).
        let mut best_target = (perim_dist, perim_x, perim_y, None::<FishSeamSwim>);
        for &s in &seams {
            let (lane, min_p, max_p) = Self::fish_seam_lane(work, s, left, right, top, bottom);
            if max_p - min_p < 20.0 { continue; }
            let (tx, ty) = if s.horizontal {
                (self.x.clamp(min_p, max_p), lane)
            } else {
                (lane, self.y.clamp(min_p, max_p))
            };
            let d = (tx - self.x).hypot(ty - self.y);
            if d + 6.0 < best_target.0 {
                let dir = if self.palette_idx % 2 == 0 { 1.0 } else { -1.0 };
                best_target = (d, tx, ty, Some(FishSeamSwim { lane, min_pos: min_p, max_pos: max_p, dir, horizontal: s.horizontal }));
            }
        }

        // Swim smoothly back to the nearest normal path instead of teleporting after a drag.
        if best_target.0 > 4.0 {
            let dx = best_target.1 - self.x;
            let dy = best_target.2 - self.y;
            let dist = dx.hypot(dy).max(0.001);
            let step = (speed * dt).min(dist);
            self.x += dx / dist * step;
            self.y += dy / dist * step;
            self.vx = dx / dist * speed;
            self.vy = dy / dist * speed;
            if dx.abs() > 1.5 { self.facing_right = dx >= 0.0; }
            if dist - step <= 4.0 {
                if let Some(seam_swim) = best_target.3 {
                    self.fish_seam = Some(seam_swim);
                    self.edge_cooldown = self.rng.range(1.6, 3.8);
                }
            }
            return;
        }

        // On the outer perimeter: occasionally turn into a window seam as we swim past its entrance.
        if self.edge_cooldown <= 0.0 && !seams.is_empty() {
            for &s in &seams {
                let (lane, min_p, max_p) = Self::fish_seam_lane(work, s, left, right, top, bottom);
                if max_p - min_p < 20.0 { continue; }
                if !s.horizontal && (self.x - lane).abs() <= 9.0 {
                    if (self.y - min_p).abs() <= 10.0 {
                        if self.rng.usize_below(2) == 0 {
                            self.x = lane;
                            self.y = min_p;
                            self.fish_seam = Some(FishSeamSwim { lane, min_pos: min_p, max_pos: max_p, dir: 1.0, horizontal: false });
                            self.edge_cooldown = self.rng.range(2.0, 4.5);
                            return;
                        }
                        self.edge_cooldown = 0.9;
                    } else if (self.y - max_p).abs() <= 10.0 {
                        if self.rng.usize_below(2) == 0 {
                            self.x = lane;
                            self.y = max_p;
                            self.fish_seam = Some(FishSeamSwim { lane, min_pos: min_p, max_pos: max_p, dir: -1.0, horizontal: false });
                            self.edge_cooldown = self.rng.range(2.0, 4.5);
                            return;
                        }
                        self.edge_cooldown = 0.9;
                    }
                } else if s.horizontal && (self.y - lane).abs() <= 9.0 {
                    if (self.x - min_p).abs() <= 10.0 {
                        if self.rng.usize_below(2) == 0 {
                            self.x = min_p;
                            self.y = lane;
                            self.fish_seam = Some(FishSeamSwim { lane, min_pos: min_p, max_pos: max_p, dir: 1.0, horizontal: true });
                            self.edge_cooldown = self.rng.range(2.0, 4.5);
                            return;
                        }
                        self.edge_cooldown = 0.9;
                    } else if (self.x - max_p).abs() <= 10.0 {
                        if self.rng.usize_below(2) == 0 {
                            self.x = max_p;
                            self.y = lane;
                            self.fish_seam = Some(FishSeamSwim { lane, min_pos: min_p, max_pos: max_p, dir: -1.0, horizontal: true });
                            self.edge_cooldown = self.rng.range(2.0, 4.5);
                            return;
                        }
                        self.edge_cooldown = 0.9;
                    }
                }
            }
        }

        let dir = if self.palette_idx % 2 == 0 { 1. } else { -1. };
        let s = (along + dir * speed * dt).rem_euclid(perimeter);
        let (u, v, dx, dy) = if s < w {
            (s, 0., 1., 0.)
        } else if s < w+h {
            (w, s-w, 0., 1.)
        } else if s < w+h+w {
            (w+h+w-s, h, -1., 0.)
        } else {
            (0., perimeter-s, 0., -1.)
        };
        self.x = left + u;
        self.y = top + v;
        self.vx = dx * speed * dir;
        self.vy = dy * speed * dir;
        self.facing_right = self.vx >= 0.;
    }

    pub fn tick(&mut self, dt: f32, self_hwnd: HWND, claims: &[Option<PerchClaim>]) {
        if self.paused {
            if let State::DropJump(jump) = self.state {
                self.advance_drop(self_hwnd, claims, jump, dt);
            }
            return;
        }

        self.anim_time += dt;
        if let Some(elapsed) = self.roll_elapsed {
            let next = elapsed + dt;
            self.roll_elapsed = (next < ROLL_DURATION).then_some(next);
        }

        // Blinking
        if self.blink_duration > 0.0 {
            self.blink_duration -= dt;
        } else {
            self.blink_timer -= dt;
            if self.blink_timer <= 0.0 {
                self.blink_duration = 0.14;
                self.blink_timer = self.rng.range(2.6, 5.5);
            }
        }

        if self.chirp_timer > 0.0 {
            self.chirp_timer = (self.chirp_timer - dt).max(0.0);
        }
        if self.heart_timer > 0.0 {
            self.heart_timer = (self.heart_timer - dt).max(0.0);
        }

        let local = self.stays_on_perch();
        if !local {
            self.update_hunt_event(dt, self_hwnd);
        }
        self.update_ledge_throw(dt);
        self.spar_cooldown = (self.spar_cooldown - dt).max(0.0);

        if !local && self.edge_style != Style::Off && edge::can_use(self.pet_kind)
            && !matches!(self.state, State::ScreenEdge { .. } | State::EdgeLeap(_))
        {
            self.edge_cooldown -= dt;
            if self.edge_cooldown <= 0.0 {
                self.edge_cooldown = 1.5;
                let work = edge::work_area(self.x.round() as i32, self.y.round() as i32);
                if self.x >= work.left as f32 && self.x < work.right as f32
                    && self.y >= work.top as f32 && self.y < work.bottom as f32
                {
                    self.start_screen_edge(work, false);
                }
            }
        }

        // Update dropped food physics and crawl along the source ledge.
        if let Some(f) = &mut self.food {
            f.life -= dt;
            if let Some(th) = f.target_hwnd {
                let rect = if f.crawling {
                    validate_perch(self_hwnd, th, f.is_taskbar, f.x as i32)
                } else {
                    get_visual_rect(th)
                };
                if let Some(rc) = rect {
                    f.floor_y = rc.top as f32;
                    if f.grounded {
                        let sl = (if f.is_taskbar { rc.left + 80 } else { rc.left + 44 }) as f32;
                        let sr = (if f.is_taskbar { rc.right - 220 } else { rc.right - 155 }) as f32;
                        if sr < sl {
                            f.life = 0.0;
                        } else {
                            let next_x = rc.left as f32 + f.offset_x
                                + if f.crawling { f.vx * dt } else { 0.0 };
                            f.x = next_x.clamp(sl, sr);
                            if f.crawling {
                                f.offset_x = f.x - rc.left as f32;
                                if next_x != f.x {
                                    f.vx = -f.vx;
                                }
                            }
                        }
                        f.y = f.floor_y;
                    }
                } else if f.crawling {
                    f.life = 0.0;
                } else {
                    f.target_hwnd = None;
                    f.grounded = false;
                    f.floor_y = get_work_area().bottom as f32;
                }
            }
            if f.crawling && f.target_hwnd.is_none() && f.grounded && f.eat_progress == 0.0 {
                let work = work_area_at(f.x as i32, (f.floor_y - 1.0) as i32);
                let left = (work.left + 40) as f32;
                let right = (work.right - 40).max(work.left + 40) as f32;
                let next = f.x + f.vx * dt;
                f.x = next.clamp(left, right);
                if next != f.x {
                    f.vx = -f.vx;
                }
            }
            if !f.grounded {
                f.vy += 680.0 * dt;
                f.x += f.vx * dt;
                f.y += f.vy * dt;
                if f.y >= f.floor_y {
                    f.y = f.floor_y;
                    if f.vy.abs() > 110.0 {
                        f.vy = -f.vy * 0.34;
                        f.vx *= 0.5;
                    } else {
                        f.vy = 0.0;
                        f.vx = 0.0;
                        f.grounded = true;
                        if let Some(th) = f.target_hwnd {
                            if let Some(rc) = get_visual_rect(th) {
                                f.offset_x = f.x - rc.left as f32;
                            }
                        }
                    }
                }
            }
            if f.life <= 0.0 || f.eat_progress >= 1.0 {
                self.food = None;
            }
        }

        // Random autonomous tricks (replaces manual Roll / Feed / Take-off / Find-perch menu items)
        if !matches!(self.state, State::Dragged | State::Falling { .. } | State::Recovering { .. }) {
            self.auto_trick_timer -= dt;
            if self.auto_trick_timer <= 0.0 {
                self.auto_trick_timer = self.rng.range(16.0, 36.0);
                if self.border_only || self.pet_kind == PetKind::Fish {
                    if self.rng.usize_below(5) < 3 {
                        self.start_roll();
                    }
                } else if self.is_forest_raptor()
                    && self.food.is_none()
                    && matches!(self.state, State::Perched { .. } | State::EdgeBranch { rest: Some(_), .. })
                    && self.rng.usize_below(6) == 0
                {
                    self.start_forest_cross_flight();
                } else {
                    match self.rng.usize_below(4) {
                        0 => self.start_roll(),
                        1 if self.food.is_none() => self.drop_food(self_hwnd),
                        2 if self.pet_kind.can_fly() && matches!(self.state, State::Perched { .. } | State::Grounded { .. }) => {
                            self.take_off();
                        }
                        3 if self.pet_kind.can_fly() && matches!(self.state, State::Flying { cross_screen: false, .. }) => {
                            self.seek_nearest_perch(self_hwnd);
                        }
                        _ => self.start_roll(),
                    }
                }
            }
        }

        if matches!(self.pet_kind, PetKind::Whale | PetKind::Dolphin) && matches!(self.state, State::Flying { .. }) {
            self.food = None;
            return self.swim_ocean_surface(dt);
        }

        if self.uses_perimeter() && self.food.is_none() && matches!(self.state, State::Flying { .. }) {
            self.swim_perimeter(dt);
            // Non-flying pets dragged into a window fly out to the nearest edge, then resume ground patrol at the bottom border.
            if self.border_only && !self.pet_kind.can_fly() {
                let work = edge::work_area(self.x.round() as i32, self.y.round() as i32);
                if (self.y - (work.bottom - 7) as f32).abs() <= 4.0 && self.fish_seam.is_none() {
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.y = (work.bottom - 1) as f32;
                    self.state = State::Grounded {
                        search_delay: self.rng.range(1.2, 3.2),
                        walk_phase: 0.0,
                        chew_time: None,
                    };
                }
            }
            return;
        }
        let flight = if self.forest_scene { forest_flight(self.pet_kind) } else { None };
        match self.state {
            State::Flying { .. } | State::ApproachingPerch { .. } | State::EdgeLeap(_)
            | State::EdgeBranch { rest: None, .. } => {
                let (rate, amplitude) = flight.map(|f| f.motion(self.anim_time, self.vx, self.vy))
                    .unwrap_or((16.5, 1.));
                self.wing_amplitude += (amplitude - self.wing_amplitude) * (1. - (-9. * dt).exp());
                self.flap_phase += dt * rate;
            }
            State::DropJump(_) | State::Dragged | State::Falling { .. } | State::Cycling { .. } => {
                self.flap_phase += dt * 26.0;
            }
            State::Perched { .. } | State::Recovering { .. } | State::SilkSwing { .. }
            | State::Hanging { .. } | State::Grounded { .. } | State::PandaStanding { .. } | State::SkeletonDig { .. } | State::GroundForage { .. } | State::ChewingBone { .. } | State::TuggingBone { .. }
            | State::GroundSpar { .. } | State::CarryingPet { .. } | State::Climbing { .. }
            | State::ScreenEdge { .. } | State::EdgeBranch { rest: Some(_), .. } => {}
        }

        if self.pet_kind == PetKind::Skeleton && self.food.is_none()
            && matches!(self.state, State::Grounded { chew_time: None, .. })
        {
            self.hunt_timer -= dt;
            if self.hunt_timer <= 0.0 {
                self.hunt_timer = self.rng.range(10.0, 18.0);
                self.state = State::SkeletonDig { elapsed: 0.0 };
                return;
            }
        }

        if self.pet_kind == PetKind::Panda && self.food.is_none()
            && matches!(self.state, State::Grounded { chew_time: None, .. })
        {
            self.hunt_timer -= dt;
            if self.hunt_timer <= 0.0 {
                self.hunt_timer = self.rng.range(12.0, 21.0);
                if self.rng.usize_below(2) == 0 || !self.try_hang_from_taskbar(self_hwnd) {
                    self.state = State::PandaStanding { elapsed: 0.0 };
                }
                return;
            }
        }

        match &mut self.state {
            State::ScreenEdge { work, right, action } => {
                let (work, right, action) = (*work, *right, *action);
                self.edge_leap_probe -= dt;
                if self.edge_leap_probe <= 0.0 && !edge::rests_on_limb(self.pet_kind) {
                    self.edge_leap_probe = 1.0;
                    if self.start_edge_leap(self_hwnd, claims) {
                        return;
                    }
                }
                self.advance_screen_edge(work, right, action, dt, claims);
            }
            State::EdgeLeap(leap) => {
                let leap = *leap;
                self.advance_edge_leap(self_hwnd, leap, dt);
            }
            State::EdgeBranch { branch, rest } => {
                if !edge::has_branch(*branch) {
                    self.take_off_to_reperch();
                    return;
                }
                if let Some(remaining) = rest {
                    if local { return; }
                    *remaining -= dt;
                    if *remaining <= 0.0 {
                        self.take_off_to_reperch();
                    }
                    return;
                }
                let dx = branch.x as f32 - self.x;
                let dy = branch.y as f32 - self.y;
                let distance = dx.hypot(dy);
                let step = if let Some(f) = flight {
                    (distance * 3.8).clamp(22., f.speed * 1.15) * dt
                } else {
                    (distance * 3.2).clamp(65.0, 235.0) * dt
                };
                if distance <= step {
                    self.x = branch.x as f32;
                    self.y = branch.y as f32;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.facing_right = branch.faces_inward();
                    *rest = Some(self.rng.range(12.0, 25.0));
                } else {
                    if flight.is_some() && dt > 0. {
                        self.vx = dx / distance * (step / dt);
                        self.vy = dy / distance * (step / dt);
                    }
                    self.x += dx * step / distance;
                    self.y += dy * step / distance;
                    self.facing_right = dx > 0.0;
                }
            }
            State::DropJump(jump) => { let jump = *jump; self.advance_drop(self_hwnd, claims, jump, dt); }
            State::Dragged => {}

            State::CarryingPet { partner, carrier, start_x, carrier_x, floor_y, direction, elapsed } => {
                *elapsed += dt;
                let partner_ready = claims.iter().flatten().any(|claim| {
                    claim.pet_hwnd == *partner && claim.interaction_partner == Some(self_hwnd)
                });
                let walking = (*elapsed - 0.78).clamp(0.0, 2.42);
                let path_x = *carrier_x + *direction * walking * 46.0;
                let mount = (*elapsed / 0.78).clamp(0.0, 1.0);
                let dismount = ((*elapsed - 3.2) / 0.6).clamp(0.0, 1.0);
                if !partner_ready || self.food.is_some() || *elapsed >= CARRY_DURATION {
                    self.y = *floor_y;
                    self.state = State::Grounded { search_delay: 1.0, walk_phase: 0.0, chew_time: None };
                } else if *carrier {
                    self.x = path_x;
                } else {
                    self.x = *start_x + (path_x - *direction * (9.0 + dismount * 32.0) - *start_x) * mount;
                    let bob = (walking * 16.0).sin() * 1.3;
                    let lift = ((*elapsed - 0.4) / 0.38).clamp(0.0, 1.0);
                    self.y = *floor_y - (28.0 + bob) * lift * (1.0 - dismount);
                }
            }

            State::GroundSpar { start, windup, contact, elapsed, partner } => {
                *elapsed += dt;
                let partner_ready = claims.iter().flatten().any(|claim| {
                    claim.pet_hwnd == *partner && claim.hwnd.is_null() && claim.sparring
                });
                if *elapsed >= SPAR_DURATION || !partner_ready || self.food.is_some() || self.pet_kind != PetKind::Monkey {
                    if *elapsed >= SPAR_DURATION {
                        self.x = *start;
                    }
                    self.state = State::Grounded { search_delay: 0.8, walk_phase: 0.0, chew_time: None };
                } else {
                    self.x = spar_offset(*elapsed, *start, *windup, *contact);
                }
            }

            State::ChewingBone { elapsed } => {
                *elapsed += dt;
                if *elapsed >= DOG_CHEW_DURATION || self.food.is_some() {
                    self.hunt_timer = self.rng.range(8.0, 16.0);
                    self.state = State::Grounded { search_delay: 1.4, walk_phase: 0.0, chew_time: None };
                }
            }

            State::TuggingBone { partner, start_x, bone_x, direction, elapsed, owns_bone, wins } => {
                *elapsed += dt;
                let partner_ready = claims.iter().flatten().any(|claim| {
                    claim.pet_hwnd == *partner && claim.interaction_partner == Some(self_hwnd)
                });
                // Both dogs have the same clock, but one can finish a frame earlier in the update order.
                let finished = *elapsed >= DOG_TUG_DURATION;
                if finished || !partner_ready || self.food.is_some() {
                    if (if finished { *wins } else { *owns_bone }) && self.food.is_none() {
                        self.state = State::ChewingBone { elapsed: 1.5 };
                    } else {
                        self.hunt_timer = self.rng.range(8.0, 16.0);
                        self.state = State::Grounded { search_delay: 1.4, walk_phase: 0.0, chew_time: None };
                    }
                } else {
                    let approach = (*elapsed / 0.58).min(1.0);
                    let target = *bone_x + dog_tug_shift(*elapsed) - *direction * 35.0;
                    self.x = *start_x + (target - *start_x) * approach;
                }
            }

            State::PandaStanding { elapsed } => {
                *elapsed += dt;
                if *elapsed >= PANDA_STAND_DURATION || self.food.is_some() {
                    self.state = State::Grounded { search_delay: 1.1, walk_phase: 0.0, chew_time: None };
                }
            }

            State::SkeletonDig { elapsed } => {
                *elapsed += dt;
                if *elapsed >= SKELETON_DIG_DURATION || self.food.is_some() {
                    self.state = State::Grounded { search_delay: 1.0, walk_phase: 0.0, chew_time: None };
                }
            }

            State::GroundForage { elapsed } => {
                *elapsed += dt;
                if *elapsed >= CHICKEN_FORAGE_DURATION {
                    let direction = if self.facing_right { 1.0 } else { -1.0 };
                    self.food = Some(FoodItem {
                        kind: self.pet_kind,
                        crawling: true,
                        x: self.x + direction * 30.0,
                        y: self.y,
                        vx: direction * 38.0,
                        vy: 0.0,
                        target_hwnd: None,
                        is_taskbar: false,
                        offset_x: 0.0,
                        floor_y: self.y,
                        grounded: true,
                        eat_progress: 0.0,
                        life: WORM_LIFE - WORM_REVEAL_TIME,
                    });
                    self.hunt_timer = self.rng.range(12.0, 23.0);
                    self.state = State::Grounded { search_delay: 0.9, walk_phase: 0.0, chew_time: None };
                }
            }

            State::Grounded { search_delay, walk_phase, chew_time } => {
                let work = work_area_at(self.x.round() as i32, self.y.round() as i32);
                let left = (work.left + 40) as f32;
                let right = (work.right - 40).max(work.left + 40) as f32;
                self.y = (work.bottom - 1) as f32;
                if local && self.food.is_none() {
                    // A bird dropped at the bottom should not initiate a window climb.
                    return;
                }
                if self.pet_kind.can_fly() && !local && self.food.is_none() {
                    *search_delay -= dt;
                    if *search_delay <= 0.0 { self.take_off_to_reperch(); }
                    return;
                }
                if let Some(time) = chew_time {
                    *time += dt;
                    if *time >= BAMBOO_CHEW_DURATION {
                        *chew_time = None;
                    }
                    return;
                }
                if let Some(food) = self.food.as_mut().filter(|food| food.grounded && (food.floor_y - self.y).abs() < 20.0) {
                    let dx = food.x - self.x;
                    self.facing_right = dx >= 0.0;
                    let chasing_worm = food.crawling && food.target_hwnd.is_none();
                    let reach = if chasing_worm { 22.0 } else { 20.0 };
                    if dx.abs() > reach {
                        let speed = if chasing_worm { 104.0 } else { 72.0 };
                        self.x = (self.x + dx.clamp(-speed * dt, speed * dt)).clamp(left, right);
                        *walk_phase += dt * if chasing_worm { 21.0 } else { 12.0 };
                    } else {
                        food.eat_progress += dt * if chasing_worm { 1.25 } else { 0.71 };
                        if food.eat_progress >= 1.0 {
                            self.food = None;
                            self.heart_timer = 1.4;
                            if self.pet_kind == PetKind::Panda {
                                *chew_time = Some(0.0);
                            }
                        }
                    }
                    return;
                }
                if self.pet_kind == PetKind::Dog && self.food.is_none() && self.x > left + 15.0 && self.x < right - 15.0 {
                    self.hunt_timer -= dt;
                    if self.hunt_timer <= 0.0 {
                        self.state = State::ChewingBone { elapsed: 0.0 };
                        return;
                    }
                }
                if matches!(self.pet_kind, PetKind::Chicken | PetKind::Rooster | PetKind::Chick)
                    && self.food.is_none() && self.x >= left && self.x <= right && right - left >= 100.0
                {
                    self.hunt_timer -= dt;
                    if self.hunt_timer <= 0.0 {
                        if self.x + 75.0 > right {
                            self.facing_right = false;
                        } else if self.x - 75.0 < left {
                            self.facing_right = true;
                        }
                        self.state = State::GroundForage { elapsed: 0.0 };
                        return;
                    }
                }
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                let speed = if self.pet_kind == PetKind::Monkey {
                    53.0 + 34.0 * crate::render::monkey_gallop(self.anim_time, self.primate_variant)
                } else { 53.0 };
                let next = self.x + dir * speed * dt;
                if (self.facing_right && next > right) || (!self.facing_right && next < left) {
                    if let Some((entry, destination)) =
                        adjacent_work_area(self.x.floor() as i32, self.y as i32, self.facing_right)
                    {
                        let edge = if self.facing_right { work.right as f32 } else { work.left as f32 };
                        if (next - edge) * dir >= 0.0 {
                            self.x = entry as f32;
                            self.y = (destination.bottom - 1) as f32;
                            return;
                        }
                        self.x = next;
                    } else {
                        self.x = next.clamp(left, right);
                        self.facing_right = !self.facing_right;
                    }
                } else {
                    self.x = next;
                }
                *walk_phase += dt * 12.0 * (speed / 53.0);
                *search_delay -= dt;
                if *search_delay <= 0.0 {
                    *search_delay = self.rng.range(1.3, 2.4);
                    let phase = *walk_phase;
                    if let Some(route) = self.choose_climb_route(self_hwnd, work, claims) {
                        self.state = State::Climbing { route, stage: ClimbStage::Approach, walk_phase: phase };
                    }
                }
            }

            State::Climbing { route, stage, walk_phase } => {
                let (route, stage, phase) = (*route, *stage, *walk_phase);
                self.advance_climb(self_hwnd, route, stage, phase, dt, claims);
            }

            State::Cycling { tricycle, left, right, floor_y, elapsed, pedal_phase } => {
                if self.y < *floor_y {
                    self.vy = (self.vy + 690.0 * dt).min(450.0);
                    self.y = (self.y + self.vy * dt).min(*floor_y);
                    return;
                }
                *elapsed += dt;
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                let speed = if *tricycle { 116.0 } else { 146.0 };
                let next = self.x + dir * speed * dt;
                self.x = next.clamp(*left, *right);
                if next != self.x {
                    self.facing_right = !self.facing_right;
                }
                *pedal_phase += speed * dt / 12.0;
                if *elapsed >= 7.0 {
                    self.take_off_to_reperch();
                }
            }

            State::Hanging { taskbar, hwnd, offset_x, elapsed, duration } => {
                let x = self.x.round() as i32;
                let rect = if *taskbar {
                    validate_perch(self_hwnd, *hwnd, true, x).filter(|rc| rc.bottom - rc.top >= 38)
                } else {
                    validate_hanging_ledge(self_hwnd, *hwnd, x)
                };
                let Some(rect) = rect else {
                    self.take_off_to_reperch();
                    return;
                };
                let (left, right) = if *taskbar {
                    (rect.left + 80, rect.right - 220)
                } else {
                    (rect.left + 44, rect.right - 155)
                };
                if right <= left {
                    self.take_off_to_reperch();
                    return;
                }
                self.x = (rect.left as f32 + *offset_x).clamp(left as f32, right as f32);
                self.y = rect.top as f32 + LEDGE_HANG_DEPTH;
                let before = *elapsed;
                *elapsed += dt;
                if *elapsed >= *duration {
                    if self.pet_kind == PetKind::Monkey && self.rng.usize_below(4) == 0 {
                        self.start_cycling(false);
                    } else {
                        self.take_off_to_reperch();
                    }
                } else if matches!(self.pet_kind, PetKind::Monkey | PetKind::Panda)
                    && before < 2.1 && *elapsed >= 2.1
                {
                    self.start_ledge_throw();
                }
            }

            State::SilkSwing { hwnd, offset_x, anchor_x, anchor_y, elapsed, depth } => {
                let hwnd = *hwnd;
                let Some(rect) = validate_perch(self_hwnd, hwnd, false, anchor_x.round() as i32) else {
                    self.take_off_to_reperch();
                    return;
                };
                let left = (rect.left + 44) as f32;
                let right = (rect.right - 155) as f32;
                if right < left {
                    self.take_off_to_reperch();
                    return;
                }
                *anchor_x = (rect.left as f32 + *offset_x).clamp(left, right);
                *anchor_y = rect.top as f32;
                *elapsed += dt;
                let work = work_area_at(anchor_x.round() as i32, rect.top);
                let usable_depth = depth.min((work.bottom - rect.top - 8).max(0) as f32);
                let (dx, dy) = silk_offset(*elapsed, usable_depth);
                self.x = (*anchor_x + dx).clamp((work.left + 35) as f32, (work.right - 35).max(work.left + 35) as f32);
                self.y = rect.top as f32 + dy;
                if *elapsed >= SILK_DURATION {
                    self.x = *anchor_x;
                    self.state = self.make_perched_state(
                        hwnd, false, self.x - rect.left as f32, rect.left, rect.top,
                    );
                }
            }

            State::Falling { floor_y, work_left, work_right, .. } => {
                self.x = (self.x + self.vx * dt).clamp(*work_left, (*work_right).max(*work_left));
                self.vy = (self.vy + 1100.0 * dt).min(1050.0);
                self.y += self.vy * dt;
                if self.y >= *floor_y {
                    self.y = *floor_y;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.state = State::Recovering { remaining: 4.0 };
                }
            }

            State::Recovering { remaining } => {
                *remaining -= dt;
                if *remaining <= 0.0 {
                    if !self.pet_kind.can_fly() {
                        self.take_off_with_delay(0.8);
                    } else if self.fly_only {
                        self.take_off();
                    } else if !self.approach_perch(self_hwnd, true, true, claims) {
                        self.take_off_to_reperch();
                    }
                }
            }

            State::Flying {
                waypoint_x,
                waypoint_y,
                waypoint_timer,
                search_perch_timer,
                cross_screen,
            } => {
                if local && !*cross_screen {
                    // Hover in place if no ledge is available, without wandering between monitors.
                    self.vx = 0.0;
                    self.vy = 0.0;
                    *search_perch_timer -= dt;
                    if *search_perch_timer <= 0.0 {
                        *search_perch_timer = 0.6;
                        self.approach_perch(self_hwnd, true, false, claims);
                    }
                    return;
                }
                *waypoint_timer -= dt;
                *search_perch_timer -= dt;

                let food_ready = self.food.as_ref().is_some_and(|food| {
                    !food.crawling || food.life <= WORM_LIFE - WORM_REVEAL_TIME
                });
                let hunting = food_ready && self.food.as_ref().is_some_and(|food| food.crawling);
                if let Some(f) = self.food.as_mut().filter(|_| food_ready) {
                    *waypoint_x = f.x;
                    *waypoint_y = f.y;
                    let fdist = (f.x - self.x).hypot(f.y - self.y);
                    if fdist < 34.0 {
                        self.facing_right = f.x >= self.x;
                        f.eat_progress += dt * if hunting { 3.0 } else { 0.85 };
                        if self.heart_timer <= 0.05 {
                            self.heart_timer = 1.4;
                        }
                        if f.eat_progress >= 1.0 {
                            self.food = None;
                            self.chirp_timer = 1.0;
                            self.heart_timer = 1.4;
                        }
                    }
                }

                let dx = *waypoint_x - self.x;
                let dy = *waypoint_y - self.y;
                let dist = dx.hypot(dy).max(1.0);

                let finished_cross = *cross_screen && !food_ready && (*waypoint_timer <= 0.0 || dist < 85.0);
                if finished_cross {
                    *cross_screen = false;
                    *search_perch_timer = 0.0;
                }

                if !food_ready && !*cross_screen && !finished_cross && (*waypoint_timer <= 0.0 || dist < 45.0) {
                    let work = get_work_area();
                    *waypoint_x = self.rng.range(
                        (work.left + 90) as f32,
                        (work.right - 90).max(work.left + 200) as f32,
                    );
                    *waypoint_y = self.rng.range(
                        (work.top + 95) as f32,
                        (work.bottom - 120).max(work.top + 200) as f32,
                    );
                    *waypoint_timer = self.rng.range(2.5, 5.0);
                }

                let desired_speed = if hunting { (dist * 3.5).min(255.0) }
                    else if self.pet_kind == PetKind::Fish { 52.0 + 6.0 * (self.palette_idx % 6) as f32 }
                    else if self.pet_kind == PetKind::Ghost { 101.0 } else { 175.0 };
                let (dvx, dvy, steer) = if let Some(f) = flight.filter(|_| !food_ready) {
                    let t = self.anim_time * f.frequency;
                    let wave = (t + 0.6 * (self.anim_time * 1.37).sin()).sin();
                    let pulse = if self.pet_kind == PetKind::Bee { 0.54 } else { 0.13 };
                    let speed = f.speed * (1. + pulse * (t * 0.58).cos());
                    // Steer perpendicular to the route so vertical flights curve too.
                    let side = f.sway * wave * (dist / 100.).min(1.);
                    ((dx * speed - dy * side) / dist, (dy * speed + dx * side) / dist,
                        1. - (-f.response * dt).exp())
                } else {
                    let dvx = (dx / dist) * desired_speed;
                    let dvy = (dy / dist) * desired_speed;
                    let steer = (dt * if hunting { 5.2 } else { 2.6 }).min(1.0);
                    (dvx, dvy, steer)
                };
                self.vx += (dvx - self.vx) * steer;
                self.vy += (dvy - self.vy) * steer;
                if flight.is_none() || food_ready {
                    self.vy += (self.anim_time * 3.5).sin() * 25.0 * dt;
                }

                self.x += self.vx * dt;
                self.y += self.vy * dt;

                let scr = get_virtual_screen();
                let min_x = (scr.left + 48) as f32;
                let max_x = (scr.right - 48) as f32;
                let min_y = (scr.top + if hunting { 46 } else { 88 }) as f32;
                let max_y = (scr.bottom - 20) as f32;
                if self.x < min_x {
                    self.x = min_x;
                    self.vx = self.vx.abs().max(80.0);
                } else if self.x > max_x {
                    self.x = max_x;
                    self.vx = -self.vx.abs().max(80.0);
                }
                if self.y < min_y {
                    self.y = min_y;
                    self.vy = self.vy.abs().max(40.0);
                } else if self.y > max_y {
                    self.y = max_y;
                    self.vy = -self.vy.abs().max(60.0);
                }

                if self.vx.abs() > 10.0 {
                    self.facing_right = self.vx > 0.0;
                }

                if !matches!(self.pet_kind, PetKind::Fish | PetKind::Whale | PetKind::Dolphin)
                    && !self.border_only
                    && !self.fly_only
                    && !hunting
                    && !*cross_screen
                    && *search_perch_timer <= 0.0
                {
                    *search_perch_timer = self.rng.range(1.5, 4.0);
                    self.approach_perch(self_hwnd, true, true, claims);
                }
            }

            State::ApproachingPerch {
                hwnd,
                monitor,
                is_taskbar,
                hanging,
                target_x,
                target_y,
                offset_x,
                timeout,
            } => {
                *timeout -= dt;
                let hwnd_val = *hwnd;
                let tb = *is_taskbar;
                let hanging = *hanging;

                let rect = if hanging {
                    validate_hanging_ledge(self_hwnd, hwnd_val, *target_x as i32)
                } else {
                    validate_perch(self_hwnd, hwnd_val, tb, *target_x as i32)
                };
                let Some(rc) = rect else {
                    self.take_off_to_reperch();
                    return;
                };

                let safe_left = if tb { rc.left + 80 } else { rc.left + 44 };
                let safe_right = if tb { rc.right - 220 } else { rc.right - 155 };
                if safe_right <= safe_left {
                    self.take_off_to_reperch();
                    return;
                }
                *target_x = (rc.left as f32 + *offset_x).clamp(safe_left as f32, safe_right as f32);
                *target_y = rc.top as f32 + if hanging { LEDGE_HANG_DEPTH } else { 0.0 };

                let dx = *target_x - self.x;
                let dy = *target_y - self.y;
                let dist = dx.hypot(dy);

                if dist <= (if flight.is_some() { 3. } else { 10. }) {
                    if claims.iter().flatten().any(|claim| {
                        claim.hwnd == hwnd_val && (claim.x - *target_x).abs() < PERCH_SPACING
                    }) {
                        self.take_off_to_reperch();
                        return;
                    }
                    self.x = *target_x;
                    self.y = *target_y;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    if !tb {
                        self.last_title_monitor = Some(*monitor);
                    }
                    let final_offset = self.x - rc.left as f32;
                    if hanging {
                        self.y = rc.top as f32;
                        self.start_hanging(hwnd_val, final_offset, false);
                    } else {
                        self.chirp_timer = 0.9;
                        self.state =
                            self.make_perched_state(hwnd_val, tb, final_offset, rc.left, rc.top);
                    }
                    return;
                }

                if *timeout <= 0.0 {
                    self.take_off_to_reperch();
                    return;
                }

                let speed = if let Some(f) = flight {
                    (dist * 3.5).clamp(24., f.speed.max(165.) * 1.2)
                } else { (dist * 2.4).clamp(70.0, 230.0) };
                let dvx = (dx / dist) * speed;
                let dvy = (dy / dist) * speed;
                let steer = (dt * 6.0).min(1.0);
                self.vx += (dvx - self.vx) * steer;
                self.vy += (dvy - self.vy) * steer;

                self.x += self.vx * dt;
                self.y += self.vy * dt;

                if self.vx.abs() > 6.0 {
                    self.facing_right = self.vx > 0.0;
                }
            }

            State::Perched {
                hwnd,
                is_taskbar,
                offset_x,
                last_win_x,
                last_win_y,
                hidden,
                action,
                action_time,
                action_duration,
                walk_phase,
                look_cooldown,
                perch_timer,
            } => {
                let hwnd_val = *hwnd;
                let tb = *is_taskbar;

                let check_x = if local {
                    get_visual_rect(hwnd_val).map(|rc| rc.left + *offset_x as i32).unwrap_or(self.x as i32)
                } else { self.x as i32 };
                *hidden = false;
                let Some(rc) = validate_perch(self_hwnd, hwnd_val, tb, check_x) else {
                    if local && unsafe { crate::win32::IsWindow(hwnd_val) != 0 } {
                        *hidden = true;
                    } else if local || tb || matches!(self.pet_kind, PetKind::Spider) {
                        self.take_off_to_reperch();
                    } else {
                        self.start_fall();
                    }
                    return;
                };

                let win_dx = (rc.left - *last_win_x).abs();
                let win_dy = (rc.top - *last_win_y).abs();
                *last_win_x = rc.left;
                *last_win_y = rc.top;
                if !local && win_dx + win_dy > 95 {
                    self.take_off_to_reperch();
                    return;
                }

                let safe_left = (if tb { rc.left + 80 } else { rc.left + 44 }) as f32;
                let safe_right = (if tb { rc.right - 220 } else { rc.right - 155 }) as f32;
                if safe_right - safe_left < 30.0 {
                    if local { *hidden = true; return; }
                    self.take_off_to_reperch();
                    return;
                }

                *action_time += dt;
                let mut action_done = *action_time >= *action_duration;
                if let PerchAction::Spar { start, windup, contact, partner } = *action {
                    let partner_ready = claims.iter().flatten().any(|claim| {
                        claim.pet_hwnd == partner && claim.hwnd == hwnd_val && claim.sparring
                    });
                    if !action_done && partner_ready && self.food.is_none() {
                        *offset_x = spar_offset(*action_time, start, windup, contact);
                        self.x = (rc.left as f32 + *offset_x).clamp(safe_left, safe_right);
                        self.y = rc.top as f32;
                        return;
                    }
                    if action_done && partner_ready {
                        *offset_x = start.clamp(safe_left - rc.left as f32, safe_right - rc.left as f32);
                    }
                    *action = PerchAction::Idle;
                    *action_time = 0.0;
                    *action_duration = 1.5;
                    action_done = false;
                }

                // Priority: if food is on this perch, run over and eat it!
                let mut eating_food_now = false;
                if let Some(f) = self.food.as_mut().filter(|f| !f.crawling) {
                    let same_ledge = f.target_hwnd == Some(hwnd_val)
                        || (f.grounded && (f.y - rc.top as f32).abs() < 20.0);
                    if same_ledge {
                        eating_food_now = true;
                        let dx = f.x - (rc.left as f32 + *offset_x);
                        if dx.abs() > 24.0 {
                            let dir = if dx > 0.0 { 1.0 } else { -1.0 };
                            self.facing_right = dir > 0.0;
                            *action = PerchAction::Walk { dir, speed: 78.0 };
                            *offset_x += dir * 78.0 * dt;
                            *walk_phase += dt * 18.5;
                        } else {
                            self.facing_right = dx >= 0.0;
                            *action = PerchAction::Peck;
                            if f.grounded {
                                f.eat_progress += dt * 0.52;
                                if self.heart_timer <= 0.1 {
                                    self.heart_timer = 1.4;
                                }
                                if f.eat_progress >= 1.0 {
                                    self.food = None;
                                    self.heart_timer = 1.4;
                                    self.chirp_timer = 1.0;
                                    *action = PerchAction::Sing;
                                    *action_time = 0.0;
                                    *action_duration = 2.0;
                                }
                            }
                        }
                        action_done = false;
                    }
                }

                if !eating_food_now {
                match action {
                    PerchAction::Idle => {
                        *look_cooldown -= dt;
                        if *look_cooldown <= 0.0 {
                            self.facing_right = !self.facing_right;
                            *look_cooldown = self.rng.range(1.6, 3.8);
                        }
                    }
                    PerchAction::Walk { dir, speed } => {
                        self.facing_right = *dir > 0.0;
                        *offset_x += *dir * *speed * dt;
                        *walk_phase += dt * (*speed * 0.24);
                        let cur_x = rc.left as f32 + *offset_x;
                        if cur_x <= safe_left + 4.0 {
                            *offset_x = safe_left + 4.0 - rc.left as f32;
                            *dir = 1.0;
                            self.facing_right = true;
                        } else if cur_x >= safe_right - 4.0 {
                            *offset_x = safe_right - 4.0 - rc.left as f32;
                            *dir = -1.0;
                            self.facing_right = false;
                        }
                    }
                    PerchAction::Hop {
                        dir,
                        hops_left,
                        hop_phase,
                    } => {
                        self.facing_right = *dir > 0.0;
                        *hop_phase -= dt * 3.1;
                        *offset_x += *dir * 48.0 * dt;
                        let cur_x = rc.left as f32 + *offset_x;
                        if cur_x <= safe_left + 4.0 {
                            *offset_x = safe_left + 4.0 - rc.left as f32;
                            *dir = 1.0;
                        } else if cur_x >= safe_right - 4.0 {
                            *offset_x = safe_right - 4.0 - rc.left as f32;
                            *dir = -1.0;
                        }
                        if *hop_phase <= 0.0 {
                            if *hops_left > 1 {
                                *hops_left -= 1;
                                *hop_phase = 1.0;
                            } else {
                                *hop_phase = 0.0;
                                action_done = true;
                            }
                        }
                    }
                    PerchAction::Peck
                    | PerchAction::ChewBamboo
                    | PerchAction::Preen
                    | PerchAction::WingStretch
                    | PerchAction::Sing
                    | PerchAction::Sleep
                    | PerchAction::Spar { .. } => {}
                }
                }

                let clamped_x = (rc.left as f32 + *offset_x).clamp(safe_left, safe_right);
                *offset_x = clamped_x - rc.left as f32;
                self.x = clamped_x;
                self.y = rc.top as f32;

                if !local { *perch_timer -= dt; }
                let can_leave = !matches!(action, PerchAction::ChewBamboo) || action_done;
                let search_from_taskbar = tb && *perch_timer <= 0.0 && can_leave;
                if *perch_timer <= 0.0 && can_leave {
                    if tb {
                        *perch_timer = if self.pet_kind.has_bat_behavior() {
                            self.rng.range(55.0, 85.0)
                        } else {
                            self.rng.range(2.0, 5.0)
                        };
                    } else if !eating_food_now {
                        self.activate_perch_trick(self_hwnd);
                        return;
                    }
                }

                if action_done {
                    let prev = *action;
                    let (next_act, next_dur) =
                        self.choose_next_perch_action(prev, clamped_x, safe_left, safe_right);
                    if let State::Perched {
                        action,
                        action_time,
                        action_duration,
                        ..
                    } = &mut self.state
                    {
                        *action = next_act;
                        *action_time = 0.0;
                        *action_duration = next_dur;
                        if matches!(next_act, PerchAction::WingStretch) && !self.pet_kind.has_neck_display() {
                            self.chirp_timer = 0.9;
                        }
                    }
                }
                if search_from_taskbar {
                    self.approach_perch(self_hwnd, false, true, claims);
                }
            }
        }
    }

    pub fn render_params(&self) -> RenderParams {
        let (pose, hop_offset_y, action_time, walk_phase) = match &self.state {
            State::ScreenEdge { action, .. } => match *action {
                EdgeAction::BranchRest { .. } => (BirdPose::Perched, 0.0, 0.0, 0.0),
                EdgeAction::Approach { phase } => (BirdPose::Walking, 0.0, 0.0, phase),
                EdgeAction::Climb { phase, .. } => (BirdPose::Climbing, 0.0, 0.0, phase),
                EdgeAction::AcrossTop { phase } => {
                    if self.pet_kind.has_bat_behavior() {
                        (BirdPose::Hanging, 0.0, 1.4 + phase.sin() * 0.24, phase)
                    } else {
                        (BirdPose::Climbing, 0.0, 0.0, phase)
                    }
                }
                EdgeAction::FlyToRope => (BirdPose::Flying, 0.0, 0.0, 0.0),
                EdgeAction::Swing { elapsed } => (BirdPose::Hanging, 0.0, elapsed, 0.0),
            },
            State::Flying { .. } | State::ApproachingPerch { .. } => (BirdPose::Flying, 0.0, 0.0, 0.0),
            State::DropJump(jump) => (BirdPose::Flying, 0.0, jump.elapsed, 0.0),
            State::EdgeLeap(leap) => (BirdPose::Flying, 0.0, leap.elapsed, 0.0),
            State::EdgeBranch { rest, .. } => (
                if rest.is_some() { BirdPose::Perched } else { BirdPose::Flying }, 0.0, 0.0, 0.0
            ),
            State::Dragged => (BirdPose::Dragged, 0.0, 0.0, 0.0),
            State::Falling { start_y, floor_y, .. } => {
                let progress = ((self.y - start_y) / (floor_y - start_y).max(1.0)).clamp(0.0, 1.0);
                (BirdPose::Falling, 0.0, progress, 0.0)
            }
            State::Recovering { .. } => (BirdPose::Fainted, 0.0, 0.0, 0.0),
            State::SilkSwing { elapsed, .. } => (BirdPose::SilkSwing, 0.0, *elapsed, 0.0),
            State::Hanging { elapsed, .. } => (BirdPose::Hanging, 0.0, *elapsed, 0.0),
            State::CarryingPet { carrier, elapsed, .. } => {
                if *carrier {
                    let phase = (*elapsed - 0.78).clamp(0.0, 2.42) * 16.0;
                    (BirdPose::CarryingPet, 0.0, *elapsed, phase)
                } else {
                    let pose = if *elapsed < 0.48 { BirdPose::Walking } else { BirdPose::RidingPet };
                    (pose, 0.0, *elapsed, *elapsed * 18.0)
                }
            }
            State::GroundSpar { elapsed, .. } => (BirdPose::Sparring, 0.0, *elapsed, 0.0),
            State::ChewingBone { elapsed } => (BirdPose::ChewingBone, 0.0, *elapsed, 0.0),
            State::TuggingBone { elapsed, .. } => (BirdPose::TuggingBone, 0.0, *elapsed, 0.0),
            State::PandaStanding { elapsed } => (BirdPose::StandingUpright, 0.0, *elapsed / PANDA_STAND_DURATION, 0.0),
            State::SkeletonDig { elapsed } => (BirdPose::Foraging, 0.0, (*elapsed / SKELETON_DIG_DURATION).clamp(0.0, 1.0), 0.0),
            State::GroundForage { elapsed } => (BirdPose::Foraging, 0.0, *elapsed, 0.0),
            State::Grounded { walk_phase, chew_time, .. } => {
                if self.pet_kind.can_fly() && self.food.is_none() {
                    (BirdPose::Perched, 0.0, 0.0, 0.0)
                } else if self.pet_kind == PetKind::Dog && self.food.as_ref().is_some_and(|food| food.eat_progress > 0.0) {
                    (BirdPose::ChewingBone, 0.0, self.anim_time, 0.0)
                } else if let Some(worm) = self.food.as_ref().filter(|food| food.crawling && food.target_hwnd.is_none() && food.eat_progress > 0.0) {
                    (BirdPose::Pecking, 0.0, worm.eat_progress / 1.25, *walk_phase)
                } else if let Some(time) = chew_time {
                    (BirdPose::ChewingBamboo, 0.0, *time, 0.0)
                } else {
                    let pose = BirdPose::Walking;
                    (pose, 0.0, 0.0, *walk_phase)
                }
            }
            State::Climbing { stage, walk_phase, .. } => {
                let pose = match stage {
                    ClimbStage::Approach | ClimbStage::Cross => BirdPose::Walking,
                    ClimbStage::Mount { .. } | ClimbStage::Ascend => BirdPose::Climbing,
                };
                (pose, 0.0, 0.0, *walk_phase)
            }
            State::Cycling { floor_y, elapsed, pedal_phase, .. } => {
                let pose = if self.y >= *floor_y { BirdPose::Cycling } else { BirdPose::Flying };
                (pose, 0.0, *elapsed, *pedal_phase)
            }
            State::Perched {
                action,
                action_time,
                walk_phase,
                ..
            } => match action {
                PerchAction::Idle => (BirdPose::Perched, 0.0, *action_time, *walk_phase),
                PerchAction::Walk { .. } => (BirdPose::Walking, 0.0, *action_time, *walk_phase),
                PerchAction::Hop { hop_phase, .. } => {
                    let hop_y = if *hop_phase > 0.0 {
                        (*hop_phase * std::f32::consts::PI).sin() * 12.0
                    } else {
                        0.0
                    };
                    (BirdPose::Perched, hop_y, *action_time, *walk_phase)
                }
                PerchAction::Peck => (BirdPose::Pecking, 0.0, *action_time, *walk_phase),
                PerchAction::ChewBamboo => (BirdPose::ChewingBamboo, 0.0, *action_time, *walk_phase),
                PerchAction::Preen => (BirdPose::Preening, 0.0, *action_time, *walk_phase),
                PerchAction::WingStretch => (BirdPose::WingStretch, 0.0, *action_time, *walk_phase),
                PerchAction::Sing => (BirdPose::Singing, 0.0, *action_time, *walk_phase),
                PerchAction::Sleep => (BirdPose::Sleeping, 0.0, *action_time, *walk_phase),
                PerchAction::Spar { .. } => (BirdPose::Sparring, 0.0, *action_time, *walk_phase),
            },
        };

        let tilt_rad = if self.pet_kind == PetKind::Fish && self.vx == 0. && self.vy != 0. {
            self.vy.signum() * std::f32::consts::FRAC_PI_2
        } else if matches!(pose, BirdPose::Flying) {
            let spd = self.vx.abs().max(40.0);
            (self.vy / spd).atan() * 0.45
        } else {
            0.0
        };

        let swimming_in_sea = matches!(self.edge_style, Style::Snow | Style::Beach)
            && !matches!(pose, BirdPose::Dragged | BirdPose::Falling | BirdPose::Climbing | BirdPose::Flying)
            && !matches!(
                self.pet_kind,
                PetKind::SnowyOwl | PetKind::Whale | PetKind::Seagull | PetKind::Pelican | PetKind::Dolphin
            )
            && {
                let work = edge::work_area(self.x.round() as i32, self.y.round() as i32);
                self.y >= work.bottom as f32 - 14.0
            };

        RenderParams {
            primate_variant: self.primate_variant,
            roll_angle: self.roll_elapsed.filter(|_| pose != BirdPose::Dragged).map_or(0.0, |elapsed| {
                let t = elapsed / ROLL_DURATION;
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                dir * std::f32::consts::TAU * t * t * (3.0 - 2.0 * t)
            }),
            tricycle: matches!(self.state, State::Cycling { tricycle: true, .. }),
            pet_kind: self.pet_kind,
            pose,
            facing_right: self.facing_right,
            tree_climb: match self.state {
                State::ScreenEdge { work, action: EdgeAction::Climb { .. }, .. } =>
                    Some((self.edge_style, self.y - FOOT_Y - work.top as f32)),
                _ => None,
            },
            anim_time: self.anim_time,
            forest_stroke: (self.forest_scene && pose == BirdPose::Flying
                && forest_flight(self.pet_kind).is_some()).then_some(self.wing_amplitude),
            flap_phase: self.flap_phase,
            action_time,
            walk_phase,
            blink: self.blink_duration > 0.0,
            chirp_timer: self.chirp_timer,
            heart_timer: self.heart_timer,
            hop_offset_y,
            tilt_rad,
            silk_anchor: if let State::SilkSwing { anchor_x, anchor_y, .. } = self.state {
                Some((CANVAS_SIZE as f32 * 0.5 + anchor_x - self.x, FOOT_Y + anchor_y - self.y))
            } else {
                None
            },
            ledge_throw_time: self.ledge_throw.as_ref().map(|throw| throw.time).filter(|&time| time < 0.34),
            palette_idx: self.palette_idx,
            swimming_in_sea,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_flyers_slow_down_and_reach_the_branch() {
        let work = get_work_area();
        edge::set_areas(vec![(work, work)]);
        let branch = edge::branches()[0];
        for kind in PetKind::FOREST.into_iter().filter(|k| k.can_fly()) {
            let mut pet = Bird::new_with_options(1, kind, false, 0);
            pet.forest_scene = true;
            pet.set_edge_style(Style::Mossy);
            pet.x = branch.x as f32 + 210.;
            pet.y = branch.y as f32 - 55.;
            pet.state = State::EdgeBranch { branch, rest: None };
            let mut previous = f32::INFINITY;
            for _ in 0..300 {
                pet.tick(1. / 60., std::ptr::null_mut(), &[]);
                if matches!(pet.state, State::EdgeBranch { rest: Some(_), .. }) { break; }
                let speed = pet.vx.hypot(pet.vy);
                assert!(speed <= previous + 0.01, "{kind:?}");
                assert!(pet.render_params().forest_stroke.is_some());
                previous = speed;
            }
            assert!(previous < 25., "{kind:?}");
            assert_eq!((pet.x, pet.y), (branch.x as f32, branch.y as f32));
        }
        edge::set_areas(Vec::new());
    }

    #[test]
    fn birds_stay_on_branch_until_drag_and_search_immediately() {
        let work = get_work_area();
        edge::set_areas(vec![(work, work)]);
        let hwnd = std::ptr::null_mut();
        let branch = edge::branches()[0];
        for kind in [PetKind::Bird, PetKind::Eagle, PetKind::Duck, PetKind::Owl] {
            let mut pet = Bird::new_with_options(0, kind, false, 0);
            pet.set_edge_style(Style::Mossy);
            pet.x = branch.x as f32;
            pet.y = branch.y as f32;
            pet.state = State::EdgeBranch { branch, rest: Some(0.01) };
            pet.hunt_timer = 0.0;
            for _ in 0..1200 {
                pet.tick(0.05, hwnd, &[]);
            }
            assert_eq!(pet.render_params().pose, BirdPose::Perched);
            pet.start_drag(branch.x, branch.y);
            pet.update_drag(branch.x + 2, branch.y);
            pet.end_drag(hwnd, &[]);
            assert!(matches!(pet.state, State::DropJump(_)));
            for _ in 0..16 { pet.tick(0.05, hwnd, &[]); }
            assert!(matches!(pet.state, State::EdgeBranch { .. } | State::Perched { .. }));
        }
        edge::set_areas(Vec::new());
    }

    #[test]
    fn drag_release_uses_each_species_landing_behavior() {
        let work = get_work_area();
        let hwnd = std::ptr::null_mut();
        let x = work.left + work.width() / 2;
        let y = work.bottom - 1;
        for &kind in crate::render::PET_KINDS {
            let mut pet = Bird::new_with_options(1, kind, false, 0);
            pet.x = x as f32;
            pet.y = y as f32;
            pet.start_drag(x, y);
            pet.end_drag(hwnd, &[]);
            if matches!(kind, PetKind::Fish | PetKind::Ghost | PetKind::Whale | PetKind::Dolphin) {
                assert!(matches!(pet.state, State::Flying { .. }), "{kind:?}");
                continue;
            }
            let State::DropJump(jump) = pet.state else { panic!("{kind:?}") };
            assert!(matches!(jump.landing, Landing::Floor));
            assert!(jump.point(0.5).1 < y as f32);
            for _ in 0..5 {pet.tick(0.05, hwnd, &[]);}
            assert!(matches!(pet.state, State::Grounded { .. }), "{kind:?}");
        }
    }

    #[test]
    fn fly_only_resumes_after_drop_jump() {
        let work = get_work_area();
        let hwnd = std::ptr::null_mut();
        let mut pet = Bird::new_with_options(1, PetKind::Bird, true, 0);
        let x = work.left + work.width() / 2;
        let y = work.bottom - 1;
        pet.x = x as f32;
        pet.y = y as f32;
        pet.start_drag(x, y);
        pet.end_drag(hwnd, &[]);
        assert!(matches!(pet.state, State::DropJump(_)));
        for _ in 0..5 { pet.tick(0.05, hwnd, &[]); }
        assert!(matches!(pet.state, State::Flying { .. }));
    }

    #[test]
    fn drop_reserves_branch_and_reselects_if_it_disappears() {
        let work = get_work_area();
        edge::set_areas(vec![(work, work)]);
        let branch = edge::branches_in(work).next().unwrap();
        let hwnd = std::ptr::null_mut();
        let drop_pet = |claims: &[Option<PerchClaim>]| {
            let mut pet = Bird::new_with_options(1, PetKind::Goat, false, 0);
            pet.set_edge_style(Style::Mossy);
            pet.x = branch.x as f32;
            pet.y = branch.y as f32 + 25.;
            pet.start_drag(branch.x, branch.y);
            pet.end_drag(hwnd, claims);
            pet
        };
        let mut first = drop_pet(&[]);
        let claim = first.perch_claim(hwnd);
        assert_eq!(claim.unwrap().branch, Some(branch));
        let next = drop_pet(&[claim]);
        assert_ne!(next.perch_claim(hwnd).unwrap().branch, Some(branch));
        edge::set_areas(Vec::new());
        let State::DropJump(jump) = first.state else { panic!("expected a jump to the branch") };
        let duration = jump.duration;
        for _ in 0..=(duration / 0.05).ceil() as usize {
            first.tick(0.05, hwnd, &[]);
        }
        assert_ne!(first.perch_claim(hwnd).unwrap().branch, Some(branch));
    }

    #[test]
    fn closed_window_starts_immediate_search_instead_of_falling() {
        let hwnd = std::ptr::null_mut();
        let mut pet = Bird::new_with_options(1, PetKind::Bird, false, 0);
        pet.state = pet.make_perched_state(hwnd, false, 100.0, 0, 100);
        pet.tick(0.05, hwnd, &[]);
        assert!(matches!(pet.state, State::Flying { search_perch_timer: 0.0, .. }));
    }

    #[test]
    fn flying_pets_land_on_different_edge_branches() {
        let work = get_work_area();
        edge::set_areas(vec![(work, work)]);
        let hwnd = std::ptr::null_mut();
        let mut claims = [None, None];
        for (index, kind) in [PetKind::Butterfly, PetKind::Eagle].into_iter().enumerate() {
            let mut pet = Bird::new_with_options(index as u64, kind, false, 0);
            pet.set_edge_style(Style::Mossy);
            pet.x = (work.left + 110) as f32;
            pet.y = (work.top + work.height() / 3) as f32;
            assert!(pet.seek_edge_branch(&claims));
            for _ in 0..160 {
                pet.tick(0.06, hwnd, &claims);
                if pet.render_params().pose == BirdPose::Perched {
                    break;
                }
            }
            assert_eq!(pet.render_params().pose, BirdPose::Perched);
            let claim = pet.perch_claim(hwnd).unwrap();
            let branch = claim.branch.unwrap();
            assert_eq!((pet.x, pet.y), (branch.x as f32, branch.y as f32));
            assert!(!claims.iter().flatten().any(|other| other.branch == Some(branch)));
            claims[index] = Some(claim);
        }
        edge::set_areas(Vec::new());
    }

    #[test]
    fn edge_leap_lifts_off_and_lands_at_the_title_bar() {
        let leap = EdgeLeap {
            target: PerchTarget {
                hwnd: std::ptr::null_mut(), rect: RECT::default(), safe_left: 0, safe_right: 0,
                y: 0, is_taskbar: false, hanging: false, monitor: 0,
            },
            offset_x: 0,
            start: (21.0, 96.0),
            elapsed: 0.0,
            duration: 0.5,
        };
        for landing in [(180.0, 76.0), (180.0, 219.0)] {
            assert_eq!(leap.point(landing, 0.0), leap.start);
            assert!(leap.point(landing, 0.1).1 < leap.start.1);
            assert_eq!(leap.point(landing, 1.0), landing);
        }
    }

    #[test]
    fn ground_climbers_reach_a_branch_then_return_to_the_floor() {
        let work = RECT { left: 0, top: 0, right: 980, bottom: 720 };
        edge::set_areas(vec![(work, work)]);
        let hwnd = std::ptr::null_mut();
        for kind in [PetKind::Goat, PetKind::Cat, PetKind::Rabbit, PetKind::Dog, PetKind::Fox, PetKind::MonitorLizard] {
            for right in [false, true] {
                let mut pet = Bird::new_with_options(0, kind, false, 0);
                pet.set_edge_style(Style::Mossy);
                pet.x = edge::screen_x(work, right, 85.);
                pet.y = 719.;
                pet.state = State::Grounded { search_delay: 0., walk_phase: 0., chew_time: None };
                pet.start_screen_edge(work, right);
                let mut rested = false;
                let mut climbed = false;
                for _ in 0..750 {
                    let State::ScreenEdge { work, right, action } = pet.state else { break };
                    match action {
                        EdgeAction::Climb { descending: false, .. } => {
                            assert!(pet.render_params().tree_climb.is_some());
                            climbed = true;
                        }
                        EdgeAction::BranchRest { branch, .. } => {
                            assert_eq!(pet.perch_claim(hwnd).unwrap().branch, Some(branch));
                            rested = true;
                        }
                        _ => {}
                    }
                    pet.advance_screen_edge(work, right, action, 0.033, &[]);
                }
                assert!(climbed && rested && matches!(pet.state, State::Grounded { .. }), "{kind:?}");
                assert_eq!(pet.y, 719.);
            }
        }
        edge::set_areas(Vec::new());
    }

    #[test]
    fn goat_climb_cycle_has_visible_motion() {
        let pet = Bird::new_with_options(0, PetKind::Goat, false, 0);
        let mut frames = Vec::new();
        for i in 0..6 {
            let mut p = pet.render_params();
            p.pose = BirdPose::Climbing;
            p.walk_phase = i as f32 * std::f32::consts::TAU / 6.;
            p.facing_right = true;
            let mut frame = vec![0; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
            crate::render::render_bird(&mut frame, &p);
            assert!(frame.chunks_exact(4).any(|pix| pix[3] > 128));
            frames.push(frame);
        }
        assert!(frames.windows(2).all(|pair| pair[0] != pair[1]));
        if std::env::var_os("GOAT_PREVIEW").is_some() {
            std::fs::write("goat.bgra", frames.concat()).unwrap();
        }
    }

    #[test]
    fn screen_edge_climbers_cross_the_top_and_descend_the_opposite_side() {
        let work = get_work_area();
        edge::set_areas(vec![(work, work)]);
        let floor = (work.bottom - 1) as f32;
        for (index, kind) in [PetKind::Monkey, PetKind::Panda, PetKind::Snake, PetKind::Spider]
            .into_iter().enumerate()
        {
            let mut pet = Bird::new_with_options(index as u64, kind, false, 0);
            pet.set_edge_style(Style::Mossy);
            let right = index % 2 == 1;
            pet.x = edge::screen_x(work, right, 41.0);
            pet.y = floor;
            pet.start_screen_edge(work, true);
            let mut top_frames = 0;
            for _ in 0..(work.width() + work.height() + 300) {
                let State::ScreenEdge { work, right, action } = pet.state else { break };
                pet.advance_screen_edge(work, right, action, 0.06, &[]);
                if pet.hangs_under_top_vine() {
                    top_frames += 1;
                }
            }
            assert!(top_frames > 10, "{kind:?}");
            assert!(matches!(pet.state, State::Grounded { .. }), "{kind:?}");
            assert_eq!(pet.y, floor);
            assert_eq!(pet.facing_right, right);
            assert!((pet.x - edge::screen_x(work, !right, 0.0)).abs() < 55.0);
        }
    }

    #[test]
    fn screen_edge_bat_hangs_from_the_selected_rope() {
        check_screen_edge_swing(PetKind::Bat);
    }

    fn check_screen_edge_swing(kind: PetKind) {
        let work = get_work_area();
        edge::set_areas(vec![(work, work)]);
        let mut pet = Bird::new_with_options(1, kind, false, 0);
        pet.set_edge_style(Style::Hemp);
        pet.x = work.left as f32 + SWING_ANCHOR.0;
        pet.y = work.top as f32 + 120.0;
        pet.start_screen_edge(work, true);
        pet.advance_screen_edge(work, false, EdgeAction::FlyToRope, 0.06, &[]);
        assert_eq!(pet.render_params().pose, BirdPose::Hanging);
        for _ in 0..30 {
            let State::ScreenEdge { work, right, action } = pet.state else {
                panic!("bat left the rope before finishing its swing");
            };
            pet.advance_screen_edge(work, right, action, 0.06, &[]);
            let (anchor, grip, style) = pet.edge_swing_line().unwrap();
            assert_eq!(style, Style::Hemp);
            assert!(((grip.0 - anchor.0).hypot(grip.1 - anchor.1) - EDGE_ROPE_LENGTH).abs() < 1.0);
        }
        while let State::ScreenEdge { work, right, action: action @ EdgeAction::Swing { .. } } = pet.state {
            pet.advance_screen_edge(work, right, action, 0.06, &[]);
        }
        assert!(pet.edge_swing_line().is_none());
        assert!(matches!(pet.state, State::ScreenEdge { action: EdgeAction::AcrossTop { .. }, .. }));
        let start_x = pet.x;
        for _ in 0..5 {
            let State::ScreenEdge { work, right, action } = pet.state else { panic!("bat left top vine early") };
            pet.advance_screen_edge(work, right, action, 0.06, &[]);
        }
        assert!(pet.x > start_x + 30.0);
        pet.set_edge_style(Style::Off);
        assert!(matches!(pet.state, State::Flying { .. }));
    }

    #[test]
    fn roll_is_available_for_every_character_except_snake() {
        for &kind in crate::render::PET_KINDS {
            let mut pet = Bird::new_with_options(1, kind, false, 0);
            pet.start_roll();
            assert_eq!(pet.roll_elapsed.is_some(), kind != PetKind::Snake, "{kind:?}");
            let hwnd = std::ptr::null_mut();
            pet.tick(0.06, hwnd, &[]);
            assert_eq!(pet.render_params().roll_angle != 0.0, kind != PetKind::Snake);
            for _ in 0..14 {
                pet.tick(0.06, hwnd, &[]);
            }
            assert_eq!(pet.render_params().roll_angle, 0.0, "{kind:?}");
        }
    }

    #[test]
    fn ghost_fades() {
        let ghost = Bird::new_with_options(1, PetKind::Ghost, false, 0);
        let mut params = ghost.render_params();
        let mut frame = vec![0; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
        crate::render::render_bird(&mut frame, &params);
        let solid_alpha = frame.chunks_exact(4).map(|pixel| pixel[3]).max().unwrap();
        assert_eq!(solid_alpha, 255);
        params.anim_time = 8.55;
        crate::render::render_bird(&mut frame, &params);
        let faint_alpha = frame.chunks_exact(4).map(|pixel| pixel[3]).max().unwrap();
        assert!((1..80).contains(&faint_alpha));
    }

    #[test]
    fn panda_pedals_a_bicycle_and_returns_to_walking() {
        let mut panda = Bird::new_with_options(1, PetKind::Panda, false, 0);
        let work = get_work_area();
        panda.x = (work.left + 150) as f32;
        panda.y = (work.bottom - 1) as f32;
        panda.facing_right = true;
        panda.start_cycling(false);
        assert_eq!(panda.render_params().pose, BirdPose::Cycling);

        let start_x = panda.x;
        let hwnd = std::ptr::null_mut();
        panda.tick(0.06, hwnd, &[]);
        assert!(panda.x > start_x);
        assert!(panda.render_params().walk_phase > 0.0);
        for _ in 0..117 {
            panda.tick(0.06, hwnd, &[]);
        }
        assert_eq!(panda.render_params().pose, BirdPose::Walking);
    }

    #[test]
    fn dogs_tug_one_bone_and_winner_resumes_chewing() {
        let mut owner = Bird::new_with_options(1, PetKind::Dog, false, 0);
        let mut challenger = Bird::new_with_options(2, PetKind::Dog, false, 0);
        let work = get_work_area();
        owner.x = (work.left + 160) as f32;
        challenger.x = owner.x + 85.0;
        owner.y = (work.bottom - 1) as f32;
        challenger.y = owner.y;
        owner.hunt_timer = 0.0;
        owner.rng = Rng(1);
        let owner_hwnd = 1 as HWND;
        let challenger_hwnd = 2 as HWND;
        owner.tick(0.06, owner_hwnd, &[]);
        assert_eq!(owner.render_params().pose, BirdPose::ChewingBone);
        assert!(owner.food_render_info().is_some());

        assert!((0..32).any(|_| owner.try_start_bone_tug(owner_hwnd, &mut challenger, challenger_hwnd)));
        assert_eq!(owner.render_params().pose, BirdPose::TuggingBone);
        assert_eq!(challenger.render_params().pose, BirdPose::TuggingBone);
        assert!(owner.food_render_info().is_some());
        assert!(challenger.food_render_info().is_none());

        for _ in 0..50 {
            owner.tick(0.06, owner_hwnd, &[challenger.perch_claim(challenger_hwnd)]);
            challenger.tick(0.06, challenger_hwnd, &[owner.perch_claim(owner_hwnd)]);
        }
        assert_eq!([&owner, &challenger].into_iter().filter(|dog|
            dog.render_params().pose == BirdPose::ChewingBone && dog.food_render_info().is_some()
        ).count(), 1);
    }

    #[test]
    fn chicken_digs_up_chases_and_eats_ground_worm() {
        let mut chicken = Bird::new_with_options(1, PetKind::Chicken, false, 0);
        let work = get_work_area();
        chicken.x = (work.left + 150) as f32;
        chicken.y = (work.bottom - 1) as f32;
        chicken.facing_right = true;
        chicken.hunt_timer = 0.0;
        let hwnd = std::ptr::null_mut();

        chicken.tick(0.06, hwnd, &[]);
        assert_eq!(chicken.render_params().pose, BirdPose::Foraging);
        while matches!(chicken.state, State::GroundForage { .. }) {
            chicken.tick(0.06, hwnd, &[]);
        }

        let start_x = chicken.x;
        let worm_x = chicken.food.as_ref().unwrap().x;
        chicken.tick(0.06, hwnd, &[]);
        assert!(chicken.x > start_x);
        assert!(chicken.food.as_ref().unwrap().x > worm_x);
        for _ in 0..40 {
            chicken.tick(0.06, hwnd, &[]);
        }
        assert!(chicken.food.is_none());
        assert!(chicken.heart_timer > 0.0 || chicken.hunt_timer > 8.0);
    }

    #[test]
    fn two_monkeys_carry_then_return_to_the_ground() {
        let mut rider = Bird::new_with_options(1, PetKind::Monkey, false, 0);
        let mut carrier = Bird::new_with_options(2, PetKind::Monkey, false, 0);
        let work = get_work_area();
        rider.x = (work.left + 150) as f32;
        carrier.x = rider.x + 50.0;
        let floor = (work.bottom - 1) as f32;
        rider.y = floor;
        carrier.y = floor;
        rider.rng = Rng(1);
        let rider_hwnd = 1 as HWND;
        let carrier_hwnd = 2 as HWND;

        assert!((0..32).any(|_| rider.try_start_carry(rider_hwnd, &mut carrier, carrier_hwnd)));
        let start = carrier.x;
        for step in 1..=64 {
            let rider_claim = rider.perch_claim(rider_hwnd);
            carrier.tick(0.06, carrier_hwnd, &[rider_claim]);
            rider.tick(0.06, rider_hwnd, &[carrier.perch_claim(carrier_hwnd)]);
            if step == 28 {
                assert_eq!(rider.render_params().pose, BirdPose::RidingPet);
                assert!(rider.y < floor - 25.0);
                assert!((rider.x - carrier.x).abs() < 10.0);
                assert!((carrier.x - start).abs() > 30.0);
            }
        }
        assert_eq!(rider.y, floor);
        assert!(matches!(rider.state, State::Grounded { .. }));
        assert!(matches!(carrier.state, State::Grounded { .. }));
    }

    #[test]
    fn nearby_grounded_monkeys_spar_and_resume_walking() {
        let mut left = Bird::new_with_options(1, PetKind::Monkey, false, 0);
        let mut right = Bird::new_with_options(2, PetKind::Monkey, false, 0);
        let work = get_work_area();
        left.x = (work.left + 100) as f32;
        right.x = left.x + 70.0;
        left.y = (work.bottom - 1) as f32;
        right.y = left.y;
        let left_hwnd = 1 as HWND;
        let right_hwnd = 2 as HWND;

        assert!(left.try_start_spar(left_hwnd, &mut right, right_hwnd));
        assert!(left.facing_right && !right.facing_right);
        assert_eq!(left.render_params().pose, BirdPose::Sparring);
        assert_eq!(right.render_params().pose, BirdPose::Sparring);

        for tick in 1..=31 {
            let left_claim = left.perch_claim(left_hwnd);
            let right_claim = right.perch_claim(right_hwnd);
            left.tick(0.06, left_hwnd, &[right_claim]);
            right.tick(0.06, right_hwnd, &[left_claim]);
            if tick == 15 {
                assert!((right.x - left.x - 44.0).abs() < 1.0);
            }
        }

        assert_eq!(left.render_params().pose, BirdPose::Walking);
        assert_eq!(right.render_params().pose, BirdPose::Walking);
        assert!(!left.try_start_spar(left_hwnd, &mut right, right_hwnd));
    }

    #[test]
    fn dragged_fish_swims_gradually_back_and_can_use_window_seams() {
        let work = RECT { left: 0, right: 1200, top: 0, bottom: 800 };
        edge::set_areas(vec![(work, work)]);
        let seam_rect = RECT { left: 588, right: 612, top: 0, bottom: 800 };
        edge::set_fish_seams(vec![edge::FishSeam { work, rect: seam_rect, horizontal: false }]);
        let hwnd = std::ptr::null_mut();

        let mut fish = Bird::new_in_work_area(7, PetKind::Fish, false, 0, work);
        // Drag into the interior of a window (near the vertical seam at x = 600, far from outer borders).
        fish.x = 520.0;
        fish.y = 400.0;
        fish.start_drag(520, 400);
        fish.end_drag(hwnd, &[]);

        // Single tick moves gradually (<= 10px), never teleporting straight to the seam or border.
        fish.tick(0.05, hwnd, &[]);
        let moved = (fish.x - 520.0).hypot(fish.y - 400.0);
        assert!(moved > 1.0 && moved < 6.0, "expected gradual swim, moved {moved}");

        // After swimming across ~80px at ~52px/s, fish reaches and enters the vertical seam at x = 600.
        for _ in 0..45 {
            fish.tick(0.05, hwnd, &[]);
        }
        assert!(fish.fish_seam.is_some(), "expected fish to enter the vertical window seam");
        assert!((fish.x - 600.0).abs() < 6.0, "expected fish centered in seam, x = {}", fish.x);
        assert!(fish.facing_right, "vertical seam fish must keep facing_right=true so 90-deg rotation faces travel direction");
        edge::set_fish_seams(Vec::new());
    }

    #[test]
    fn new_in_work_area_spawns_on_requested_monitor() {
        let secondary = RECT { left: 1920, right: 3840, top: 0, bottom: 1040 };
        let pet = Bird::new_in_work_area(3, PetKind::Fish, false, 1, secondary);
        assert!((secondary.left as f32..=secondary.right as f32).contains(&pet.x));
        assert!((secondary.top as f32..=secondary.bottom as f32).contains(&pet.y));
    }

    #[test]
    fn forest_owl_and_eagle_flap_and_cross_screen() {
        let scr = get_virtual_screen();
        let hwnd = std::ptr::null_mut();
        for kind in [PetKind::Owl, PetKind::Eagle] {
            let mut pet = Bird::new_with_options(11, kind, false, 0);
            pet.forest_scene = true;
            pet.x = (scr.left + 120) as f32;
            pet.y = (scr.top + 220) as f32;
            assert!(pet.start_forest_cross_flight(), "{kind:?} should start cross-screen flight");
            assert!(matches!(pet.state, State::Flying { cross_screen: true, .. }));

            let mut min_stroke = f32::INFINITY;
            let mut frames = Vec::new();
            for step in 0..40 {
                pet.tick(1. / 30., hwnd, &[]);
                let params = pet.render_params();
                assert_eq!(params.pose, BirdPose::Flying, "{kind:?}");
                let stroke = params.forest_stroke.expect("forest_stroke active");
                min_stroke = min_stroke.min(stroke);
                if step % 6 == 0 {
                    let mut buf = vec![0u8; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
                    crate::render::render_bird(&mut buf, &params);
                    frames.push(buf);
                }
            }
            assert!(min_stroke >= 0.55, "{kind:?} wing amplitude too low during cruise: {min_stroke}");
            assert!(pet.x > (scr.left + 220) as f32, "{kind:?} should fly across screen, x={}", pet.x);
            assert!(frames.windows(2).any(|pair| pair[0] != pair[1]), "{kind:?} wing animation should change pixels");
        }
    }
}
