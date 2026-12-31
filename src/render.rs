pub const CANVAS_SIZE: i32 = 88;
#[path = "render/climb.rs"]
mod climb;
mod fish;
mod skeleton;
mod bee;
mod horse;
mod farm;
mod graveyard;
mod space;
mod snow;
mod beach;
pub use fish::{fish_clearance, FISH_COUNT};
#[path = "render/edge.rs"]
mod edge;
pub use edge::render_horizontal_edge;
pub use edge::{
    draw_seaweed_bubbles, draw_snow_lights, render_beach_horizontal_seam, render_beach_seam,
    render_beach_side_window, render_beach_window_top,
    render_cyberpunk_horizontal_seam, render_cyberpunk_seam, render_cyberpunk_side_window,
    render_cyberpunk_window_top, render_farm_horizontal_seam, render_farm_seam,
    render_farm_side_window, render_farm_window_top, render_graveyard_horizontal_seam,
    render_seam_junction, render_graveyard_seam, render_graveyard_side_window, render_graveyard_window_top,
    render_meadow_horizontal_seam, render_meadow_seam, render_meadow_side_window,
    render_meadow_window_top, render_seaweed_horizontal_seam, render_seaweed_seam,
    render_seaweed_side_window, render_seaweed_window_top, render_snow_horizontal_seam,
    render_snow_cloud_strip, render_snow_sea_bottom_with_lights, render_snow_seam,
    render_snow_side_window, render_snow_window_top, render_space_horizontal_seam,
    render_space_seam, render_space_side_window, render_space_window_top,
    seaweed_bubbles_for_strip, SeaweedBubble, SnowCloudRegion, SnowLight,
};
pub use edge::{render_tree, render_link, render_edge, render_edge_swing, render_top_edge, render_fallen_decoration, render_vine_insect, twig_tip, VineInsectKind, DECORATION_SIZE};
/// Y coordinate inside the 88x88 canvas where the pet's feet/belly touch the perch ledge.
pub const FOOT_Y: f32 = 81.0;
pub const SIDE_CLIMB_REACH: i32 = 20;

pub const FOOD_SIZE: i32 = 36;
pub const FOOD_FOOT_Y: f32 = 31.0;
pub const NECK_DISPLAY_DURATION: f32 = 2.4;
pub const LEDGE_HANG_DEPTH: f32 = 43.0;
pub const BANANA_WINDUP: f32 = 0.32;
pub const BANANA_RELEASE_X: f32 = 24.0;
pub const BANANA_RELEASE_Y: f32 = 31.0;
pub const GOAT_SPARRING_IMPACT: f32 = 0.92;
pub const BAMBOO_CHEW_DURATION: f32 = 3.2;

pub enum FoodAppearance {
    Treat(PetKind),
    Worm { age: f32, facing_right: bool },
    ThrownBanana { angle: f32 },
    ThrownBamboo { angle: f32 },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PetKind {
    Bird = 0,
    Eagle = 1,
    Duck = 2,
    Chicken = 3,
    Dog = 4,
    Snake = 5,
    Pterodactyl = 6,
    TRex = 7,
    Cat = 8,
    Rabbit = 9,
    Panda = 10,
    Dragon = 11,
    Owl = 13,
    Spider = 14,
    // Value 15 was used by the removed ladybug character.
    Worm = 16,
    Butterfly = 18,
    Rooster = 19,
    Chick = 20,
    // Values 21 and 22 are reserved for removed characters in saved settings.
    MonitorLizard = 23,
    Fox = 24,
    Bat = 25,
    Monkey = 26,
    Goat = 27,
    Ghost = 31,
    Fish = 33,
    Skeleton = 34,
    Bee = 35,
    Horse = 36,
    Pig = 37,
    Cow = 38,
    Buffalo = 39,
    Sheep = 40,
    Mummy = 41,
    Werewolf = 42,
    Witch = 44,
    Pumpkin = 45,
    Spaceship = 46,
    Rocket = 47,
    Ufo = 48,
    Alien = 50,
    Astronaut = 51,
    SpaceBot = 52,
    Satellite = 53,
    Comet = 54,
    Penguin = 55,
    PolarBear = 56,
    Whale = 57,
    Snowman = 58,
    Bigfoot = 59,
    SnowyOwl = 60,
    Reindeer = 61,
    Seal = 62,
    ArcticFox = 63,
    Crab = 64,
    SeaTurtle = 65,
    Seagull = 66,
    Pelican = 67,
    Starfish = 68,
    HermitCrab = 69,
    Flamingo = 70,
    Dolphin = 71,
    BeachDog = 72,
}

pub const PET_KINDS: &[PetKind] = &[
    PetKind::Bird,
    PetKind::Eagle,
    PetKind::Duck,
    PetKind::Chicken,
    PetKind::Dog,
    PetKind::Snake,
    PetKind::Pterodactyl,
    PetKind::TRex,
    PetKind::Cat,
    PetKind::Rabbit,
    PetKind::Panda,
    PetKind::Dragon,
    PetKind::Owl,
    PetKind::Spider,
    PetKind::Worm,
    PetKind::Butterfly,
    PetKind::Rooster,
    PetKind::Chick,
    PetKind::MonitorLizard,
    PetKind::Fox,
    PetKind::Bat,
    PetKind::Monkey,
    PetKind::Goat,
    PetKind::Ghost,
    PetKind::Fish,
    PetKind::Skeleton,
    PetKind::Bee,
    PetKind::Horse,
    PetKind::Pig,
    PetKind::Cow,
    PetKind::Buffalo,
    PetKind::Sheep,
    PetKind::Mummy,
    PetKind::Werewolf,
    PetKind::Witch,
    PetKind::Pumpkin,
    PetKind::Spaceship,
    PetKind::Rocket,
    PetKind::Ufo,
    PetKind::Alien,
    PetKind::Astronaut,
    PetKind::SpaceBot,
    PetKind::Satellite,
    PetKind::Comet,
    PetKind::Penguin,
    PetKind::PolarBear,
    PetKind::Whale,
    PetKind::Snowman,
    PetKind::Bigfoot,
    PetKind::SnowyOwl,
    PetKind::Reindeer,
    PetKind::Seal,
    PetKind::ArcticFox,
    PetKind::Crab,
    PetKind::SeaTurtle,
    PetKind::Seagull,
    PetKind::Pelican,
    PetKind::Starfish,
    PetKind::HermitCrab,
    PetKind::Flamingo,
    PetKind::Dolphin,
    PetKind::BeachDog,
];

pub const PET_NAMES: &[&str] = &[
    "Rừng",
    "Đại bàng",
    "Vịt",
    "Trang trại",
    "Chó",
    "Rắn",
    "Khủng long cánh",
    "Khủng long bạo chúa",
    "Mèo",
    "Thỏ",
    "Gấu trúc",
    "Cyberpunk",
    "Cú mèo",
    "Nhện",
    "Sâu",
    "Bướm",
    "Gà trống",
    "Gà con",
    "Kỳ đà",
    "Cáo",
    "Dơi",
    "Khỉ",
    "Dê",
    "Ma trắng",
    "Đại dương",
    "Nghĩa địa",
    "Ong",
    "Đồng cỏ",
    "Heo",
    "Bò",
    "Trâu",
    "Cừu",
    "Xác ướp",
    "Ma sói",
    "Phù thủy",
    "Bí ngô ma",
    "Không gian",
    "Tên lửa",
    "Đĩa bay",
    "Người ngoài hành tinh",
    "Phi hành gia",
    "Robot thám hiểm",
    "Vệ tinh",
    "Sao chổi",
    "Vùng tuyết",
    "Gấu Bắc Cực",
    "Cá voi",
    "Người tuyết",
    "Bigfoot",
    "Cú tuyết",
    "Tuần lộc",
    "Hải cẩu",
    "Cáo Bắc Cực",
    "Bãi biển",
    "Rùa biển",
    "Hải âu",
    "Bồ nông",
    "Sao biển",
    "Ốc mượn hồn",
    "Hồng hạc",
    "Cá heo",
    "Cún bãi biển",
];

const _: () = assert!(PET_KINDS.len() == PET_NAMES.len());

impl PetKind {
    pub const FOREST: [Self; 13] = [
        Self::Bird, Self::Owl, Self::Eagle, Self::Pterodactyl,
        Self::Bat, Self::Butterfly, Self::Bee, Self::Snake,
        Self::Monkey, Self::Spider, Self::Worm, Self::Panda,
        Self::MonitorLizard,
    ];
    pub const MEADOW: [Self; 6] = [
        Self::Horse, Self::Goat, Self::Rabbit, Self::Fox,
        Self::Eagle, Self::Pterodactyl,
    ];
    pub const FARM: [Self; 10] = [
        Self::Chicken, Self::Rooster, Self::Chick, Self::Duck,
        Self::Dog, Self::Cat, Self::Pig, Self::Cow, Self::Buffalo, Self::Sheep,
    ];
    pub const CYBERPUNK: [Self; 2] = [
        Self::Dragon, Self::TRex,
    ];
    pub const GRAVEYARD: [Self; 6] = [
        Self::Skeleton, Self::Ghost, Self::Mummy, Self::Werewolf,
        Self::Witch, Self::Pumpkin,
    ];
    pub const SPACE: [Self; 8] = [
        Self::Spaceship, Self::Rocket, Self::Ufo, Self::Alien,
        Self::Astronaut, Self::SpaceBot, Self::Satellite, Self::Comet,
    ];
    pub const SNOW: [Self; 9] = [
        Self::Penguin, Self::PolarBear, Self::Whale, Self::Snowman, Self::Bigfoot,
        Self::SnowyOwl, Self::Reindeer, Self::Seal, Self::ArcticFox,
    ];
    pub const BEACH: [Self; 9] = [
        Self::Crab, Self::SeaTurtle, Self::Seagull, Self::Pelican, Self::Starfish,
        Self::HermitCrab, Self::Flamingo, Self::Dolphin, Self::BeachDog,
    ];

    pub fn from_index(idx: usize) -> Self {
        PET_KINDS[idx % PET_KINDS.len()]
    }
    pub fn index(self) -> usize {
        PET_KINDS.iter().position(|&kind| kind == self)
            .expect("each character has a menu entry")
    }
    pub fn has_neck_display(self) -> bool {
        matches!(self, Self::Snake | Self::MonitorLizard)
    }
    pub fn has_bat_behavior(self) -> bool {
        matches!(self, Self::Bat)
    }
    pub fn hangs_from_ledge(self) -> bool {
        self.has_bat_behavior() || matches!(self, Self::Monkey | Self::Panda)
    }
    pub fn is_space(self) -> bool {
        Self::SPACE.contains(&self)
    }
    pub fn can_fly(self) -> bool {
        matches!(
            self,
            Self::Bird | Self::Eagle | Self::Duck | Self::Pterodactyl | Self::Dragon | Self::Fish
                | Self::Owl | Self::Butterfly | Self::Bee
                | Self::Bat | Self::Ghost | Self::Witch
                | Self::Spaceship | Self::Rocket | Self::Ufo | Self::Alien
                | Self::Astronaut | Self::SpaceBot | Self::Satellite | Self::Comet
                | Self::Whale | Self::SnowyOwl
                | Self::Seagull | Self::Pelican | Self::Dolphin
        )
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BirdPose {
    Flying,
    Perched,
    Walking,
    Pecking,
    Foraging,
    StandingUpright,
    ChewingBone,
    TuggingBone,
    Preening,
    WingStretch,
    Singing,
    Sleeping,
    Falling,
    Fainted,
    SilkSwing,
    Hanging,
    Sparring,
    CarryingPet,
    RidingPet,
    Cycling,
    ChewingBamboo,
    Climbing,
    Dragged,
}

#[derive(Copy, Clone, Debug)]
pub struct Palette {
    pub name: &'static str,
    pub body: [u8; 3],
    pub belly: [u8; 3],
    pub wing: [u8; 3],
    pub tail: [u8; 3],
    pub beak: [u8; 3],
    pub cheek: [u8; 3],
    pub outline: [u8; 3],
}

pub const PALETTES: &[Palette] = &[
    Palette {
        name: "Xanh dương",
        body: [66, 165, 245],
        belly: [232, 244, 253],
        wing: [30, 110, 210],
        tail: [24, 92, 185],
        beak: [255, 179, 0],
        cheek: [255, 138, 155],
        outline: [22, 52, 92],
    },
    Palette {
        name: "Hoàng yến",
        body: [255, 213, 55],
        belly: [255, 247, 196],
        wing: [240, 165, 0],
        tail: [225, 145, 0],
        beak: [245, 108, 45],
        cheek: [255, 128, 128],
        outline: [95, 62, 12],
    },
    Palette {
        name: "Đỏ hồng y",
        body: [229, 57, 53],
        belly: [255, 205, 210],
        wing: [168, 28, 32],
        tail: [148, 20, 26],
        beak: [255, 167, 38],
        cheek: [255, 160, 175],
        outline: [78, 16, 20],
    },
    Palette {
        name: "Bồ câu trắng",
        body: [245, 248, 252],
        belly: [255, 255, 255],
        wing: [198, 210, 224],
        tail: [176, 190, 208],
        beak: [255, 174, 43],
        cheek: [255, 158, 174],
        outline: [68, 82, 102],
    },
];

#[derive(Clone)]
pub struct RenderParams {
    pub tree_climb: Option<(crate::edge::Style, f32)>,
    pub primate_variant: usize,
    pub tricycle: bool,
    pub roll_angle: f32,
    pub pet_kind: PetKind,
    pub pose: BirdPose,
    pub facing_right: bool,
    pub anim_time: f32,
    pub forest_stroke: Option<f32>,
    pub flap_phase: f32,
    pub action_time: f32,
    pub walk_phase: f32,
    pub blink: bool,
    pub chirp_timer: f32,
    pub heart_timer: f32,
    pub hop_offset_y: f32,
    pub tilt_rad: f32,
    pub silk_anchor: Option<(f32, f32)>,
    pub ledge_throw_time: Option<f32>,
    pub palette_idx: usize,
    pub swimming_in_sea: bool,
}

impl RenderParams {
    fn wing_stroke(&self, scale: f32) -> f32 {
        let phase = self.flap_phase * scale;
        match self.forest_stroke {
            Some(amplitude) => amplitude * (phase + 0.19 * phase.sin()).sin(),
            None => phase.sin(),
        }
    }

    fn walking(&self) -> bool {
        matches!(self.pose, BirdPose::Walking | BirdPose::Climbing)
    }
}

struct Canvas<'a> {
    w: i32,
    h: i32,
    buf: &'a mut [u8],
    flip_x: bool,
}

impl<'a> Canvas<'a> {
    fn new(buf: &'a mut [u8], w: i32, h: i32, flip_x: bool) -> Self {
        buf.fill(0);
        Self { w, h, buf, flip_x }
    }

    fn on_existing(buf: &'a mut [u8], w: i32, h: i32) -> Self {
        Self { w, h, buf, flip_x: false }
    }

    #[inline]
    fn blend_pixel(&mut self, px: i32, py: i32, r: u8, g: u8, b: u8, alpha: f32) {
        if px < 0 || py < 0 || px >= self.w || py >= self.h || alpha <= 0.001 {
            return;
        }
        let fx = if self.flip_x { self.w - 1 - px } else { px };
        let idx = ((py * self.w + fx) * 4) as usize;

        let sa = alpha.clamp(0.0, 1.0);
        let sr = (r as f32 / 255.0) * sa;
        let sg = (g as f32 / 255.0) * sa;
        let sb = (b as f32 / 255.0) * sa;

        let db = self.buf[idx] as f32 / 255.0;
        let dg = self.buf[idx + 1] as f32 / 255.0;
        let dr = self.buf[idx + 2] as f32 / 255.0;
        let da = self.buf[idx + 3] as f32 / 255.0;

        let inv = 1.0 - sa;
        let oa = sa + da * inv;
        let or = sr + dr * inv;
        let og = sg + dg * inv;
        let ob = sb + db * inv;

        self.buf[idx] = (ob * 255.0).clamp(0.0, 255.0) as u8;
        self.buf[idx + 1] = (og * 255.0).clamp(0.0, 255.0) as u8;
        self.buf[idx + 2] = (or * 255.0).clamp(0.0, 255.0) as u8;
        self.buf[idx + 3] = (oa * 255.0).clamp(0.0, 255.0) as u8;
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, radius: f32, col: [u8; 3], a: f32) {
        let min_x = (cx - radius - 1.5).floor() as i32;
        let max_x = (cx + radius + 1.5).ceil() as i32;
        let min_y = (cy - radius - 1.5).floor() as i32;
        let max_y = (cy + radius + 1.5).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt() - radius;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(x, y, col[0], col[1], col[2], cov * a);
                }
            }
        }
    }

    fn stroke_circle(&mut self, cx: f32, cy: f32, radius: f32, thickness: f32, col: [u8; 3]) {
        let extent = radius + thickness * 0.5 + 0.5;
        for y in (cy - extent).floor() as i32..=(cy + extent).ceil() as i32 {
            for x in (cx - extent).floor() as i32..=(cx + extent).ceil() as i32 {
                let dist = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let coverage = (thickness * 0.5 + 0.5 - (dist - radius).abs()).clamp(0.0, 1.0);
                self.blend_pixel(x, y, col[0], col[1], col[2], coverage);
            }
        }
    }

    fn fill_ellipse_rot(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        angle: f32,
        col: [u8; 3],
        a: f32,
    ) {
        let bound = rx.max(ry) + 2.0;
        let min_x = (cx - bound).floor() as i32;
        let max_x = (cx + bound).ceil() as i32;
        let min_y = (cy - bound).floor() as i32;
        let max_y = (cy + bound).ceil() as i32;
        let (sin_a, cos_a) = angle.sin_cos();
        let scale = rx.min(ry).max(1.0);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let lx = dx * cos_a + dy * sin_a;
                let ly = -dx * sin_a + dy * cos_a;
                let nx = lx / rx;
                let ny = ly / ry;
                let d = ((nx * nx + ny * ny).sqrt() - 1.0) * scale;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(x, y, col[0], col[1], col[2], cov * a);
                }
            }
        }
    }

    fn fill_capsule(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        radius: f32,
        col: [u8; 3],
        a: f32,
    ) {
        let min_x = (x0.min(x1) - radius - 1.5).floor() as i32;
        let max_x = (x0.max(x1) + radius + 1.5).ceil() as i32;
        let min_y = (y0.min(y1) - radius - 1.5).floor() as i32;
        let max_y = (y0.max(y1) + radius + 1.5).ceil() as i32;
        let vx = x1 - x0;
        let vy = y1 - y0;
        let len2 = (vx * vx + vy * vy).max(0.0001);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let px = x as f32 + 0.5 - x0;
                let py = y as f32 + 0.5 - y0;
                let t = ((px * vx + py * vy) / len2).clamp(0.0, 1.0);
                let dx = px - vx * t;
                let dy = py - vy * t;
                let d = (dx * dx + dy * dy).sqrt() - radius;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(x, y, col[0], col[1], col[2], cov * a);
                }
            }
        }
    }

    fn fill_triangle(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        col: [u8; 3],
        a: f32,
    ) {
        let min_x = (p0.0.min(p1.0).min(p2.0) - 1.5).floor() as i32;
        let max_x = (p0.0.max(p1.0).max(p2.0) + 1.5).ceil() as i32;
        let min_y = (p0.1.min(p1.1).min(p2.1) - 1.5).floor() as i32;
        let max_y = (p0.1.max(p1.1).max(p2.1) + 1.5).ceil() as i32;

        let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
        let sign = if area >= 0.0 { 1.0 } else { -1.0 };

        let edge_dist = |a_pt: (f32, f32), b_pt: (f32, f32), px: f32, py: f32| -> f32 {
            let ex = b_pt.0 - a_pt.0;
            let ey = b_pt.1 - a_pt.1;
            let len = (ex * ex + ey * ey).sqrt().max(0.0001);
            ((px - a_pt.0) * ey - (py - a_pt.1) * ex) * sign / len
        };

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let d0 = edge_dist(p0, p1, px, py);
                let d1 = edge_dist(p1, p2, px, py);
                let d2 = edge_dist(p2, p0, px, py);
                let d = d0.max(d1).max(d2);
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(x, y, col[0], col[1], col[2], cov * a);
                }
            }
        }
    }

    fn fill_convex(&mut self, points: &[(f32, f32)], col: [u8; 3]) {
        let (mut min_x, mut min_y) = points[0];
        let (mut max_x, mut max_y) = points[0];
        for &(x, y) in points {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
        let edges: Vec<_> = points.iter().zip(points.iter().cycle().skip(1))
            .map(|(&(x, y), &(next_x, next_y))| {
                let (dx, dy) = (next_x - x, next_y - y);
                let len = dx.hypot(dy);
                (x, y, dx / len, dy / len)
            })
            .collect();
        for py in (min_y - 1.0).floor() as i32..=(max_y + 1.0).ceil() as i32 {
            for px in (min_x - 1.0).floor() as i32..=(max_x + 1.0).ceil() as i32 {
                let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
                let distance = edges.iter().map(|&(ex, ey, dx, dy)| {
                    dx * (y - ey) - dy * (x - ex)
                }).fold(f32::INFINITY, f32::min);
                let coverage = (distance + 0.5).clamp(0.0, 1.0);
                self.blend_pixel(px, py, col[0], col[1], col[2], coverage);
            }
        }
    }

    fn draw_note(&mut self, nx: f32, ny: f32, na: f32, outline: [u8; 3]) {
        if na <= 0.02 {
            return;
        }
        let note_col = [255, 196, 46];
        self.fill_circle(nx, ny, 2.5, outline, na * 0.9);
        self.fill_circle(nx, ny, 1.8, note_col, na);
        self.fill_capsule(nx + 1.7, ny, nx + 1.7, ny - 7.5, 0.95, note_col, na);
        self.fill_capsule(nx + 1.7, ny - 7.5, nx + 5.2, ny - 5.2, 0.95, note_col, na);
    }

    fn draw_heart(&mut self, cx: f32, cy: f32, s: f32, a: f32) {
        if a <= 0.02 || s <= 0.1 {
            return;
        }
        let col = [255, 92, 138];
        let out = [150, 28, 66];
        let r = 2.4 * s;
        self.fill_circle(cx - r * 0.65, cy - r * 0.25, r + 0.7, out, a * 0.85);
        self.fill_circle(cx + r * 0.65, cy - r * 0.25, r + 0.7, out, a * 0.85);
        self.fill_triangle(
            (cx - r * 1.45, cy + r * 0.1),
            (cx + r * 1.45, cy + r * 0.1),
            (cx, cy + r * 2.05),
            out,
            a * 0.85,
        );
        self.fill_circle(cx - r * 0.65, cy - r * 0.25, r, col, a);
        self.fill_circle(cx + r * 0.65, cy - r * 0.25, r, col, a);
        self.fill_triangle(
            (cx - r * 1.32, cy + r * 0.08),
            (cx + r * 1.32, cy + r * 0.08),
            (cx, cy + r * 1.8),
            col,
            a,
        );
    }

    fn draw_effects(&mut self, hx: f32, hy: f32, p: &RenderParams, outline: [u8; 3]) {
        if p.heart_timer > 0.0 {
            let progress = 1.0 - (p.heart_timer / 1.4).clamp(0.0, 1.0);
            let fx = hx + 6.0 + (progress * 7.0).sin() * 3.5;
            let fy = hy - 10.0 - progress * 16.0;
            let fa = (1.0 - progress * 0.9).clamp(0.0, 1.0);
            self.draw_heart(fx, fy, 0.85 + progress * 0.25, fa);
        }
        if p.pose == BirdPose::Singing {
            for i in 0..2 {
                let phase = (p.action_time * 0.85 + i as f32 * 0.5) % 1.0;
                let nx = hx + 12.0 + (phase * 7.0 + i as f32).sin() * 3.0 + i as f32 * 4.0;
                let ny = hy - 7.0 - phase * 18.0;
                let na = (1.0 - phase).clamp(0.0, 1.0);
                self.draw_note(nx, ny, na, outline);
            }
        } else if p.chirp_timer > 0.0 {
            let progress = 1.0 - (p.chirp_timer / 1.2).clamp(0.0, 1.0);
            let nx = hx + 14.0 + (progress * 6.0).sin() * 2.0;
            let ny = hy - 8.0 - progress * 14.0;
            let na = (1.0 - progress).clamp(0.0, 1.0);
            self.draw_note(nx, ny, na, outline);
        } else if p.pose == BirdPose::Sleeping {
            let phase = (p.anim_time * 0.65) % 1.0;
            let zx = hx + 10.0 + phase * 6.0;
            let zy = hy - 10.0 - phase * 15.0;
            let za = (1.0 - (phase - 0.5).abs() * 2.0).clamp(0.0, 1.0) * 0.85;
            let zc = [225, 240, 255];
            let s = 2.8 + phase * 1.4;
            self.fill_capsule(zx - s, zy - s, zx + s, zy - s, 1.0, zc, za);
            self.fill_capsule(zx + s, zy - s, zx - s, zy + s, 1.0, zc, za);
            self.fill_capsule(zx - s, zy + s, zx + s, zy + s, 1.0, zc, za);
        }
    }
}

/// Generate a crisp 32x32 BGRA tray icon of our cute bluebird.
pub fn render_tray_icon() -> Vec<u8> {
    let mut big = vec![0u8; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
    let params = RenderParams {
        tree_climb: None,
        primate_variant: 0,
        tricycle: false,
        roll_angle: 0.0,
        pet_kind: PetKind::Bird,
        pose: BirdPose::Perched,
        facing_right: true,
        anim_time: 0.0,
        forest_stroke: None,
        flap_phase: 0.0,
        action_time: 0.0,
        walk_phase: 0.0,
        blink: false,
        chirp_timer: 0.0,
        heart_timer: 0.0,
        hop_offset_y: 0.0,
        tilt_rad: 0.0,
        silk_anchor: None,
        ledge_throw_time: None,
        palette_idx: 0,
        swimming_in_sea: false,
    };
    render_bird(&mut big, &params);

    // Downsample central 64x64 crop (x: 12..76, y: 20..84) to 32x32
    let mut out = vec![0u8; 32 * 32 * 4];
    for y in 0..32 {
        for x in 0..32 {
            let sx = 12 + x * 2;
            let sy = 20 + y * 2;
            let mut acc = [0u32; 4];
            for dy in 0..2 {
                for dx in 0..2 {
                    let idx = (((sy + dy) * CANVAS_SIZE + (sx + dx)) * 4) as usize;
                    for ch in 0..4 {
                        acc[ch] += big[idx + ch] as u32;
                    }
                }
            }
            let oidx = ((y * 32 + x) * 4) as usize;
            for ch in 0..4usize {
                out[oidx + ch] = (acc[ch] / 4) as u8;
            }
        }
    }
    out
}

pub fn render_bird(buf: &mut [u8], p: &RenderParams) {
    if p.pose == BirdPose::Climbing && climb::render(buf, p) {
        if p.roll_angle != 0.0 {
            transform_pet(buf, p.roll_angle, false);
        }
        return;
    }
    match p.pet_kind {
        PetKind::Bird => render_songbird(buf, p),
        PetKind::Eagle => render_eagle(buf, p),
        PetKind::Duck => render_duck(buf, p),
        PetKind::Chicken | PetKind::Rooster => render_chicken(buf, p),
        PetKind::Chick => render_chick(buf, p),
        PetKind::Dog => render_dog(buf, p),
        PetKind::Fox => render_fox(buf, p),
        PetKind::Bat => render_bat(buf, p),
        PetKind::Monkey => render_monkey(buf, p),
        PetKind::Goat => render_goat(buf, p),
        PetKind::Snake => render_snake(buf, p),
        PetKind::MonitorLizard => render_monitor_lizard(buf, p),
        PetKind::Pterodactyl => render_pterodactyl(buf, p),
        PetKind::TRex => render_trex(buf, p),
        PetKind::Cat => render_cat(buf, p),
        PetKind::Rabbit => render_rabbit(buf, p),
        PetKind::Panda => render_panda(buf, p),
        PetKind::Dragon => render_dragon(buf, p),
        PetKind::Owl => render_owl(buf, p),
        PetKind::Spider => render_spider(buf, p),
        PetKind::Worm => render_caterpillar(buf, p),
        PetKind::Butterfly => render_butterfly(buf, p),
        PetKind::Ghost => render_ghost(buf, p),
        PetKind::Skeleton => skeleton::draw(buf, p),
        PetKind::Bee => bee::draw(buf, p),
        PetKind::Horse => horse::draw(buf, p),
        PetKind::Pig => farm::draw_pig(buf, p),
        PetKind::Cow => farm::draw_cow(buf, p),
        PetKind::Buffalo => farm::draw_buffalo(buf, p),
        PetKind::Sheep => farm::draw_sheep(buf, p),
        PetKind::Mummy => graveyard::draw_mummy(buf, p),
        PetKind::Werewolf => graveyard::draw_werewolf(buf, p),
        PetKind::Witch => graveyard::draw_witch(buf, p),
        PetKind::Pumpkin => graveyard::draw_pumpkin(buf, p),
        PetKind::Spaceship => space::draw_spaceship(buf, p),
        PetKind::Rocket => space::draw_rocket(buf, p),
        PetKind::Ufo => space::draw_ufo(buf, p),
        PetKind::Alien => space::draw_alien(buf, p),
        PetKind::Astronaut => space::draw_astronaut(buf, p),
        PetKind::SpaceBot => space::draw_space_bot(buf, p),
        PetKind::Satellite => space::draw_satellite(buf, p),
        PetKind::Comet => space::draw_comet(buf, p),
        PetKind::Penguin => snow::draw_penguin(buf, p),
        PetKind::PolarBear => snow::draw_polar_bear(buf, p),
        PetKind::Whale => snow::draw_whale(buf, p),
        PetKind::Snowman => snow::draw_snowman(buf, p),
        PetKind::Bigfoot => snow::draw_bigfoot(buf, p),
        PetKind::SnowyOwl => snow::draw_snowy_owl(buf, p),
        PetKind::Reindeer => snow::draw_reindeer(buf, p),
        PetKind::Seal => snow::draw_seal(buf, p),
        PetKind::ArcticFox => snow::draw_arctic_fox(buf, p),
        PetKind::Crab => beach::draw_crab(buf, p),
        PetKind::SeaTurtle => beach::draw_sea_turtle(buf, p),
        PetKind::Seagull => beach::draw_seagull(buf, p),
        PetKind::Pelican => beach::draw_pelican(buf, p),
        PetKind::Starfish => beach::draw_starfish(buf, p),
        PetKind::HermitCrab => beach::draw_hermit_crab(buf, p),
        PetKind::Flamingo => beach::draw_flamingo(buf, p),
        PetKind::Dolphin => beach::draw_dolphin(buf, p),
        PetKind::BeachDog => beach::draw_beach_dog(buf, p),
        PetKind::Fish => {
            fish::draw(buf, p);
            if p.tilt_rad.abs() > 1. {
                let n = CANVAS_SIZE as usize;
                let mut src = [0; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
                src.copy_from_slice(buf);
                for (i, pixel) in buf.chunks_exact_mut(4).enumerate() {
                    let (x, y) = (i % n, i / n);
                    let j = if p.tilt_rad > 0. { (n-1-x)*n+y } else { x*n+n-1-y };
                    pixel.copy_from_slice(&src[4*j..4*j+4]);
                }
            }
        }
    }
    let pet_scale = match p.pet_kind {
        PetKind::Chick => 0.56,
        PetKind::Chicken | PetKind::Rooster | PetKind::Duck => 0.72,
        PetKind::Cat => 0.80,
        PetKind::Dog => 0.88,
        _ => 1.0,
    };
    if pet_scale < 0.99 {
        scale_pet_grounded(buf, pet_scale);
    }
    const HEADFIRST_TILT: f32 = 118.0_f32.to_radians();
    match p.pose {
        BirdPose::Falling => {
            let turn = (p.action_time * 2.0).clamp(0.0, 1.0);
            transform_pet(buf, HEADFIRST_TILT * turn, false);
        }
        BirdPose::Fainted => {
            let angle = match p.pet_kind {
                PetKind::Dragon | PetKind::Snake | PetKind::MonitorLizard | PetKind::Pterodactyl
                | PetKind::Spider | PetKind::Worm => 12.0_f32.to_radians(),
                _ => std::f32::consts::FRAC_PI_2,
            };
            transform_pet(buf, angle, true);
            draw_faint_stars(buf, p.anim_time);
        }
        _ => {}
    }
    if p.roll_angle != 0.0 {
        transform_pet(buf, p.roll_angle, false);
    }
}

pub fn render_overhead_climber(buf: &mut [u8], p: &RenderParams) {
    let mut upright = [0; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
    render_bird(&mut upright, p);
    let size = CANVAS_SIZE as usize;
    for (index, pixel) in buf.chunks_exact_mut(4).enumerate() {
        let (x, y) = (index % size, index / size);
        let (source_x, source_y) = if p.facing_right { (size - 1 - y, x) }
            else { (y, size - 1 - x) };
        let source = (source_y * size + source_x) * 4;
        pixel.copy_from_slice(&upright[source..source + 4]);
    }
}

fn scale_pet_grounded(buf: &mut [u8], scale: f32) {
    let size = CANVAS_SIZE as usize;
    let src = buf.to_vec();
    buf.fill(0);
    let anchor_x = (CANVAS_SIZE as f32) * 0.5;
    let anchor_y = FOOT_Y;
    for y in 0..size {
        let sy = anchor_y + (y as f32 - anchor_y) / scale;
        let y0 = sy.floor() as i32;
        let fy = sy - y0 as f32;
        if y0 < 0 || y0 + 1 >= CANVAS_SIZE { continue; }
        for x in 0..size {
            let sx = anchor_x + (x as f32 - anchor_x) / scale;
            let x0 = sx.floor() as i32;
            let fx = sx - x0 as f32;
            if x0 < 0 || x0 + 1 >= CANVAS_SIZE { continue; }
            let i00 = ((y0 as usize) * size + x0 as usize) * 4;
            let i10 = i00 + 4;
            let i01 = i00 + size * 4;
            let i11 = i01 + 4;
            let w00 = (1.0 - fx) * (1.0 - fy);
            let w10 = fx * (1.0 - fy);
            let w01 = (1.0 - fx) * fy;
            let w11 = fx * fy;
            let dst = (y * size + x) * 4;
            for ch in 0..4 {
                let v = src[i00 + ch] as f32 * w00
                    + src[i10 + ch] as f32 * w10
                    + src[i01 + ch] as f32 * w01
                    + src[i11 + ch] as f32 * w11;
                buf[dst + ch] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

fn transform_pet(buf: &mut [u8], angle: f32, lying_down: bool) {
    let size = CANVAS_SIZE as usize;
    let center = (CANVAS_SIZE - 1) as f32 * 0.5;
    let (sin, cos) = angle.sin_cos();
    let width_scale = if lying_down { 1.12 } else { 1.0 };
    // Flatten the torso while keeping the head rounder and resting lower.
    let profile = |x: f32| {
        if lying_down {
            let head = ((x + 2.0) / 23.0).clamp(0.0, 1.0);
            (0.43 + head * 0.29, head * 5.0)
        } else {
            (1.0, 0.0)
        }
    };
    let upright = buf.to_vec();
    let Some(lowest_y) = upright
        .chunks_exact(4)
        .enumerate()
        .filter(|(_, pixel)| pixel[3] > 180)
        .map(|(index, _)| {
            let x = (index % size) as f32 - center;
            let y = (index / size) as f32 - center;
            let (height_scale, drop) = profile(x * cos - y * sin);
            (x * sin + y * cos) * height_scale + drop
        })
        .reduce(f32::max)
    else {
        return;
    };

    for (index, pixel) in buf.chunks_exact_mut(4).enumerate() {
        let x = ((index % size) as f32 - center) / width_scale;
        let (height_scale, drop) = profile(x);
        let y = ((index / size) as f32 - FOOT_Y + lowest_y - drop) / height_scale;
        let sx = center + x * cos + y * sin;
        let sy = center - x * sin + y * cos;
        sample_pixel(&upright, pixel, sx, sy);
    }
}

fn sample_pixel(upright: &[u8], pixel: &mut [u8], sx: f32, sy: f32) {
    let size = CANVAS_SIZE as usize;
    let x0 = sx.floor() as i32;
    let y0 = sy.floor() as i32;
    if x0 < -1 || x0 >= CANVAS_SIZE || y0 < -1 || y0 >= CANVAS_SIZE {
        pixel.fill(0);
        return;
    }
    let (fx, fy) = (sx - x0 as f32, sy - y0 as f32);
    let mut blended = [0.0; 4];
    for (sample_x, sample_y, weight) in [
        (x0, y0, (1.0 - fx) * (1.0 - fy)),
        (x0 + 1, y0, fx * (1.0 - fy)),
        (x0, y0 + 1, (1.0 - fx) * fy),
        (x0 + 1, y0 + 1, fx * fy),
    ] {
        if (0..CANVAS_SIZE).contains(&sample_x) && (0..CANVAS_SIZE).contains(&sample_y) {
            let source = (sample_y as usize * size + sample_x as usize) * 4;
            for (channel, sum) in blended.iter_mut().enumerate() {
                *sum += upright[source + channel] as f32 * weight;
            }
        }
    }
    for (channel, value) in pixel.iter_mut().zip(blended) {
        *channel = value.round() as u8;
    }
}

fn draw_faint_stars(buf: &mut [u8], anim_time: f32) {
    let mut canvas = Canvas {
        w: CANVAS_SIZE,
        h: CANVAS_SIZE,
        buf,
        flip_x: false,
    };
    canvas.fill_ellipse_rot(44.0, FOOT_Y + 2.0, 24.0, 2.8, 0.0, [23, 27, 33], 0.38);
    for index in 0..3 {
        let phase = anim_time * 4.0 + index as f32 * std::f32::consts::TAU / 3.0;
        let x = CANVAS_SIZE as f32 * 0.65 + phase.cos() * 12.0;
        let y = 51.0 + phase.sin() * 3.5;
        let yellow = [255, 215, 65];
        canvas.fill_capsule(x - 2.5, y, x + 2.5, y, 0.8, yellow, 1.0);
        canvas.fill_capsule(x, y - 2.5, x, y + 2.5, 0.8, yellow, 1.0);
    }
}

fn common_bob(p: &RenderParams) -> (f32, f32) {
    let peck_dip = if p.pose == BirdPose::Pecking {
        (p.action_time * 9.5).sin().max(0.0).powf(1.4)
    } else if p.pose == BirdPose::Foraging {
        let t = p.action_time;
        if t < 0.68 {
            (t * std::f32::consts::TAU / 0.45).sin().abs().powi(2)
        } else {
            (1.0 - (t - 0.68) / 0.35).clamp(0.0, 1.0)
        }
    } else {
        0.0
    };
    let walk_bob = if p.walking() {
        (p.walk_phase * 2.0).sin().abs() * 1.8
    } else {
        0.0
    };
    let bob = match p.pose {
        BirdPose::Flying if p.forest_stroke.is_some() => {
            let scale = if p.pet_kind == PetKind::Eagle { 0.78 } else { 1. };
            let lift = if matches!(p.pet_kind, PetKind::Owl | PetKind::Eagle) { 2.1 } else { 1.35 };
            (p.flap_phase * scale - 0.65).sin() * lift * p.forest_stroke.unwrap_or(1.)
        }
        BirdPose::Flying => p.flap_phase.sin() * 2.8,
        BirdPose::Dragged => (p.flap_phase * 1.6).sin() * 2.2,
        BirdPose::Walking | BirdPose::Climbing => -walk_bob,
        BirdPose::Pecking | BirdPose::Foraging => peck_dip * 4.5,
        BirdPose::WingStretch => -(p.action_time * 12.0).sin().abs() * 2.2,
        BirdPose::Singing => -(p.action_time * 7.0).sin().abs() * 1.6,
        BirdPose::Falling | BirdPose::Fainted | BirdPose::SilkSwing | BirdPose::Hanging
        | BirdPose::Sparring | BirdPose::Cycling | BirdPose::ChewingBamboo
        | BirdPose::StandingUpright | BirdPose::CarryingPet | BirdPose::RidingPet | BirdPose::ChewingBone | BirdPose::TuggingBone => 0.0,
        BirdPose::Sleeping => (p.anim_time * 1.5).sin() * 0.7,
        BirdPose::Perched | BirdPose::Preening => (p.anim_time * 2.6).sin() * 0.9 - p.hop_offset_y,
    };
    (bob, peck_dip)
}

fn render_songbird(buf: &mut [u8], p: &RenderParams) {
    let pal = &PALETTES[p.palette_idx % PALETTES.len()];
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking();
    let is_pecking = p.pose == BirdPose::Pecking;
    let is_preening = p.pose == BirdPose::Preening;
    let is_stretching = p.pose == BirdPose::WingStretch;
    let is_singing = p.pose == BirdPose::Singing;
    let (bob, peck_dip) = common_bob(p);

    let bx = 43.0;
    let by = if is_flying { 48.0 + bob } else { 57.5 + bob };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx + 2.0, FOOT_Y - 0.5, 13.0 * s, 2.4 * s, 0.0, [15, 20, 30], 0.30 * s);
    }

    if is_flying || is_stretching {
        let flap = if is_stretching {
            (p.action_time * 12.0).sin() * 0.85 - 0.25
        } else {
            p.wing_stroke(1.)
        };
        let ang = -0.55 - flap * 0.95;
        let wx = bx - 2.0 + ang.cos() * 8.0;
        let wy = by - 7.0 + ang.sin() * 11.0;
        c.fill_ellipse_rot(wx, wy, 13.5, 6.2, ang, pal.outline, 0.9);
        c.fill_ellipse_rot(wx, wy, 12.0, 4.9, ang, pal.tail, 1.0);
    }

    let leg_col = [230, 132, 34];
    if is_flying {
        c.fill_capsule(bx - 4.0, by + 11.0, bx - 10.0, by + 15.0, 1.4, leg_col, 1.0);
        c.fill_capsule(bx + 1.0, by + 11.5, bx - 5.0, by + 15.5, 1.4, leg_col, 1.0);
    } else {
        let foot_y = FOOT_Y - p.hop_offset_y;
        let (l_dx, l_lift, r_dx, r_lift) = if is_walking {
            let s = p.walk_phase.sin();
            (s * 5.2, (-p.walk_phase.cos()).max(0.0) * 3.4, -s * 5.2, (p.walk_phase.cos()).max(0.0) * 3.4)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
        let (lx, ly) = (bx - 4.0 + l_dx, foot_y - 1.0 - l_lift);
        c.fill_capsule(bx - 3.5, by + 11.0, lx, ly, 1.5, leg_col, 1.0);
        c.fill_capsule(lx, ly, lx + 5.2, ly + 0.5, 1.4, leg_col, 1.0);
        c.fill_capsule(lx, ly, lx - 3.0, ly + 0.5, 1.3, leg_col, 1.0);

        let (rx, ry) = (bx + 4.5 + r_dx, foot_y - 1.0 - r_lift);
        c.fill_capsule(bx + 4.5, by + 11.0, rx, ry, 1.5, leg_col, 1.0);
        c.fill_capsule(rx, ry, rx + 5.2, ry + 0.5, 1.4, leg_col, 1.0);
        c.fill_capsule(rx, ry, rx - 3.0, ry + 0.5, 1.3, leg_col, 1.0);
    }

    let tail_wag = if is_flying {
        (p.flap_phase * 0.5).sin() * 2.5
    } else if is_pecking {
        -peck_dip * 8.5
    } else if is_singing {
        (p.action_time * 9.0).sin() * 2.6
    } else if is_walking {
        (p.walk_phase * 2.0).sin() * 1.8
    } else {
        (p.anim_time * 1.9).sin() * 1.3
    };
    let (tx, ty) = (bx - 14.0, by + 2.0);
    c.fill_triangle((tx + 4.0, ty - 3.0), (tx - 15.0, ty - 7.5 + tail_wag), (tx - 11.0, ty + 4.5 + tail_wag), pal.outline, 0.95);
    c.fill_triangle((tx + 3.0, ty - 2.0), (tx - 13.0, ty - 6.0 + tail_wag), (tx - 9.8, ty + 3.3 + tail_wag), pal.tail, 1.0);

    let body_tilt = if is_flying {
        p.tilt_rad.clamp(-0.28, 0.28) - 0.08
    } else if is_pecking {
        -0.16 + peck_dip * 0.52
    } else if is_singing {
        -0.28
    } else {
        -0.16
    };
    let puff = if is_sleeping { 1.6 } else if is_preening { 0.8 } else { 0.0 };
    c.fill_ellipse_rot(bx, by, 18.2 + puff, 14.2 + puff * 0.8, body_tilt, pal.outline, 0.95);
    c.fill_ellipse_rot(bx, by, 16.7 + puff, 12.7 + puff * 0.8, body_tilt, pal.body, 1.0);
    c.fill_ellipse_rot(bx + 3.2, by + 4.5, 11.8 + puff * 0.6, 7.5 + puff * 0.5, body_tilt + 0.05, pal.belly, 0.92);

    let (hx, hy) = if is_sleeping {
        (bx + 11.5, by - 9.2)
    } else if is_pecking {
        (bx + 13.5 + peck_dip * 4.5, by - 11.5 + peck_dip * 16.0)
    } else if is_preening {
        let w = (p.action_time * 10.0).sin() * 2.0;
        (bx + 3.5 + w * 0.6, by - 7.5 + w.abs() * 0.8)
    } else if is_singing {
        (bx + 11.5, by - 14.0 - (p.action_time * 6.0).sin().abs() * 1.4)
    } else if is_walking {
        (bx + 13.0 + (p.walk_phase * 2.0).sin() * 1.4, by - 12.0)
    } else {
        (bx + 12.5, by - 12.0)
    };

    c.fill_ellipse_rot(hx - 4.0, hy - 11.5, 4.5, 2.3, -0.7, pal.outline, 0.9);
    c.fill_ellipse_rot(hx - 4.0, hy - 11.5, 3.6, 1.6, -0.7, pal.wing, 1.0);
    c.fill_ellipse_rot(hx - 0.5, hy - 12.0, 4.0, 2.0, -0.35, pal.outline, 0.9);
    c.fill_ellipse_rot(hx - 0.5, hy - 12.0, 3.1, 1.3, -0.35, pal.body, 1.0);

    c.fill_circle(hx, hy, 12.2, pal.outline, 0.95);
    c.fill_circle(hx, hy, 10.8, pal.body, 1.0);

    let chirp_open = if is_singing {
        ((p.action_time * 12.0).sin().abs()) * 3.0 + 0.6
    } else if p.chirp_timer > 0.0 {
        ((p.chirp_timer * 14.0).sin().abs()) * 2.6
    } else {
        0.0
    };

    if is_preening {
        let nib = (p.action_time * 14.0).sin() * 1.2;
        let (bx0, by0) = (hx - 8.5, hy + 3.5);
        c.fill_triangle((bx0 + 1.5, by0 - 2.5), (bx0 - 6.8, by0 + 2.5 + nib), (bx0 + 1.5, by0 + 2.8), pal.outline, 0.95);
        c.fill_triangle((bx0 + 1.0, by0 - 1.6), (bx0 - 5.4, by0 + 2.1 + nib), (bx0 + 1.0, by0 + 1.9), pal.beak, 1.0);
    } else {
        let (beak_x, beak_y) = (hx + 9.2, hy + 0.5);
        let tip_dy = if is_pecking { peck_dip * 5.2 } else if is_singing { -2.4 } else { 0.0 };
        c.fill_triangle((beak_x - 1.0, beak_y - 3.6), (beak_x + 9.2, beak_y - 0.5 + tip_dy - chirp_open), (beak_x - 1.0, beak_y + 1.0 - chirp_open * 0.2), pal.outline, 0.95);
        c.fill_triangle((beak_x - 0.5, beak_y - 2.6), (beak_x + 7.8, beak_y - 0.4 + tip_dy - chirp_open), (beak_x - 0.5, beak_y + 0.5 - chirp_open * 0.2), pal.beak, 1.0);
        c.fill_triangle((beak_x - 1.0, beak_y + 0.2), (beak_x + 6.8, beak_y + 1.5 + tip_dy + chirp_open), (beak_x - 1.0, beak_y + 3.4 + chirp_open * 0.3), pal.outline, 0.9);
        c.fill_triangle((beak_x - 0.5, beak_y + 0.6), (beak_x + 5.6, beak_y + 1.4 + tip_dy + chirp_open), (beak_x - 0.5, beak_y + 2.5 + chirp_open * 0.3), [pal.beak[0].saturating_sub(25), pal.beak[1].saturating_sub(25), pal.beak[2]], 1.0);
    }

    let cheek_x = if is_preening { hx - 2.2 } else { hx + 2.8 };
    c.fill_ellipse_rot(cheek_x, hy + 4.0, 3.0, 1.9, 0.0, pal.cheek, 0.72);

    let ex = if is_preening { hx - 3.2 } else { hx + 4.0 };
    let ey = hy - 1.6;
    if is_sleeping || p.blink || (is_singing && (p.action_time * 3.0).sin() > 0.35) {
        c.fill_capsule(ex - 2.5, ey + 0.3, ex, ey + 1.5, 1.05, [28, 32, 42], 1.0);
        c.fill_capsule(ex, ey + 1.5, ex + 2.6, ey + 0.3, 1.05, [28, 32, 42], 1.0);
    } else {
        let eye_r = if p.pose == BirdPose::Dragged { 3.3 } else { 2.8 };
        c.fill_circle(ex, ey, eye_r, [22, 26, 36], 1.0);
        c.fill_circle(ex + 0.9, ey - 0.9, 1.05, [255, 255, 255], 0.95);
    }

    if is_flying || is_stretching || p.hop_offset_y > 3.0 {
        let flap = if is_stretching {
            (p.action_time * 12.0).sin() * 0.9 - 0.1
        } else if p.hop_offset_y > 3.0 {
            -0.75
        } else {
            p.wing_stroke(1.)
        };
        let ang = 0.25 + flap * 1.05;
        let wx = bx - 3.5 + ang.cos() * 5.0;
        let wy = by - 2.0 + ang.sin() * 9.5;
        c.fill_ellipse_rot(wx, wy, 14.5, 6.8, ang, pal.outline, 0.95);
        c.fill_ellipse_rot(wx, wy, 13.0, 5.4, ang, pal.wing, 1.0);
    } else {
        let ruffle = if is_preening { (p.action_time * 14.0).sin() * 1.4 } else { (p.anim_time * 2.6).sin() * 0.4 };
        let wing_ang = if is_preening { -0.45 } else { -0.25 };
        c.fill_ellipse_rot(bx - 3.0, by + 1.0 + ruffle, 11.8, 6.6, wing_ang, pal.outline, 0.92);
        c.fill_ellipse_rot(bx - 3.0, by + 1.0 + ruffle, 10.4, 5.3, wing_ang, pal.wing, 1.0);
    }

    c.draw_effects(hx, hy, p, pal.outline);
}

// ============================================================================
// EAGLE (Đại bàng đầu trắng oai vệ)
// ============================================================================
fn draw_eagle_wing(c: &mut Canvas<'_>, root: (f32, f32), angle: f32, scale: f32, far: bool) {
    let outline = [39, 28, 29];
    let feather = if far { [89, 57, 49] } else { [119, 77, 55] };
    let shoulder = if far { [115, 76, 57] } else { [162, 112, 70] };
    let (sin, cos) = angle.sin_cos();
    let point = |x: f32, y: f32| (
        root.0 + (x * cos - y * sin) * scale,
        root.1 + (x * sin + y * cos) * scale,
    );
    for (i, (x, y)) in [(22.0, 15.0), (29.0, 13.0), (35.0, 9.0), (39.0, 4.0), (40.0, -1.0)].into_iter().enumerate() {
        let base = point(12.0 + i as f32 * 2.5, 2.7);
        let tip = point(x, y);
        c.fill_capsule(base.0, base.1, tip.0, tip.1, 3.15 * scale, outline, 1.0);
        let inner = point(x - 2.1, y - 0.45);
        c.fill_capsule(base.0, base.1, inner.0, inner.1, 1.9 * scale, feather, 1.0);
    }
    let middle = point(14.0, -1.0);
    c.fill_ellipse_rot(middle.0, middle.1, 16.0 * scale, 6.7 * scale, angle, outline, 1.0);
    c.fill_ellipse_rot(middle.0, middle.1, 14.6 * scale, 5.35 * scale, angle, shoulder, 1.0);
    for x in [11.0, 17.0, 23.0] {
        let start = point(x, 0.0);
        let end = point(x + 4.5, 2.0);
        c.fill_capsule(start.0, start.1, end.0, end.1, 0.9 * scale, feather, 1.0);
    }
}

fn render_eagle(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [38, 24, 14];
    let body_col = [113, 75, 52];
    let head_col = [250, 242, 222];
    let plumage_shadow = [183, 188, 184];
    let beak_col = [247, 175, 54];
    let talon_col = [245, 180, 20];

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking();
    let is_pecking = p.pose == BirdPose::Pecking;
    let is_stretching = p.pose == BirdPose::WingStretch;
    let is_singing = p.pose == BirdPose::Singing;
    let (bob, peck_dip) = common_bob(p);

    let bx = 43.0;
    let by = if is_flying { 47.0 + bob } else { 54.5 + bob };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx + 1.0, FOOT_Y - 0.5, 16.0 * s, 2.8 * s, 0.0, [15, 20, 30], 0.34 * s);
    }

    // Huge sweeping back wing when flying or stretching
    if is_flying || is_stretching {
        let flap = if is_stretching { (p.action_time * 9.0).sin() * 0.85 - 0.3 } else { p.wing_stroke(0.78) };
        draw_eagle_wing(&mut c, (bx + 1.0, by - 6.0), -0.98 - flap * 0.78, 0.79, true);
    }

    // Talons
    if is_flying {
        c.fill_capsule(bx - 5.0, by + 13.0, bx - 12.0, by + 17.0, 1.8, talon_col, 1.0);
        c.fill_capsule(bx + 1.0, by + 13.5, bx - 6.0, by + 17.5, 1.8, talon_col, 1.0);
    } else {
        let foot_y = FOOT_Y - p.hop_offset_y;
        let (l_dx, l_lift, r_dx, r_lift) = if is_walking {
            let s = p.walk_phase.sin();
            (s * 5.0, (-p.walk_phase.cos()).max(0.0) * 3.5, -s * 5.0, (p.walk_phase.cos()).max(0.0) * 3.5)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
        let (lx, ly) = (bx - 4.5 + l_dx, foot_y - 1.2 - l_lift);
        c.fill_capsule(bx - 4.0, by + 12.0, lx, ly, 2.0, talon_col, 1.0);
        c.fill_capsule(lx, ly, lx + 6.5, ly + 0.6, 1.6, talon_col, 1.0);
        c.fill_circle(lx + 6.8, ly + 0.8, 0.9, outline, 1.0);
        c.fill_capsule(lx, ly, lx - 3.8, ly + 0.6, 1.5, talon_col, 1.0);

        let (rx, ry) = (bx + 5.0 + r_dx, foot_y - 1.2 - r_lift);
        c.fill_capsule(bx + 4.8, by + 12.0, rx, ry, 2.0, talon_col, 1.0);
        c.fill_capsule(rx, ry, rx + 6.5, ry + 0.6, 1.6, talon_col, 1.0);
        c.fill_circle(rx + 6.8, ry + 0.8, 0.9, outline, 1.0);
        c.fill_capsule(rx, ry, rx - 3.8, ry + 0.6, 1.5, talon_col, 1.0);
    }

    // White fanned tail
    let wag = if is_flying { (p.flap_phase * 0.4).sin() * 2.5 } else { (p.anim_time * 1.5).sin() * 1.2 };
    let (tx, ty) = (bx - 16.0, by + 3.0);
    for (dx, dy) in [(-11.0, 7.0), (-14.0, 2.0), (-16.0, -3.0)] {
        c.fill_capsule(tx + 5.0, ty, tx + dx, ty + dy + wag, 3.3, outline, 1.0);
        c.fill_capsule(tx + 4.0, ty, tx + dx + 0.8, ty + dy + wag, 2.1, head_col, 1.0);
    }

    // Muscular brown body
    let tilt = if is_flying { p.tilt_rad.clamp(-0.25, 0.25) - 0.05 } else if is_pecking { -0.25 + peck_dip * 0.55 } else { -0.32 };
    c.fill_ellipse_rot(bx, by, 20.5, 14.8, tilt, outline, 0.95);
    c.fill_ellipse_rot(bx, by, 18.8, 13.2, tilt, body_col, 1.0);
    c.fill_ellipse_rot(bx + 8.0, by + 4.0, 8.2, 7.1, -0.55, [145, 99, 68], 1.0);

    // Snow-white eagle head & neck feathers
    let (hx, hy) = if is_sleeping {
        (bx + 11.5, by - 11.5)
    } else if is_pecking {
        (bx + 14.5 + peck_dip * 4.5, by - 13.0 + peck_dip * 17.0)
    } else if is_singing {
        (bx + 11.5, by - 16.5)
    } else {
        (bx + 13.0, by - 14.5)
    };
    c.fill_circle(hx - 2.5, hy + 5.5, 11.5, outline, 0.92);
    c.fill_circle(hx - 2.5, hy + 5.5, 10.1, head_col, 1.0);
    c.fill_circle(hx, hy, 12.2, outline, 0.95);
    c.fill_circle(hx, hy, 10.8, head_col, 1.0);

    c.fill_ellipse_rot(hx - 3.2, hy + 7.0, 8.7, 4.8, -0.45, plumage_shadow, 1.0);
    for (dx, dy) in [(-8.0, 3.3), (-5.0, 5.4), (-1.8, 6.3)] {
        c.fill_capsule(hx + dx, hy + dy, hx + dx - 2.1, hy + dy + 3.0, 1.15, head_col, 1.0);
    }

    // Hooked golden eagle beak
    let open = if is_sleeping { 0.0 } else if is_singing {
        (p.action_time * 11.0).sin().abs() * 3.3 + 1.2
    } else if p.chirp_timer > 0.0 { 1.9 } else { 0.0 };
    let (bkx, bky) = (hx + 8.5, hy + 0.5);
    c.fill_capsule(bkx, bky + 2.0, bkx + 6.0, bky + 2.6 + open, 2.15, outline, 1.0);
    c.fill_capsule(bkx + 0.5, bky + 2.3, bkx + 5.7, bky + 2.8 + open, 1.1, [195, 115, 41], 1.0);
    c.fill_capsule(bkx, bky - 1.2, bkx + 7.3, bky - 0.6, 3.45, outline, 1.0);
    c.fill_triangle((bkx + 5.0, bky - 3.2), (bkx + 10.7, bky - 0.8), (bkx + 7.5, bky + 5.2), outline, 1.0);
    c.fill_capsule(bkx + 0.2, bky - 1.45, bkx + 6.9, bky - 0.95, 2.25, beak_col, 1.0);
    c.fill_triangle((bkx + 5.0, bky - 2.0), (bkx + 9.3, bky - 0.5), (bkx + 7.3, bky + 3.6), beak_col, 1.0);
    c.fill_circle(bkx + 3.2, bky - 1.4, 0.67, outline, 1.0);

    // Sharp eagle eye + fierce brow
    let (ex, ey) = (hx + 3.8, hy - 1.8);
    if is_sleeping || p.blink {
        c.fill_capsule(ex - 2.8, ey + 0.5, ex + 2.8, ey + 0.5, 1.1, outline, 1.0);
    } else {
        c.fill_circle(ex, ey, 3.9, outline, 1.0);
        c.fill_circle(ex, ey, 3.0, [255, 204, 85], 1.0);
        c.fill_circle(ex + 0.4, ey, 1.7, [18, 20, 26], 1.0);
        c.fill_circle(ex + 0.9, ey - 0.8, 0.8, [255, 255, 255], 0.95);
        // Fierce brow ridge
        c.fill_capsule(ex - 3.6, ey - 3.4, ex + 3.4, ey - 2.2, 1.1, outline, 0.95);
    }

    // Front wing (wide & majestic)
    if is_flying || is_stretching || p.hop_offset_y > 3.0 {
        let flap = if is_stretching { (p.action_time * 9.0).sin() * 0.9 } else if p.hop_offset_y > 3.0 { -0.7 } else { p.wing_stroke(0.78) };
        draw_eagle_wing(&mut c, (bx - 0.5, by - 2.0), 3.05 + flap * 1.12, 0.92, false);
    } else {
        draw_eagle_wing(&mut c, (bx + 7.0, by + 1.5), 2.85, 0.63, false);
    }

    c.draw_effects(hx, hy, p, outline);
}

// ============================================================================
// DUCK (Vịt mũm mĩm mỏ cam chân màng)
// ============================================================================
fn render_duck(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [36, 39, 43];
    let body_col = [164, 152, 137];
    let belly_col = [215, 205, 177];
    let wing_col = [117, 112, 114];
    let chest_col = [133, 79, 57];
    let head_col = [35, 123, 93];
    let head_light = [84, 179, 134];
    let bill_col = [241, 183, 68];
    let foot_col = [224, 123, 56];

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking();
    let is_pecking = p.pose == BirdPose::Pecking;
    let is_stretching = p.pose == BirdPose::WingStretch;
    let is_singing = p.pose == BirdPose::Singing;
    let (bob, peck_dip) = common_bob(p);

    let bx = 42.0;
    let waddle = if is_walking { p.walk_phase.sin() } else { 0.0 };
    let by = if is_flying { 48.0 + bob } else { 58.5 + bob };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx + 1.0, FOOT_Y - 0.5, 15.0 * s, 2.5 * s, 0.0, [15, 20, 30], 0.30 * s);
    }

    if is_flying || is_stretching {
        let flap = if is_stretching { (p.action_time * 12.0).sin() * 0.85 } else { p.flap_phase.sin() };
        let ang = -0.5 - flap * 0.9;
        c.fill_ellipse_rot(bx - 2.0 + ang.cos() * 8.0, by - 7.0 + ang.sin() * 10.0, 13.5, 6.0, ang, outline, 0.9);
        c.fill_ellipse_rot(bx - 2.0 + ang.cos() * 8.0, by - 7.0 + ang.sin() * 10.0, 12.0, 4.7, ang, wing_col, 1.0);
    }

    // Orange webbed feet
    if is_flying {
        c.fill_ellipse_rot(bx - 8.0, by + 13.0, 5.5, 2.5, 0.2, foot_col, 1.0);
    } else {
        let foot_y = FOOT_Y - p.hop_offset_y;
        let (l_dx, l_lift, r_dx, r_lift) = if is_walking {
            let s = p.walk_phase.sin();
            (s * 5.0, (-p.walk_phase.cos()).max(0.0) * 3.0, -s * 5.0, (p.walk_phase.cos()).max(0.0) * 3.0)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
        for (root, dx, lift) in [(bx - 5.0, l_dx, l_lift), (bx + 5.0, r_dx, r_lift)] {
            let (x, y) = (root + dx, foot_y - 2.7 - lift);
            c.fill_capsule(root, by + 11.0, x, y, 2.3, outline, 1.0);
            c.fill_capsule(root, by + 11.0, x, y, 1.25, foot_col, 1.0);
            c.fill_ellipse_rot(x + 3.1, y, 5.6, 2.9, -0.1, outline, 1.0);
            c.fill_triangle((x - 0.6, y), (x + 6.6, y - 1.6), (x + 6.3, y + 1.45), foot_col, 1.0);
            c.fill_capsule(x + 2.8, y - 0.35, x + 5.9, y - 0.62, 0.6, [249, 162, 81], 1.0);
        }
    }

    // Cute upturned duck tail
    let wag = (p.anim_time * 3.2).sin() * 1.5;
    c.fill_triangle((bx - 13.0, by - 1.0), (bx - 25.0, by - 9.0 + wag), (bx - 18.0, by + 4.0), outline, 0.95);
    c.fill_triangle((bx - 13.0, by - 0.5), (bx - 23.0, by - 7.5 + wag), (bx - 17.5, by + 3.0), [88, 90, 90], 1.0);

    // Plump boat-shaped duck body
    let tilt = if is_pecking { peck_dip * 0.45 } else { -0.06 + waddle * 0.08 };
    c.fill_ellipse_rot(bx, by, 20.5, 13.8, tilt, outline, 0.95);
    c.fill_ellipse_rot(bx, by, 18.9, 12.3, tilt, body_col, 1.0);
    c.fill_ellipse_rot(bx + 2.5, by + 4.2, 13.5, 7.0, tilt, belly_col, 0.88);
    c.fill_ellipse_rot(bx + 12.1, by + 0.3, 6.9, 9.0, -0.15, chest_col, 1.0);

    // Round duck head
    let (hx, hy) = if is_sleeping {
        (bx + 12.0, by - 9.5)
    } else if is_pecking {
        (bx + 15.0 + peck_dip * 4.5, by - 11.0 + peck_dip * 16.0)
    } else {
        (bx + 13.5, by - 12.5)
    };
    c.fill_ellipse_rot(hx - 1.8, hy + 6.2, 9.3, 8.5, 0.2, outline, 1.0);
    c.fill_ellipse_rot(hx - 1.8, hy + 6.2, 7.9, 7.1, 0.2, chest_col, 1.0);
    c.fill_capsule(hx - 7.3, hy + 9.4, hx + 4.0, hy + 10.4, 1.6, [249, 239, 211], 1.0);
    c.fill_ellipse_rot(hx, hy - 1.2, 12.2, 10.7, 0.04, outline, 1.0);
    c.fill_ellipse_rot(hx, hy - 1.2, 10.75, 9.2, 0.04, head_col, 1.0);
    c.fill_ellipse_rot(hx - 2.1, hy - 5.2, 6.9, 3.0, -0.18, head_light, 0.85);
    c.fill_ellipse_rot(hx - 3.4, hy + 3.0, 4.8, 2.4, -0.26, [44, 143, 129], 0.9);

    // Flat wide orange duckbill!
    let open = if is_sleeping { 0.0 } else if is_singing {
        (p.action_time * 12.0).sin().abs() * 3.4 + 0.7
    } else if p.chirp_timer > 0.0 { 1.8 } else { 0.0 };
    c.fill_capsule(hx + 8.0, hy + 2.3, hx + 17.0, hy + 2.9 + open, 2.45, outline, 1.0);
    c.fill_capsule(hx + 9.0, hy + 2.6, hx + 17.0, hy + 3.3 + open, 1.26, foot_col, 1.0);
    c.fill_capsule(hx + 8.1, hy - 0.7, hx + 17.4, hy + 0.4, 3.35, outline, 1.0);
    c.fill_capsule(hx + 8.2, hy - 0.9, hx + 17.3, hy + 0.3, 2.2, bill_col, 1.0);
    c.fill_capsule(hx + 10.1, hy - 1.5, hx + 15.8, hy - 0.95, 0.65, [255, 219, 120], 1.0);
    c.fill_ellipse_rot(hx + 12.7, hy - 0.4, 0.9, 0.5, 0.15, outline, 1.0);

    let (ex, ey) = (hx + 4.2, hy - 1.8);
    if is_sleeping || p.blink {
        c.fill_capsule(ex - 2.6, ey + 0.4, ex + 2.6, ey + 0.4, 1.05, [35, 30, 25], 1.0);
    } else {
        c.fill_circle(ex, ey, 3.15, [139, 191, 131], 1.0);
        c.fill_circle(ex, ey, 2.5, [22, 31, 33], 1.0);
        c.fill_circle(ex + 0.65, ey - 0.9, 0.95, [255, 247, 220], 1.0);
    }

    // Wing
    if is_flying || is_stretching || p.hop_offset_y > 3.0 {
        let flap = if is_stretching { (p.action_time * 12.0).sin() * 0.9 } else if p.hop_offset_y > 3.0 { -0.7 } else { p.flap_phase.sin() };
        let ang = 0.25 + flap * 1.0;
        c.fill_ellipse_rot(bx - 3.0 + ang.cos() * 5.0, by - 1.5 + ang.sin() * 9.0, 14.0, 6.5, ang, outline, 0.95);
        c.fill_ellipse_rot(bx - 3.0 + ang.cos() * 5.0, by - 1.5 + ang.sin() * 9.0, 12.5, 5.2, ang, wing_col, 1.0);
        c.fill_ellipse_rot(bx - 3.0 + ang.cos() * 5.0, by - 1.5 + ang.sin() * 9.0, 8.0, 2.3, ang, [91, 109, 176], 1.0);
    } else {
        c.fill_ellipse_rot(bx - 2.0, by + 1.0, 12.2, 6.6, -0.15, outline, 0.9);
        c.fill_ellipse_rot(bx - 2.0, by + 1.0, 10.8, 5.3, -0.15, wing_col, 1.0);
        c.fill_ellipse_rot(bx - 3.0, by - 0.5, 8.8, 3.0, -0.15, [152, 142, 131], 1.0);
        c.fill_capsule(bx - 10.4, by + 3.4, bx + 2.7, by + 1.7, 2.0, [246, 235, 209], 1.0);
        c.fill_capsule(bx - 9.9, by + 3.1, bx + 2.3, by + 1.55, 1.15, [92, 106, 175], 1.0);
    }

    c.draw_effects(hx, hy, p, outline);
}

// ============================================================================
// CHICKEN (Gà trắng mào đỏ tích đỏ)
// ============================================================================
fn draw_foraged_worm(c: &mut Canvas<'_>, p: &RenderParams, beak_x: f32, beak_y: f32) {
    if p.pose != BirdPose::Foraging || p.action_time < 0.68 {
        return;
    }
    let length = (4.0 + (p.action_time - 0.68) * 21.0).min(14.0);
    let mut from = (beak_x, beak_y);
    for i in 1..=5 {
        let t = i as f32 / 5.0;
        let to = (beak_x - t * 4.4 + (p.action_time * 19.0 + t * 6.0).sin() * t * 2.6,
            (beak_y + t * length).min(FOOT_Y));
        c.fill_capsule(from.0, from.1, to.0, to.1, 1.65, [101, 47, 43], 1.0);
        c.fill_capsule(from.0, from.1, to.0, to.1, 0.90, [232, 126, 103], 1.0);
        from = to;
    }
}

fn render_chicken(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let rooster = p.pet_kind == PetKind::Rooster;
    let outline = [65, 44, 37];
    let body_col = if rooster { [176, 92, 47] } else { [243, 211, 168] };
    let head_col = if rooster { [232, 140, 58] } else { [253, 227, 188] };
    let wing_col = if rooster { [118, 65, 43] } else { [191, 142, 100] };
    let red_col = [206, 52, 57];
    let beak_col = [255, 178, 36];

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking();
    let is_pecking = matches!(p.pose, BirdPose::Pecking | BirdPose::Foraging);
    let is_stretching = p.pose == BirdPose::WingStretch;
    let is_singing = p.pose == BirdPose::Singing;
    let (bob, peck_dip) = common_bob(p);

    let bx = 43.0;
    let by = if is_flying { 48.0 + bob } else { 57.5 + bob };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx + 1.0, FOOT_Y - 0.5, 14.0 * s, 2.5 * s, 0.0, [15, 20, 30], 0.30 * s);
    }

    if is_flying || is_stretching {
        let flap = if is_stretching { (p.action_time * 14.0).sin() * 0.9 } else { (p.flap_phase * 1.35).sin() };
        let ang = -0.55 - flap * 0.95;
        c.fill_ellipse_rot(bx - 2.0 + ang.cos() * 7.0, by - 7.0 + ang.sin() * 10.0, 12.5, 6.2, ang, outline, 0.9);
        c.fill_ellipse_rot(bx - 2.0 + ang.cos() * 7.0, by - 7.0 + ang.sin() * 10.0, 11.0, 4.9, ang, wing_col, 1.0);
    }

    // Orange chicken feet
    let foot_y = FOOT_Y - p.hop_offset_y;
    if !is_flying {
        let (l_dx, l_lift, r_dx, r_lift) = if is_walking {
            let s = p.walk_phase.sin();
            (s * 5.0, (-p.walk_phase.cos()).max(0.0) * 3.5, -s * 5.0, (p.walk_phase.cos()).max(0.0) * 3.5)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
        let (lx, ly) = (bx - 4.0 + l_dx, foot_y - 1.0 - l_lift);
        c.fill_capsule(bx - 3.5, by + 11.0, lx, ly, 1.5, beak_col, 1.0);
        c.fill_capsule(lx, ly, lx + 5.5, ly + 0.5, 1.4, beak_col, 1.0);
        c.fill_capsule(lx, ly, lx - 3.2, ly + 0.5, 1.3, beak_col, 1.0);

        let (rx, ry) = (bx + 4.5 + r_dx, foot_y - 1.0 - r_lift);
        c.fill_capsule(bx + 4.5, by + 11.0, rx, ry, 1.5, beak_col, 1.0);
        c.fill_capsule(rx, ry, rx + 5.5, ry + 0.5, 1.4, beak_col, 1.0);
        c.fill_capsule(rx, ry, rx - 3.2, ry + 0.5, 1.3, beak_col, 1.0);
    }

    // Perky curved tail feathers
    let wag = (p.anim_time * 2.5).sin() * 1.4;
    if rooster {
        for (tip_x, tip_y, sheen) in [(18.0, -25.0, [43, 106, 89]), (10.0, -18.5, [36, 83, 82]), (8.0, -10.0, [57, 124, 103])] {
            let tip_y = by + tip_y + wag;
            let curve_x = (tip_x + 32.0) * 0.5;
            c.fill_capsule(33.0, by - 1.0, curve_x, tip_y - 2.5, 4.1, outline, 1.0);
            c.fill_capsule(curve_x, tip_y - 2.5, tip_x, tip_y, 4.1, outline, 1.0);
            c.fill_capsule(32.0, by - 2.0, curve_x, tip_y - 2.7, 2.7, sheen, 1.0);
            c.fill_capsule(curve_x, tip_y - 2.7, tip_x + 0.8, tip_y, 2.65, sheen, 1.0);
        }
    } else {
        c.fill_ellipse_rot(bx - 18.0, by - 6.0 + wag, 7.5, 3.8, -0.95, outline, 0.92);
        c.fill_ellipse_rot(bx - 18.0, by - 6.0 + wag, 6.2, 2.7, -0.95, body_col, 1.0);
        c.fill_ellipse_rot(bx - 21.5, by - 3.0 + wag, 7.0, 3.5, -0.65, outline, 0.92);
        c.fill_ellipse_rot(bx - 21.5, by - 3.0 + wag, 5.8, 2.5, -0.65, wing_col, 1.0);
        c.fill_ellipse_rot(bx - 19.5, by - 8.0 + wag, 6.4, 2.1, -0.82, [198, 113, 75], 0.95);
        c.fill_ellipse_rot(bx - 17.0, by - 10.2 + wag, 6.9, 2.0, -1.18, [234, 162, 104], 1.0);
    }

    // Round plump hen body
    let tilt = if is_pecking { -0.1 + peck_dip * 0.5 } else { -0.14 };
    c.fill_ellipse_rot(bx, by, 19.2, 14.8, tilt, outline, 0.95);
    c.fill_ellipse_rot(bx, by, 17.6, 13.3, tilt, body_col, 1.0);
    c.fill_ellipse_rot(bx + 7.0, by + 5.5, 9.4, 6.2, -0.35, head_col, 0.58);

    // Head
    let (hx, hy) = if is_sleeping {
        (bx + 11.5, by - 9.5)
    } else if is_pecking {
        (bx + 14.0 + peck_dip * 5.0, by - 11.5 + peck_dip * 28.0)
    } else if is_singing {
        (bx + 11.5, by - 14.5)
    } else {
        (bx + 12.5, by - 12.5)
    };

    let (hx, hy) = (hx, hy - if rooster { 3.4 } else { 0.0 });
    let comb = if rooster { [(-4.5, -12.6, 4.5), (0.0, -15.0, 5.1), (4.5, -12.6, 4.0)] }
        else { [(-3.0, -10.0, 2.6), (0.0, -11.3, 3.1), (3.2, -10.0, 2.35)] };
    for (x, y, radius) in comb {
        c.fill_circle(hx + x, hy + y, radius, outline, 1.0);
        c.fill_circle(hx + x, hy + y, radius - 0.9, red_col, 1.0);
    }

    c.fill_capsule(hx - 1.5, hy + 6.0, bx + 8.0, by - 2.0, 8.2, outline, 1.0);
    c.fill_capsule(hx - 1.5, hy + 6.0, bx + 8.0, by - 2.0, 6.8, head_col, 1.0);
    c.fill_circle(hx, hy, 11.8, outline, 0.95);
    c.fill_circle(hx, hy, 10.4, head_col, 1.0);

    // Red wattle (tích đỏ dưới mỏ)
    c.fill_ellipse_rot(hx + 8.0, hy + 5.2, 2.6, 3.6, 0.15, outline, 0.9);
    c.fill_ellipse_rot(hx + 8.0, hy + 5.2, 1.9, 2.8, 0.15, red_col, 1.0);

    // Beak
    let open = if is_singing { (p.action_time * 12.0).sin().abs() * 2.8 + 0.5 } else if p.chirp_timer > 0.0 { 2.0 } else { 0.0 };
    let (bkx, bky) = (hx + 8.8, hy + 0.5);
    c.fill_triangle((bkx - 1.0, bky - 3.2), (bkx + 8.0, bky - 0.3 - open), (bkx - 1.0, bky + 2.4 + open), outline, 0.95);
    c.fill_triangle((bkx - 0.3, bky - 2.2), (bkx + 6.6, bky - 0.2 - open), (bkx - 0.3, bky + 1.5 + open), beak_col, 1.0);

    draw_foraged_worm(&mut c, p, bkx + 6.6, bky - 0.2 - open);

    // Eye & cheek
    c.fill_ellipse_rot(hx + 2.5, hy + 3.8, 2.8, 1.8, 0.0, [255, 148, 156], 0.72);
    let (ex, ey) = (hx + 3.8, hy - 1.6);
    if is_sleeping || p.blink {
        c.fill_capsule(ex - 2.4, ey + 0.4, ex + 2.4, ey + 0.4, 1.05, [35, 30, 28], 1.0);
    } else {
        c.fill_circle(ex, ey, 2.7, [22, 24, 30], 1.0);
        c.fill_circle(ex + 0.8, ey - 0.8, 0.95, [255, 255, 255], 0.95);
    }

    // Wing
    if is_flying || is_stretching || p.hop_offset_y > 3.0 {
        let flap = if is_stretching { (p.action_time * 14.0).sin() * 0.9 } else if p.hop_offset_y > 3.0 { -0.7 } else { (p.flap_phase * 1.35).sin() };
        let ang = 0.25 + flap * 1.0;
        c.fill_ellipse_rot(bx - 3.0 + ang.cos() * 5.0, by - 1.0 + ang.sin() * 8.5, 13.0, 6.5, ang, outline, 0.95);
        c.fill_ellipse_rot(bx - 3.0 + ang.cos() * 5.0, by - 1.0 + ang.sin() * 8.5, 11.5, 5.2, ang, wing_col, 1.0);
    } else {
        c.fill_ellipse_rot(bx - 2.5, by + 1.0, 11.6, 6.8, -0.2, outline, 0.9);
        c.fill_ellipse_rot(bx - 2.5, by + 1.0, 10.2, 5.5, -0.2, wing_col, 1.0);
    }

    c.draw_effects(hx, hy, p, outline);
}

fn render_chick(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [97, 57, 28];
    let down = [255, 207, 84];
    let light = [255, 233, 145];
    let orange = [236, 129, 47];
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let (bob, peck) = common_bob(p);
    let floor = FOOT_Y - p.hop_offset_y;
    let body_y = if flying { 57.0 + bob } else { floor - 15.0 + bob + p.hop_offset_y * 0.5 };
    if !flying {
        c.fill_ellipse_rot(43.0, FOOT_Y, 12.5, 1.8, 0.0, ink, 0.22);
        for (x, phase) in [(39.0, p.walk_phase), (47.0, p.walk_phase + std::f32::consts::PI)] {
            let (step, lift) = if p.walking() {
                (phase.sin() * 3.0, phase.cos().max(0.0) * 2.4)
            } else { (0.0, 0.0) };
            let y = floor - 1.3 - lift;
            c.fill_capsule(x, body_y + 7.0, x + step, y, 1.65, ink, 1.0);
            c.fill_capsule(x + step - 1.4, y, x + step + 3.1, y, 1.35, orange, 1.0);
        }
    }
    c.fill_capsule(29.0, body_y - 4.2, 35.0, body_y - 0.5, 3.5, ink, 1.0);
    c.fill_capsule(29.6, body_y - 4.0, 35.0, body_y - 0.5, 2.3, down, 1.0);
    c.fill_ellipse_rot(41.4, body_y, 12.4, 10.3, -0.2, ink, 1.0);
    c.fill_ellipse_rot(41.4, body_y, 11.0, 8.9, -0.2, down, 1.0);
    c.fill_ellipse_rot(44.5, body_y + 3.0, 6.2, 4.45, -0.2, light, 0.9);
    let wing_angle = if flying { p.flap_phase.sin() * 0.9 } else { -0.22 };
    c.fill_ellipse_rot(38.0, body_y - 0.9, 6.2, 3.7, wing_angle, ink, 1.0);
    c.fill_ellipse_rot(38.0, body_y - 0.9, 5.1, 2.75, wing_angle, [238, 169, 63], 1.0);

    let hx = 50.0 + 3.2 * peck;
    let hy = body_y - if sleeping { 6.0 } else { 10.0 - peck * 20.0 };
    for (dx, dy, angle) in [(-3.8, -9.3, 0.8), (-0.4, -10.2, 1.25)] {
        c.fill_ellipse_rot(hx + dx, hy + dy, 3.8, 1.85, angle, ink, 1.0);
        c.fill_ellipse_rot(hx + dx, hy + dy, 2.9, 1.0, angle, light, 1.0);
    }
    c.fill_circle(hx, hy, 10.4, ink, 1.0);
    c.fill_circle(hx, hy, 9.0, down, 1.0);
    c.fill_ellipse_rot(hx - 2.5, hy - 4.4, 4.6, 2.25, -0.27, light, 1.0);
    let open = if p.pose == BirdPose::Singing { p.action_time.sin().abs() * 2.5 } else { 0.0 };
    c.fill_triangle((hx + 7.0, hy - 0.8), (hx + 14.0, hy + 2.0), (hx + 6.8, hy + 4.3 + open), ink, 1.0);
    c.fill_triangle((hx + 7.6, hy + 0.35), (hx + 12.0, hy + 2.0), (hx + 7.5, hy + 3.1 + open), orange, 1.0);
    draw_foraged_worm(&mut c, p, hx + 12.0, hy + 2.0);
    c.fill_ellipse_rot(hx + 3.4, hy + 4.1, 2.5, 1.5, 0.0, [247, 147, 99], 0.9);
    if sleeping || p.blink {
        c.fill_capsule(hx + 1.5, hy - 0.75, hx + 5.3, hy - 0.7, 0.75, ink, 1.0);
    } else {
        c.fill_circle(hx + 3.5, hy - 1.3, 2.65, [43, 31, 26], 1.0);
        c.fill_circle(hx + 4.15, hy - 2.1, 0.9, [255, 251, 226], 1.0);
    }
    c.draw_effects(hx, hy, p, ink);
}

// ============================================================================
// DOG (Chó Shiba/Corgi vàng cam vẫy đuôi chạy 4 chân)
// ============================================================================
fn render_dog(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [78, 45, 35];
    let fur = [218, 133, 68];
    let fur_light = [246, 176, 105];
    let fur_dark = [166, 89, 54];
    let cream = [255, 234, 196];
    let nose_col = [34, 28, 26];

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let chewing = p.pose == BirdPose::ChewingBone;
    let tugging = p.pose == BirdPose::TuggingBone;
    let jaw = if chewing { (p.action_time * 14.0).sin().abs() } else { 0.0 };
    let is_walking = p.walking();
    let is_pecking = p.pose == BirdPose::Pecking;
    let is_singing = p.pose == BirdPose::Singing;
    let (bob, peck_dip) = common_bob(p);

    let bx = 40.0;
    let by = if is_flying {
        50.0 + bob
    } else if chewing || is_sleeping {
        66.0 + bob * 0.5
    } else if tugging {
        64.0 + (p.action_time * 15.0).sin() * 0.7
    } else {
        60.5 + bob
    };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx + 2.0, FOOT_Y - 0.5, 20.0 * s, 2.8 * s, 0.0, [15, 20, 30], 0.32 * s);
    }

    // Wagging curled Shiba tail!
    let wag_speed = if is_singing || is_walking || is_flying { 14.0 } else { 6.5 };
    let wag = if is_sleeping { 0.0 } else { (p.anim_time * wag_speed).sin() * 3.3 };
    let tail = [
        (bx - 16.0, by - 2.5),
        (bx - 24.0 - wag, by - 9.0 + wag * 0.4),
        (bx - 25.0 - wag, by - 16.2),
        (bx - 20.0 - wag * 0.6, by - 20.3),
        (bx - 14.0 - wag * 0.45, by - 16.2),
        (bx - 16.5 - wag * 0.45, by - 12.4),
    ];
    for (trim, color) in [(0.0, outline), (1.25, fur)] {
        for (i, pair) in tail.windows(2).enumerate() {
            let [(x, y), (tx, ty)] = [pair[0], pair[1]];
            c.fill_capsule(x, y, tx, ty, 4.8 - i as f32 * 0.30 - trim, color, 1.0);
        }
    }
    let (tx, ty) = tail[5];
    c.fill_circle(tx, ty, 2.15, cream, 1.0);

    // 4 animated legs (or tucked paws when sleeping)
    let foot_y = FOOT_Y - p.hop_offset_y;
    if chewing || is_sleeping {
        c.fill_ellipse_rot(bx + 15.0, foot_y - 3.0, 6.5, 3.2, 0.0, outline, 0.9);
        c.fill_ellipse_rot(bx + 15.0, foot_y - 3.0, 5.2, 2.2, 0.0, cream, 1.0);
    } else {
        let stride = if is_walking {
            p.walk_phase.sin() * 6.5
        } else if is_flying {
            (p.flap_phase * 1.1).sin() * 7.5
        } else {
            0.0
        };
        let lift_a = if is_walking { (-p.walk_phase.cos()).max(0.0) * 3.5 } else { 0.0 };
        let lift_b = if is_walking { (p.walk_phase.cos()).max(0.0) * 3.5 } else { 0.0 };
        let leg_bottom = if is_flying { by + 16.0 } else { foot_y - 2.0 };

        // Back-far & Front-far legs (slightly darker)
        c.fill_capsule(bx - 12.0, by + 6.0, bx - 13.0 - stride, leg_bottom - lift_b, 3.4, outline, 0.95);
        c.fill_capsule(bx - 12.0, by + 6.0, bx - 13.0 - stride, leg_bottom - lift_b, 2.3, fur_dark, 1.0);
        c.fill_capsule(bx + 9.0, by + 6.0, bx + 10.0 + stride, leg_bottom - lift_a, 3.4, outline, 0.95);
        c.fill_capsule(bx + 9.0, by + 6.0, bx + 10.0 + stride, leg_bottom - lift_a, 2.3, fur_dark, 1.0);

        // Back-near & Front-near legs
        for (root, x, y) in [
            (bx - 9.0, bx - 10.0 + stride, leg_bottom - lift_a),
            (bx + 12.0, bx + 13.0 - stride, leg_bottom - lift_b),
        ] {
            c.fill_capsule(root, by + 6.5, x, y - 0.6, 3.5, outline, 1.0);
            c.fill_capsule(root, by + 6.5, x, y - 0.6, 2.35, fur, 1.0);
            c.fill_ellipse_rot(x + 1.0, y - 0.2, 4.6, 2.65, -0.03, outline, 1.0);
            c.fill_ellipse_rot(x + 1.0, y - 0.3, 3.45, 1.55, -0.03, cream, 1.0);
        }
    }

    // Plump dog torso
    let tilt = if is_pecking { peck_dip * 0.25 } else { 0.0 };
    c.fill_ellipse_rot(bx, by, 21.0, 12.2, tilt, outline, 0.95);
    c.fill_ellipse_rot(bx, by, 19.4, 10.7, tilt, fur, 1.0);
    c.fill_ellipse_rot(bx - 3.5, by - 4.5, 13.5, 4.1, tilt, fur_light, 0.7);
    c.fill_ellipse_rot(bx + 3.0, by + 5.3, 13.2, 4.9, tilt, cream, 1.0);
    c.fill_ellipse_rot(bx + 13.2, by + 1.1, 6.0, 8.1, 0.38, cream, 1.0);

    // Teal collar with a brass tag
    c.fill_capsule(bx + 11.0, by - 7.0, bx + 16.5, by + 2.0, 2.8, [35, 125, 130], 1.0);
    c.fill_capsule(bx + 12.0, by - 5.5, bx + 16.5, by + 1.2, 0.65, [99, 192, 181], 1.0);
    c.fill_circle(bx + 16.0, by + 3.1, 3.1, [114, 70, 31], 1.0);
    c.fill_circle(bx + 16.0, by + 3.1, 2.2, [247, 197, 96], 1.0);
    c.fill_circle(bx + 15.5, by + 2.5, 0.75, [255, 232, 158], 0.9);

    // Head
    let (hx, hy) = if chewing {
        (bx + 18.0, by + jaw * 1.5)
    } else if tugging {
        (bx + 19.3, by + 1.15)
    } else if is_sleeping {
        (bx + 14.5, by - 4.0)
    } else if is_pecking {
        (bx + 18.0 + peck_dip * 3.5, by - 8.5 + peck_dip * 11.0)
    } else if is_singing {
        (bx + 15.5, by - 13.5)
    } else {
        (bx + 16.5, by - 11.0)
    };

    // Pointed Shiba ears (flap cutely when flying!)
    let ear_flap = if is_flying { p.flap_phase.sin() * 3.4 } else if is_walking {
        p.walk_phase.sin() * 1.2
    } else { 0.0 };
    // Back ear
    c.fill_triangle((hx - 2.0, hy - 7.0), (hx - 6.0, hy - 20.5 + ear_flap), (hx + 4.5, hy - 9.0), outline, 0.95);
    c.fill_triangle((hx - 1.5, hy - 7.5), (hx - 5.0, hy - 18.2 + ear_flap), (hx + 3.5, hy - 9.2), fur_dark, 1.0);
    // Front ear
    c.fill_triangle((hx - 8.5, hy - 5.0), (hx - 12.5, hy - 19.5 - ear_flap), (hx - 1.0, hy - 8.5), outline, 0.95);
    c.fill_triangle((hx - 7.8, hy - 5.8), (hx - 11.2, hy - 17.2 - ear_flap), (hx - 2.0, hy - 8.6), fur, 1.0);
    c.fill_triangle((hx - 7.5, hy - 7.2), (hx - 10.2, hy - 14.5 - ear_flap), (hx - 4.0, hy - 8.8), [255, 185, 185], 0.9);

    // Head circle + cream cheeks/snout
    c.fill_ellipse_rot(hx, hy, 13.2, 12.2, -0.15, outline, 1.0);
    c.fill_ellipse_rot(hx, hy, 11.8, 10.85, -0.15, fur, 1.0);
    c.fill_ellipse_rot(hx - 1.6, hy - 5.75, 6.55, 3.3, -0.3, fur_light, 1.0);
    c.fill_ellipse_rot(hx - 3.6, hy + 4.5, 7.6, 5.2, 0.2, cream, 1.0);
    c.fill_ellipse_rot(hx + 7.5, hy + 2.8, 7.6, 5.4, 0.0, outline, 0.92);
    c.fill_ellipse_rot(hx + 7.5, hy + 2.8, 6.4, 4.3, 0.0, cream, 1.0);

    // Happy pink tongue when barking/singing/walking
    let pant = !is_sleeping && (is_singing || p.chirp_timer > 0.0 || is_flying || is_walking);
    c.fill_capsule(hx + 4.1, hy + 5.1, hx + 11.6, hy + 4.5, 0.82, nose_col, 1.0);
    if chewing {
        c.fill_ellipse_rot(hx + 10.2, hy + 5.4, 2.8, 0.6 + jaw * 1.05, 0.0, nose_col, 1.0);
    }
    if pant {
        let t_out = (p.anim_time * 10.0).sin().abs();
        c.fill_ellipse_rot(hx + 8.6, hy + 5.5, 3.15, 1.65, -0.1, nose_col, 1.0);
        c.fill_ellipse_rot(hx + 9.0, hy + 6.9 + t_out, 2.0, 2.3, 0.16, [236, 118, 129], 1.0);
        c.fill_circle(hx + 8.6, hy + 6.8 + t_out, 0.67, [255, 164, 158], 1.0);
    }

    // Black button nose
    c.fill_ellipse_rot(hx + 12.8, hy + 1.0, 2.8, 2.1, 0.0, nose_col, 1.0);
    c.fill_circle(hx + 12.7, hy + 0.3, 0.72, [163, 131, 115], 1.0);

    // Cute eye + eyebrow dot
    let (ex, ey) = (hx + 3.5, hy - 2.2);
    c.fill_circle(ex - 0.5, ey - 4.2, 1.4, cream, 0.95);
    if is_sleeping || p.blink {
        c.fill_capsule(ex - 2.5, ey + 0.4, ex + 2.5, ey + 0.4, 1.05, nose_col, 1.0);
    } else {
        c.fill_ellipse_rot(ex, ey, 2.65, 2.85, 0.1, nose_col, 1.0);
        c.fill_circle(ex + 0.65, ey - 0.85, 0.92, [255, 248, 224], 1.0);
    }

    c.draw_effects(hx, hy, p, outline);
}

// ============================================================================
// SNAKE (Rắn xanh ngọc dễ thương uốn lượn & lè lưỡi chẻ đôi)
// ============================================================================
fn neck_display_amount(p: &RenderParams) -> f32 {
    if p.pose != BirdPose::WingStretch {
        return 0.0;
    }
    let progress = (p.action_time / 0.45)
        .min((NECK_DISPLAY_DURATION - p.action_time) / 0.55)
        .clamp(0.0, 1.0);
    progress * progress * (3.0 - 2.0 * progress)
}

fn render_snake(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [25, 57, 59];
    let scales = [46, 137, 111];
    let light_scales = [102, 190, 143];
    let pattern = [29, 106, 93];
    let gold = [242, 185, 86];
    let belly = [247, 222, 150];
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let (bob, peck) = common_bob(p);
    let ground = FOOT_Y - p.hop_offset_y;
    let base = if flying { 57.0 + bob } else { ground - 10.0 };
    let walking = p.walking();
    let phase = if walking { p.walk_phase } else { p.anim_time * 1.65 };
    let wave = if flying { 11.0 } else if walking { 7.2 } else { 4.2 };
    let hood = neck_display_amount(p);

    if !flying {
        c.fill_ellipse_rot(40.0, ground - 0.5, if sleeping { 25.0 } else { 33.0 }, 2.6, 0.0, outline, 0.25);
    }
    let mut spine = [(0.0, 0.0, 0.0); 40];
    for (i, point) in spine.iter_mut().enumerate() {
        let t = i as f32 / 39.0;
        let (x, y) = if sleeping {
            let angle = -1.25 - t * 5.3;
            (42.0 + angle.cos() * (26.0 - t * 12.0), base - 3.5 + angle.sin() * 6.9)
        } else {
            (3.0 + t * 58.0 - hood * 8.0 * t.powi(7),
                base - 1.7 + (t * 11.4 - phase).sin() * wave * (1.0 - t)
                    - t.powi(4) * (18.5 - peck * 12.0 + hood * 12.0))
        };
        let radius = 1.15 + t.sqrt() * 6.9 - t.powi(7) * 2.05;
        *point = (x, y, radius);
    }
    for &(x, y, radius) in &spine {
        c.fill_circle(x, y, radius + 1.3, outline, 1.0);
    }
    for &(x, y, radius) in &spine {
        c.fill_circle(x, y, radius, scales, 1.0);
    }
    for &(x, y, radius) in &spine {
        c.fill_circle(x, y + radius * 0.43, radius * 0.49, belly, 1.0);
    }
    for &(x, y, radius) in spine.iter().skip(4).step_by(5) {
        let y = y - radius * 0.35;
        let width = radius * 0.66;
        let height = radius * 0.43;
        c.fill_triangle((x - width, y), (x, y - height), (x + width, y), pattern, 1.0);
        c.fill_triangle((x - width, y), (x, y + height), (x + width, y), pattern, 1.0);
        c.fill_ellipse_rot(x, y - 0.2, width * 0.45, height * 0.51, -0.23, light_scales, 0.95);
    }

    let (neck_x, neck_y, _) = spine[39];
    let (hx, hy) = (neck_x + 3.0, neck_y - if sleeping { 4.0 } else { 2.8 });
    if hood > 0.0 {
        let profile = [
            (-5.5, -9.3), (4.4, -9.4), (10.5, -6.7), (12.9, -2.5),
            (12.9, 2.1), (10.1, 6.3), (4.2, 9.5), (-3.2, 9.4),
            (-9.25, 6.6), (-12.3, 2.5), (-12.8, -2.0), (-10.0, -6.6),
        ];
        let flared = [
            (-5.7, -12.1), (5.7, -12.1), (11.6, -9.9), (16.3, -5.6),
            (17.8, 0.8), (14.4, 7.5), (5.2, 15.1), (-5.2, 15.1),
            (-14.4, 7.5), (-17.8, 0.8), (-16.3, -5.6), (-11.6, -9.9),
        ];
        let contour = std::array::from_fn::<_, 12, _>(|i| {
            let (x, y) = profile[i];
            (hx + x + (flared[i].0 - x) * hood, hy + y + (flared[i].1 - y) * hood)
        });
        c.fill_convex(&contour, scales);
        for (&(x, y), &(tx, ty)) in contour.iter().zip(contour.iter().cycle().skip(1)) {
            c.fill_capsule(x, y, tx, ty, 0.85, outline, 1.0);
        }
        c.fill_ellipse_rot(hx - 1.6 * (1.0 - hood), hy - 6.2 - 0.9 * hood, 6.4, 2.0, 0.02, light_scales, 1.0);
        for side in [-1.0, 1.0] {
            let outer = hx + side * (9.0 + 4.1 * hood);
            c.fill_capsule(outer, hy - 3.4, outer + side * hood, hy + 2.2, 2.15 * hood, pattern, hood);
            c.fill_capsule(outer, hy - 2.55, outer + side * hood, hy + 0.8, 0.91 * hood, gold, hood);
            c.fill_capsule(outer + side * 0.9, hy + 3.5, hx + side * 6.6, hy + 10.1 * hood, 0.67 * hood, pattern, hood);
        }
        let muzzle = hx + 3.3 * (1.0 - hood);
        c.fill_ellipse_rot(muzzle, hy + 5.1, 8.4 - 1.2 * hood, 3.7 + 1.0 * hood, -0.06, belly, 1.0);
        let near_eye = hx + 1.6 - 6.6 * hood;
        let far_eye = hx + 5.1;
        for (eye, opacity, direction) in [(near_eye, 1.0, -1.0), (far_eye, hood, 1.0)] {
            if p.blink {
                c.fill_capsule(eye - 1.9, hy - 1.2, eye + 1.9, hy - 1.35, 0.83, outline, opacity);
            } else {
                c.fill_circle(eye, hy - 2.5, 3.75, outline, opacity);
                c.fill_circle(eye, hy - 2.5, 2.95, gold, opacity);
                c.fill_ellipse_rot(eye - direction * 0.3 * hood, hy - 2.45, 0.94, 2.12, 0.0, outline, opacity);
                c.fill_circle(eye - 0.52, hy - 3.55, 0.73, [255, 250, 223], opacity);
            }
        }
        for side in [-1.0, 1.0] {
            c.fill_circle(muzzle + 2.6 * side, hy + 3.2, 0.65, outline, if side < 0.0 { hood } else { 1.0 });
        }
        c.fill_capsule(muzzle - 4.3 * hood, hy + 6.15, muzzle + 1.95, hy + 7.0, 0.62, outline, 1.0);
        c.fill_capsule(muzzle + 1.95, hy + 7.0, muzzle + 5.4, hy + 5.8, 0.62, outline, 1.0);
        if hood > 0.85 && (p.anim_time * 6.0).fract() < 0.62 {
            let pink = [215, 86, 106];
            let tongue_x = muzzle + (p.anim_time * 23.0).sin() * 0.8;
            c.fill_capsule(muzzle, hy + 6.8, tongue_x, hy + 12.4, 0.73, pink, 1.0);
            for side in [-1.0, 1.0] {
                c.fill_capsule(tongue_x, hy + 12.0, tongue_x + side * 1.9, hy + 14.15, 0.59, pink, 1.0);
            }
        }
        c.draw_effects(hx, hy, p, outline);
        return;
    }
    c.fill_ellipse_rot(hx, hy, 13.4, 10.4, 0.12, outline, 1.0);
    c.fill_ellipse_rot(hx, hy, 11.95, 8.95, 0.12, scales, 1.0);
    c.fill_ellipse_rot(hx - 3.1, hy - 4.05, 6.9, 3.3, -0.18, light_scales, 1.0);
    c.fill_ellipse_rot(hx + 2.9, hy + 4.2, 8.45, 3.6, -0.06, belly, 1.0);
    c.fill_capsule(hx + 2.6, hy + 3.9, hx + 10.7, hy + 2.7, 0.65, outline, 1.0);
    c.fill_circle(hx + 9.3, hy - 0.5, 0.75, outline, 1.0);
    if sleeping || p.blink {
        c.fill_capsule(hx - 1.25, hy - 0.7, hx + 4.8, hy - 0.85, 0.85, outline, 1.0);
    } else {
        c.fill_circle(hx + 1.6, hy - 2.4, 4.1, outline, 1.0);
        c.fill_circle(hx + 1.6, hy - 2.4, 3.25, gold, 1.0);
        c.fill_ellipse_rot(hx + 2.25, hy - 2.3, 1.05, 2.35, 0.0, outline, 1.0);
        c.fill_circle(hx + 1.3, hy - 3.6, 0.88, [255, 250, 223], 1.0);
    }
    if !sleeping && (p.anim_time % 4.0 < 0.38 || p.pose == BirdPose::Singing) {
        let tip = hx + 17.0;
        let tongue_y = hy + 4.0 + (p.anim_time * 31.0).sin() * 0.55;
        let pink = [209, 77, 105];
        c.fill_capsule(hx + 10.2, hy + 3.0, tip - 1.2, tongue_y, 0.75, pink, 1.0);
        c.fill_capsule(tip - 1.2, tongue_y, tip + 1.6, tongue_y - 1.55, 0.60, pink, 1.0);
        c.fill_capsule(tip - 1.2, tongue_y, tip + 1.6, tongue_y + 1.25, 0.60, pink, 1.0);
    }
    c.draw_effects(hx, hy, p, outline);
}

fn render_monitor_lizard(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [53, 48, 35];
    let olive = [115, 143, 71];
    let shade = [75, 106, 62];
    let moss = [161, 182, 99];
    let sand = [239, 207, 133];
    let orange = [224, 115, 55];
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = p.walking();
    let spread = neck_display_amount(p);
    let (bob, peck) = common_bob(p);
    let floor = FOOT_Y - p.hop_offset_y;
    let y = if flying { 53.0 + bob } else { floor - 13.0 + bob * 0.5 };
    let step = if walking { p.walk_phase.sin() * 4.8 } else { 0.0 };
    let sway = if sleeping { 0.0 } else { (p.anim_time * 4.2).sin() * 3.0 };
    if !flying {
        c.fill_ellipse_rot(41.0, FOOT_Y - 0.4, 29.0, 2.15, 0.0, ink, 0.23);
    }

    let tail = [(36.0, y + 1.0), (27.0, y + 3.8), (18.2, y + 4.8), (10.8, y + 2.0 + sway), (4.3, y - 2.3 + sway)];
    for (trim, color) in [(0.0, ink), (1.05, shade)] {
        for (i, pair) in tail.windows(2).enumerate() {
            c.fill_capsule(pair[0].0, pair[0].1, pair[1].0, pair[1].1, 5.45 - i as f32 * 1.23 - trim, color, 1.0);
        }
    }
    for (i, &(x, y)) in tail.iter().enumerate().skip(1).take(3) {
        let size = 1.9 - i as f32 * 0.37;
        c.fill_ellipse_rot(x, y - 0.5, size * 0.72, size, -0.31, sand, 0.83);
    }

    for (x, direction, far) in [(34.0, -1.0, true), (52.0, 1.0, true), (37.0, 1.0, false), (56.0, -1.0, false)] {
        let bent = if x < 45.0 { -4.2 } else { 2.9 };
        let knee = (x + bent + step * direction * 0.34, y + if far { 4.7 } else { 7.1 });
        let lift = if walking { (p.walk_phase.cos() * direction).max(0.0) * 2.8 } else { 0.0 };
        let foot = (x + bent + 2.3 + direction * step, if flying { y + 12.2 } else { floor - if far { 4.1 } else { 2.1 } - lift });
        for (r, color) in [(3.15, ink), (1.9, if far { shade } else { olive })] {
            c.fill_capsule(x, y + 1.8, knee.0, knee.1, r, color, 1.0);
            c.fill_capsule(knee.0, knee.1, foot.0, foot.1, r * 0.73, color, 1.0);
        }
        for (dx, dy) in [(3.9, -1.2), (5.05, 0.25), (3.0, 1.15)] {
            c.fill_capsule(foot.0, foot.1, foot.0 + dx, foot.1 + dy, 0.65, ink, 1.0);
        }
    }
    c.fill_ellipse_rot(40.7, y, 17.9, 8.15, -0.12, ink, 1.0);
    c.fill_ellipse_rot(40.7, y, 16.5, 6.9, -0.12, shade, 1.0);
    c.fill_ellipse_rot(40.0, y - 2.2, 13.8, 4.35, -0.12, olive, 1.0);
    for (x, dy) in [(29.0, -1.8), (34.1, -3.0), (39.4, -2.65), (45.1, -3.45), (42.0, 1.7), (35.5, 1.9)] {
        c.fill_ellipse_rot(x, y + dy, 1.53, 0.88, -0.31, sand, 0.88);
    }

    let hx = 64.0 + peck * 3.1 - spread * 6.8;
    let hy = y - if sleeping { 3.0 } else { 10.0 + spread * 12.0 - peck * 8.4 };
    c.fill_capsule(51.8, y - 0.75, hx - 4.1, hy + 3.0, 6.2, ink, 1.0);
    c.fill_capsule(52.0, y - 1.4, hx - 4.0, hy + 2.7, 4.8, olive, 1.0);
    c.fill_capsule(53.5, y + 0.85, hx - 1.8, hy + 4.7, 1.55, sand, 1.0);
    if spread > 0.0 {
        let root = (hx - 2.8, hy + 4.1);
        let outline_points = [
            (-9.1, -15.2), (1.2, -17.6), (11.3, -14.7), (17.8, -7.7),
            (19.0, 2.5), (15.5, 10.6), (8.5, 16.1), (-1.5, 18.0),
            (-12.1, 14.2), (-19.3, 7.2), (-21.0, -2.2), (-17.1, -10.1),
        ];
        let frill = outline_points.map(|(dx, dy)| (root.0 + dx * spread, root.1 + dy * spread));
        c.fill_convex(&frill, orange);
        for (&(x, y), &(tx, ty)) in frill.iter().zip(frill.iter().cycle().skip(1)) {
            c.fill_capsule(x, y, tx, ty, 0.95 * spread, ink, 1.0);
        }
        for &(x, y) in frill.iter().skip(1).step_by(2) {
            let inset = (root.0 + (x - root.0) * 0.82, root.1 + (y - root.1) * 0.82);
            c.fill_capsule(root.0, root.1, inset.0, inset.1, 0.79 * spread, sand, 0.87);
        }
    }

    let turn = spread;
    let snout = hx + 6.5 * (1.0 - turn);
    c.fill_ellipse_rot(hx - 1.8, hy, 9.25, 7.7, 0.03, ink, 1.0);
    c.fill_ellipse_rot(hx - 1.8, hy, 7.95, 6.45, 0.03, olive, 1.0);
    c.fill_ellipse_rot(hx - 3.8, hy - 3.4, 3.95, 1.5, -0.12, moss, 1.0);
    c.fill_ellipse_rot(snout, hy + 2.45, 7.5 - 1.85 * turn, 4.2, -0.12, ink, 1.0);
    c.fill_ellipse_rot(snout, hy + 2.5, 6.15 - 1.7 * turn, 3.0, -0.12, sand, 1.0);
    c.fill_circle(snout + 3.5 - 1.6 * turn, hy + 1.0, 0.74, ink, 1.0);
    c.fill_circle(snout - 1.7, hy + 1.0, 0.67, ink, turn);
    let near_eye = hx - 0.8 - 5.1 * turn;
    for (ex, opacity) in [(near_eye, 1.0), (hx + 3.7, turn)] {
        if sleeping || p.blink {
            c.fill_capsule(ex - 1.65, hy - 1.25, ex + 1.65, hy - 1.37, 0.78, ink, opacity);
        } else {
            c.fill_circle(ex, hy - 2.6, 3.0, ink, opacity);
            c.fill_circle(ex, hy - 2.6, 2.27, [246, 179, 77], opacity);
            c.fill_ellipse_rot(ex + 0.18, hy - 2.53, 0.82, 1.68, 0.0, ink, opacity);
            c.fill_circle(ex - 0.5, hy - 3.33, 0.67, [255, 250, 219], opacity);
        }
    }
    if spread > 0.7 {
        c.fill_ellipse_rot(hx, hy + 4.7, 3.0, 1.95, 0.0, ink, 1.0);
        c.fill_ellipse_rot(hx, hy + 5.45, 1.55, 0.63, 0.0, [211, 104, 83], 1.0);
    } else {
        c.fill_capsule(snout - 1.5, hy + 3.85, snout + 5.0 - 2.4 * turn, hy + 3.1, 0.59, ink, 1.0);
    }
    c.draw_effects(hx, hy, p, ink);
}

fn render_worm(buf: &mut [u8], scale: f32, age: f32, facing_right: bool) {
    let mut c = Canvas::new(buf, FOOD_SIZE, FOOD_SIZE, !facing_right);
    let reveal = (age / 0.65).clamp(0.15, 1.0);
    let center = FOOD_SIZE as f32 * 0.5;
    let mut segments = [(0.0, 0.0); 7];
    for (i, point) in segments.iter_mut().enumerate() {
        let arch = (age * 10.0 - i as f32 * 0.7).sin().max(0.0);
        let x = center + (i as f32 - 3.0) * (3.6 + 0.25 * (age * 10.0).sin()) * scale * reveal;
        let y = FOOD_FOOT_Y - (2.8 + arch * 4.4 + i as f32 * 0.28) * scale * reveal;
        *point = (x, y);
    }
    c.fill_ellipse_rot(center, FOOD_FOOT_Y, 11.0 * scale * reveal, 1.2, 0.0, [35, 20, 10], 0.27);
    for pair in segments.windows(2) {
        let (x, y) = pair[0];
        let (next_x, next_y) = pair[1];
        c.fill_capsule(x, y, next_x, next_y, 3.1 * scale * reveal, [89, 44, 35], 1.0);
    }
    for (i, &(x, y)) in segments.iter().enumerate() {
        let color = if i % 2 == 0 { [230, 131, 99] } else { [204, 96, 76] };
        c.fill_circle(x, y, 2.45 * scale * reveal, color, 1.0);
        c.fill_circle(x, y - scale * reveal, 0.75 * scale * reveal, [255, 191, 151], 0.8);
    }
    let (head_x, head_y) = segments[6];
    c.fill_circle(head_x + scale, head_y - scale * 0.5, 0.75 * scale * reveal, [50, 29, 26], 1.0);
}

pub fn render_food(buf: &mut [u8], appearance: FoodAppearance, scale: f32) {
    let kind = match appearance {
        FoodAppearance::Treat(kind) => kind,
        FoodAppearance::Worm { age, facing_right } => {
            render_worm(buf, scale, age, facing_right);
            return;
        }
        FoodAppearance::ThrownBamboo { angle } => {
            let mut c = Canvas::new(buf, FOOD_SIZE, FOOD_SIZE, false);
            draw_bamboo_sprig(&mut c, (18.0, 18.0), angle, scale);
            return;
        }
        FoodAppearance::ThrownBanana { angle } => {
            let mut c = Canvas::new(buf, FOOD_SIZE, FOOD_SIZE, false);
            draw_banana(&mut c, 18.0, 18.0, 0.78, angle, scale);
            return;
        }
    };
    let mut c = Canvas::new(buf, FOOD_SIZE, FOOD_SIZE, false);
    let s = scale.clamp(0.15, 1.0);
    let cx = 18.0;
    let cy = FOOD_FOOT_Y - 10.0 * s;

    // Ground shadow
    c.fill_ellipse_rot(cx, FOOD_FOOT_Y - 0.5, 9.5 * s, 2.0 * s, 0.0, [15, 20, 30], 0.30 * s);

    match kind {
        // Chim sẻ: Gói hạt kê (túi giấy kraft cột nơ vàng + hạt kê)
        PetKind::Bird | PetKind::Fish => {
            let out = [92, 58, 28];
            let bag = [218, 174, 114];
            let bag_light = [238, 204, 152];
            let ribbon = [245, 192, 36];
            // Bag top frill
            c.fill_triangle(
                (cx - 5.5 * s, cy - 11.5 * s),
                (cx + 5.5 * s, cy - 11.5 * s),
                (cx, cy - 4.0 * s),
                out,
                0.95,
            );
            c.fill_triangle(
                (cx - 4.3 * s, cy - 10.4 * s),
                (cx + 4.3 * s, cy - 10.4 * s),
                (cx, cy - 4.8 * s),
                bag_light,
                1.0,
            );
            // Plump pouch body
            c.fill_ellipse_rot(cx, cy + 2.2 * s, 9.2 * s, 8.6 * s, 0.0, out, 0.95);
            c.fill_ellipse_rot(cx, cy + 2.2 * s, 7.9 * s, 7.3 * s, 0.0, bag, 1.0);
            // Yellow ribbon tie
            c.fill_capsule(cx - 5.0 * s, cy - 5.6 * s, cx + 5.0 * s, cy - 5.6 * s, 1.8 * s, out, 0.9);
            c.fill_capsule(cx - 4.6 * s, cy - 5.6 * s, cx + 4.6 * s, cy - 5.6 * s, 1.2 * s, ribbon, 1.0);
            // Cute seed emblem on the packet
            c.fill_ellipse_rot(cx - 2.2 * s, cy + 2.5 * s, 2.2 * s, 1.4 * s, -0.4, [255, 224, 72], 1.0);
            c.fill_ellipse_rot(cx + 2.2 * s, cy + 1.5 * s, 2.2 * s, 1.4 * s, 0.4, [255, 210, 48], 1.0);
            c.fill_ellipse_rot(cx, cy + 5.0 * s, 2.2 * s, 1.4 * s, 0.1, [255, 232, 96], 1.0);
        }

        // Đại bàng: Con cá tươi
        PetKind::Eagle | PetKind::Owl => {
            let out = [22, 56, 86];
            let fish = [72, 168, 224];
            let belly = [212, 238, 252];
            let fin = [242, 108, 86];
            // Tail fin
            c.fill_triangle(
                (cx - 6.5 * s, cy + 1.0 * s),
                (cx - 14.0 * s, cy - 5.5 * s),
                (cx - 14.0 * s, cy + 7.5 * s),
                out,
                0.95,
            );
            c.fill_triangle(
                (cx - 7.0 * s, cy + 1.0 * s),
                (cx - 12.6 * s, cy - 4.0 * s),
                (cx - 12.6 * s, cy + 6.0 * s),
                fin,
                1.0,
            );
            // Body
            c.fill_ellipse_rot(cx + 1.0 * s, cy + 1.0 * s, 10.5 * s, 6.2 * s, 0.0, out, 0.95);
            c.fill_ellipse_rot(cx + 1.0 * s, cy + 1.0 * s, 9.2 * s, 5.0 * s, 0.0, fish, 1.0);
            c.fill_ellipse_rot(cx + 1.2 * s, cy + 3.0 * s, 7.2 * s, 2.4 * s, 0.0, belly, 0.92);
            // Eye
            c.fill_circle(cx + 6.2 * s, cy - 0.5 * s, 1.5 * s, [20, 24, 30], 1.0);
            c.fill_circle(cx + 6.6 * s, cy - 0.9 * s, 0.55 * s, [255, 255, 255], 0.95);
        }

        // Vịt: Ổ bánh mì vàng giòn
        PetKind::Duck => {
            let out = [108, 62, 22];
            let crust = [232, 162, 68];
            let top = [252, 212, 134];
            c.fill_ellipse_rot(cx, cy + 2.0 * s, 12.0 * s, 7.2 * s, -0.08, out, 0.95);
            c.fill_ellipse_rot(cx, cy + 2.0 * s, 10.6 * s, 5.9 * s, -0.08, crust, 1.0);
            c.fill_ellipse_rot(cx, cy + 0.3 * s, 8.2 * s, 3.0 * s, -0.08, top, 0.85);
            // Bread score marks
            c.fill_capsule(cx - 4.5 * s, cy - 2.0 * s, cx - 2.5 * s, cy + 2.2 * s, 0.9 * s, out, 0.8);
            c.fill_capsule(cx, cy - 2.5 * s, cx + 2.0 * s, cy + 1.8 * s, 0.9 * s, out, 0.8);
            c.fill_capsule(cx + 4.5 * s, cy - 2.0 * s, cx + 6.2 * s, cy + 2.0 * s, 0.9 * s, out, 0.8);
        }

        // Gà: Bắp ngô vàng tươi có lá xanh
        PetKind::Chicken | PetKind::Rooster | PetKind::Chick => {
            let out = [72, 64, 18];
            let corn = [255, 212, 42];
            let kernel = [238, 172, 18];
            let leaf = [68, 178, 76];
            // Corn cob
            c.fill_ellipse_rot(cx, cy - 1.5 * s, 6.2 * s, 10.5 * s, 0.25, out, 0.95);
            c.fill_ellipse_rot(cx, cy - 1.5 * s, 4.9 * s, 9.2 * s, 0.25, corn, 1.0);
            // Kernel dots
            c.fill_circle(cx - 1.0 * s, cy - 5.5 * s, 1.1 * s, kernel, 0.9);
            c.fill_circle(cx + 2.2 * s, cy - 3.5 * s, 1.1 * s, kernel, 0.9);
            c.fill_circle(cx - 1.5 * s, cy - 1.0 * s, 1.1 * s, kernel, 0.9);
            c.fill_circle(cx + 1.5 * s, cy + 1.0 * s, 1.1 * s, kernel, 0.9);
            // Green husk leaves wrapping the bottom
            c.fill_ellipse_rot(cx - 5.2 * s, cy + 3.5 * s, 3.6 * s, 7.2 * s, -0.45, out, 0.92);
            c.fill_ellipse_rot(cx - 5.2 * s, cy + 3.5 * s, 2.5 * s, 6.0 * s, -0.45, leaf, 1.0);
            c.fill_ellipse_rot(cx + 3.5 * s, cy + 4.5 * s, 3.6 * s, 6.8 * s, 0.55, out, 0.92);
            c.fill_ellipse_rot(cx + 3.5 * s, cy + 4.5 * s, 2.5 * s, 5.6 * s, 0.55, leaf, 1.0);
        }

        // Chó: Khúc xương trắng có nơ đỏ
        PetKind::Dog | PetKind::Fox => {
            let out = [82, 74, 68];
            let bone = [250, 246, 238];
            let bow = [232, 52, 68];
            // Bone ends (4 circles)
            for &(dx, dy) in &[(-8.5, -2.5), (-8.5, 2.8), (8.5, -2.5), (8.5, 2.8)] {
                c.fill_circle(cx + dx * s, cy + 2.0 * s + dy * s, 4.0 * s, out, 0.95);
            }
            c.fill_capsule(cx - 8.0 * s, cy + 2.0 * s, cx + 8.0 * s, cy + 2.0 * s, 4.0 * s, out, 0.95);
            for &(dx, dy) in &[(-8.5, -2.5), (-8.5, 2.8), (8.5, -2.5), (8.5, 2.8)] {
                c.fill_circle(cx + dx * s, cy + 2.0 * s + dy * s, 2.9 * s, bone, 1.0);
            }
            c.fill_capsule(cx - 8.0 * s, cy + 2.0 * s, cx + 8.0 * s, cy + 2.0 * s, 2.8 * s, bone, 1.0);
            // Cute little red bow in the middle
            c.fill_triangle((cx, cy + 2.0 * s), (cx - 4.5 * s, cy - 2.0 * s), (cx - 4.5 * s, cy + 5.5 * s), bow, 1.0);
            c.fill_triangle((cx, cy + 2.0 * s), (cx + 4.5 * s, cy - 2.0 * s), (cx + 4.5 * s, cy + 5.5 * s), bow, 1.0);
            c.fill_circle(cx, cy + 2.0 * s, 1.8 * s, [192, 28, 42], 1.0);
        }

        // Rắn: Quả trứng trắng đốm xanh pastel
        PetKind::Snake | PetKind::MonitorLizard => {
            let out = [72, 82, 68];
            let egg = [252, 250, 242];
            let spot = [132, 212, 146];
            c.fill_ellipse_rot(cx, cy + 1.0 * s, 8.2 * s, 10.4 * s, 0.0, out, 0.95);
            c.fill_ellipse_rot(cx, cy + 1.0 * s, 6.9 * s, 9.1 * s, 0.0, egg, 1.0);
            c.fill_circle(cx - 2.6 * s, cy - 2.5 * s, 2.1 * s, spot, 0.9);
            c.fill_circle(cx + 2.8 * s, cy + 2.2 * s, 2.4 * s, spot, 0.9);
            c.fill_circle(cx - 1.2 * s, cy + 5.2 * s, 1.6 * s, spot, 0.85);
            c.fill_circle(cx + 2.2 * s, cy - 4.8 * s, 1.3 * s, [255, 255, 255], 0.85);
        }

        // Khủng long cánh: Cá cổ đại xanh tím
        PetKind::Pterodactyl => {
            let out = [36, 42, 78];
            let fish = [110, 188, 232];
            let fin = [245, 166, 62];
            c.fill_triangle((cx - 6.0 * s, cy + 1.0 * s), (cx - 14.0 * s, cy - 5.0 * s), (cx - 14.0 * s, cy + 7.0 * s), out, 0.95);
            c.fill_triangle((cx - 6.5 * s, cy + 1.0 * s), (cx - 12.5 * s, cy - 3.6 * s), (cx - 12.5 * s, cy + 5.6 * s), fin, 1.0);
            c.fill_ellipse_rot(cx + 1.0 * s, cy + 1.0 * s, 10.2 * s, 6.0 * s, 0.0, out, 0.95);
            c.fill_ellipse_rot(cx + 1.0 * s, cy + 1.0 * s, 8.9 * s, 4.8 * s, 0.0, fish, 1.0);
            c.fill_circle(cx + 6.0 * s, cy - 0.5 * s, 1.5 * s, [20, 24, 30], 1.0);
        }

        // Khủng long bạo chúa: Đùi thịt nướng hoạt hình (Meat on Bone)
        PetKind::TRex => {
            let out = [82, 34, 22];
            let meat = [208, 76, 52];
            let meat_hi = [242, 134, 98];
            let bone = [250, 244, 232];
            // Bone stick
            c.fill_capsule(cx - 12.0 * s, cy + 2.0 * s, cx + 12.0 * s, cy + 2.0 * s, 2.8 * s, out, 0.95);
            c.fill_capsule(cx - 11.5 * s, cy + 2.0 * s, cx + 11.5 * s, cy + 2.0 * s, 1.8 * s, bone, 1.0);
            c.fill_circle(cx - 12.0 * s, cy + 0.5 * s, 2.4 * s, bone, 1.0);
            c.fill_circle(cx - 12.0 * s, cy + 3.5 * s, 2.4 * s, bone, 1.0);
            c.fill_circle(cx + 12.0 * s, cy + 0.5 * s, 2.4 * s, bone, 1.0);
            c.fill_circle(cx + 12.0 * s, cy + 3.5 * s, 2.4 * s, bone, 1.0);
            // Juicy meat chunk
            c.fill_ellipse_rot(cx, cy + 1.8 * s, 9.2 * s, 7.2 * s, 0.0, out, 0.95);
            c.fill_ellipse_rot(cx, cy + 1.8 * s, 7.9 * s, 5.9 * s, 0.0, meat, 1.0);
            c.fill_ellipse_rot(cx - 1.5 * s, cy - 0.8 * s, 4.5 * s, 2.2 * s, -0.2, meat_hi, 0.85);
        }

        // Mèo: Cá ngừ bạc thắt nơ hồng
        PetKind::Cat | PetKind::Spider => {
            let out = [46, 56, 72];
            let fish = [168, 198, 224];
            let bow = [255, 118, 162];
            c.fill_triangle((cx - 6.0 * s, cy + 1.5 * s), (cx - 13.5 * s, cy - 4.5 * s), (cx - 13.5 * s, cy + 7.2 * s), out, 0.95);
            c.fill_triangle((cx - 6.5 * s, cy + 1.5 * s), (cx - 12.2 * s, cy - 3.2 * s), (cx - 12.2 * s, cy + 5.8 * s), fish, 1.0);
            c.fill_ellipse_rot(cx + 1.0 * s, cy + 1.5 * s, 10.0 * s, 5.8 * s, 0.0, out, 0.95);
            c.fill_ellipse_rot(cx + 1.0 * s, cy + 1.5 * s, 8.7 * s, 4.6 * s, 0.0, fish, 1.0);
            c.fill_circle(cx + 5.8 * s, cy + 0.2 * s, 1.4 * s, [24, 28, 36], 1.0);
            // Cute pink bow on tail
            c.fill_circle(cx - 6.8 * s, cy + 1.5 * s, 2.2 * s, bow, 1.0);
        }

        // Thỏ: Củ cà rốt cam có lá xanh
        PetKind::Rabbit | PetKind::Worm | PetKind::Goat | PetKind::Horse
        | PetKind::Pig | PetKind::Cow | PetKind::Buffalo | PetKind::Sheep => {
            let out = [112, 54, 16];
            let carrot = [252, 128, 32];
            let leaf = [66, 184, 72];
            // Green leafy top
            c.fill_ellipse_rot(cx + 8.5 * s, cy - 5.5 * s, 4.8 * s, 2.2 * s, -0.6, [32, 92, 36], 0.9);
            c.fill_ellipse_rot(cx + 8.5 * s, cy - 5.5 * s, 3.8 * s, 1.4 * s, -0.6, leaf, 1.0);
            c.fill_ellipse_rot(cx + 9.5 * s, cy - 2.0 * s, 4.6 * s, 2.0 * s, -0.1, [32, 92, 36], 0.9);
            c.fill_ellipse_rot(cx + 9.5 * s, cy - 2.0 * s, 3.6 * s, 1.3 * s, -0.1, leaf, 1.0);
            // Tapered orange carrot body
            c.fill_triangle((cx + 7.5 * s, cy - 5.0 * s), (cx + 5.0 * s, cy + 4.5 * s), (cx - 12.0 * s, cy + 5.0 * s), out, 0.95);
            c.fill_triangle((cx + 6.4 * s, cy - 3.6 * s), (cx + 4.4 * s, cy + 3.4 * s), (cx - 10.2 * s, cy + 4.0 * s), carrot, 1.0);
            c.fill_circle(cx + 5.0 * s, cy - 0.5 * s, 4.5 * s, carrot, 1.0);
        }

        // Gấu trúc: Đốt tre xanh tươi
        PetKind::Panda => {
            let out = [24, 74, 32];
            let bam = [88, 192, 82];
            let bam_hi = [156, 232, 132];
            c.fill_capsule(cx - 10.0 * s, cy + 3.5 * s, cx + 10.0 * s, cy - 2.5 * s, 4.2 * s, out, 0.95);
            c.fill_capsule(cx - 9.5 * s, cy + 3.4 * s, cx + 9.5 * s, cy - 2.4 * s, 3.0 * s, bam, 1.0);
            // Bamboo node ring
            c.fill_capsule(cx - 1.0 * s, cy - 3.0 * s, cx + 1.0 * s, cy + 3.5 * s, 1.3 * s, bam_hi, 0.95);
            // Little leaf
            c.fill_ellipse_rot(cx + 6.0 * s, cy - 6.8 * s, 5.0 * s, 2.2 * s, -0.5, out, 0.9);
            c.fill_ellipse_rot(cx + 6.0 * s, cy - 6.8 * s, 3.9 * s, 1.4 * s, -0.5, bam_hi, 1.0);
        }

        // Rồng con: Trái ớt đỏ cay
        PetKind::Dragon => {
            let out = [108, 18, 22];
            let chili = [238, 42, 42];
            let stem = [64, 172, 68];
            c.fill_capsule(cx + 6.5 * s, cy - 4.0 * s, cx + 10.5 * s, cy - 8.0 * s, 1.6 * s, stem, 1.0);
            c.fill_ellipse_rot(cx + 2.0 * s, cy - 0.5 * s, 7.5 * s, 4.8 * s, -0.35, out, 0.95);
            c.fill_triangle((cx + 3.0 * s, cy - 4.0 * s), (cx - 11.5 * s, cy + 6.0 * s), (cx + 2.0 * s, cy + 4.5 * s), out, 0.95);
            c.fill_ellipse_rot(cx + 2.0 * s, cy - 0.5 * s, 6.2 * s, 3.6 * s, -0.35, chili, 1.0);
            c.fill_triangle((cx + 2.2 * s, cy - 2.8 * s), (cx - 9.8 * s, cy + 5.0 * s), (cx + 1.4 * s, cy + 3.4 * s), chili, 1.0);
            c.fill_ellipse_rot(cx + 2.5 * s, cy - 1.8 * s, 2.8 * s, 1.0 * s, -0.3, [255, 168, 168], 0.8);
        }

        PetKind::Butterfly | PetKind::Bee => {
            let nectar_y = FOOD_FOOT_Y - 5.0 * s;
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.0;
                c.fill_circle(cx + a.cos() * 4.9 * s, nectar_y + a.sin() * 4.9 * s, 3.6 * s, [230, 127, 167], 1.0);
            }
            c.fill_circle(cx, nectar_y, 3.5 * s, [255, 211, 92], 1.0);
        }
        PetKind::Ghost => {
            let light = [255, 246, 173];
            c.fill_ellipse_rot(cx, cy, 7.2 * s, 7.2 * s, 0.0, [154, 177, 222], 0.27);
            for (dx, dy) in [(8.0, 0.0), (0.0, 8.0), (-8.0, 0.0), (0.0, -8.0)] {
                c.fill_triangle((cx + dx * s, cy + dy * s), (cx - dy * 0.36 * s, cy - dx * 0.36 * s),
                    (cx + dy * 0.36 * s, cy + dx * 0.36 * s), light, 1.0);
            }
            c.fill_circle(cx, cy, 2.45 * s, [255, 255, 231], 1.0);
        }
        PetKind::Skeleton | PetKind::Mummy | PetKind::Werewolf | PetKind::Witch | PetKind::Pumpkin => {
            // Glowing cyan will-o'-the-wisp soul orb
            c.fill_circle(cx, cy, 7.8 * s, [78, 198, 228], 0.28);
            c.fill_ellipse_rot(cx, cy - 1.5 * s, 3.6 * s, 5.4 * s, 0.0, [118, 232, 248], 0.85);
            c.fill_circle(cx, cy + 0.5 * s, 2.6 * s, [224, 252, 255], 0.96);
        }
        PetKind::Monkey => draw_banana(&mut c, cx, cy, s, 0.0, 1.0),
        PetKind::Bat => {
            let plum = [107, 52, 112];
            c.fill_capsule(cx, cy - 6.0 * s, cx + 2.0 * s, cy - 11.0 * s, 0.95 * s, [79, 109, 48], 1.0);
            for (dx, dy) in [(-4.5, -2.0), (4.05, -1.8), (0.0, 4.0)] {
                let (x, y) = (cx + dx * s, cy + dy * s);
                c.fill_circle(x, y, 5.0 * s, [55, 34, 67], 1.0);
                c.fill_circle(x, y, 3.85 * s, plum, 1.0);
                c.fill_circle(x - 1.05 * s, y - 1.2 * s, 1.12 * s, [194, 119, 166], 1.0);
            }
        }
        PetKind::Spaceship | PetKind::Rocket | PetKind::Ufo | PetKind::Satellite | PetKind::SpaceBot => {
            // Glowing plasma energy cell / star battery
            let out = [22, 26, 48];
            c.fill_capsule(cx, cy - 6.0 * s, cx, cy + 6.0 * s, 6.2 * s, out, 1.0);
            c.fill_capsule(cx, cy - 5.5 * s, cx, cy + 5.5 * s, 5.0 * s, [76, 88, 114], 1.0);
            c.fill_capsule(cx, cy - 2.6 * s, cx, cy + 2.6 * s, 4.2 * s, [52, 224, 255], 0.96);
            c.fill_capsule(cx - 1.2 * s, cy - 2.4 * s, cx - 1.2 * s, cy + 2.4 * s, 1.5 * s, [224, 254, 255], 0.95);
            // Battery cap
            c.fill_capsule(cx - 2.4 * s, cy - 10.0 * s, cx + 2.4 * s, cy - 10.0 * s, 1.8 * s, [255, 206, 68], 1.0);
        }
        PetKind::Alien | PetKind::Astronaut | PetKind::Comet => {
            // Glowing cosmic star crystal
            let out = [28, 22, 56];
            c.fill_triangle(
                (cx, cy - 11.0 * s),
                (cx - 6.5 * s, cy + 1.0 * s),
                (cx + 6.5 * s, cy + 1.0 * s),
                out,
                1.0,
            );
            c.fill_triangle(
                (cx, cy + 10.5 * s),
                (cx - 6.5 * s, cy + 1.0 * s),
                (cx + 6.5 * s, cy + 1.0 * s),
                out,
                1.0,
            );
            c.fill_triangle(
                (cx, cy - 9.2 * s),
                (cx - 5.0 * s, cy + 0.8 * s),
                (cx + 5.0 * s, cy + 0.8 * s),
                [172, 118, 255],
                1.0,
            );
            c.fill_triangle(
                (cx, cy + 8.6 * s),
                (cx - 5.0 * s, cy + 0.8 * s),
                (cx + 5.0 * s, cy + 0.8 * s),
                [108, 72, 214],
                1.0,
            );
            c.fill_triangle(
                (cx, cy - 7.5 * s),
                (cx - 2.5 * s, cy + 0.5 * s),
                (cx + 1.5 * s, cy + 0.5 * s),
                [234, 222, 255],
                0.88,
            );
        }
        PetKind::Penguin | PetKind::PolarBear | PetKind::Whale | PetKind::Seal => {
            // Silver Arctic fish treat
            let out = [26, 46, 74];
            c.fill_ellipse_rot(cx + 1.5 * s, cy, 8.2 * s, 4.4 * s, 0.0, out, 1.0);
            c.fill_ellipse_rot(cx + 1.5 * s, cy, 7.0 * s, 3.3 * s, 0.0, [132, 198, 238], 1.0);
            c.fill_ellipse_rot(cx + 1.5 * s, cy - 0.8 * s, 5.4 * s, 1.6 * s, 0.0, [224, 246, 255], 0.9);
            c.fill_triangle((cx - 5.0 * s, cy), (cx - 10.5 * s, cy - 4.2 * s), (cx - 10.5 * s, cy + 4.2 * s), [88, 152, 206], 1.0);
            c.fill_circle(cx + 5.8 * s, cy - 0.6 * s, 1.1 * s, out, 1.0);
        }
        PetKind::Snowman | PetKind::Bigfoot | PetKind::SnowyOwl | PetKind::Reindeer | PetKind::ArcticFox => {
            // Festive winter candy cane / frost berry
            let out = [86, 24, 34];
            c.fill_capsule(cx, cy + 8.0 * s, cx, cy - 4.0 * s, 2.8 * s, out, 1.0);
            c.fill_capsule(cx, cy - 4.0 * s, cx + 4.8 * s, cy - 6.0 * s, 2.8 * s, out, 1.0);
            c.fill_capsule(cx, cy + 7.5 * s, cx, cy - 4.0 * s, 1.9 * s, [248, 250, 255], 1.0);
            c.fill_capsule(cx, cy - 4.0 * s, cx + 4.5 * s, cy - 5.8 * s, 1.9 * s, [226, 52, 58], 1.0);
            c.fill_capsule(cx - 1.5 * s, cy + 3.0 * s, cx + 1.5 * s, cy + 1.5 * s, 1.1 * s, [226, 52, 58], 1.0);
            c.fill_capsule(cx - 1.5 * s, cy - 1.2 * s, cx + 1.5 * s, cy - 2.7 * s, 1.1 * s, [226, 52, 58], 1.0);
        }
        PetKind::Crab | PetKind::SeaTurtle | PetKind::Seagull | PetKind::Pelican
        | PetKind::Starfish | PetKind::HermitCrab | PetKind::Flamingo | PetKind::Dolphin | PetKind::BeachDog => {
            // Fresh tropical coconut drink with straw!
            let out = [56, 36, 22];
            c.fill_capsule(cx + 2.0 * s, cy - 4.0 * s, cx + 7.5 * s, cy - 12.0 * s, 1.2 * s, [246, 86, 118], 1.0);
            c.fill_circle(cx, cy + 1.0 * s, 8.2 * s, out, 1.0);
            c.fill_circle(cx, cy + 1.0 * s, 7.0 * s, [118, 76, 42], 1.0);
            c.fill_ellipse_rot(cx, cy - 3.0 * s, 5.4 * s, 2.2 * s, 0.0, [248, 246, 240], 1.0);
            c.fill_ellipse_rot(cx, cy - 3.0 * s, 3.8 * s, 1.2 * s, 0.0, [188, 238, 248], 0.9);
        }
    }
}

// ============================================================================
// PTERODACTYL (Khủng long cánh tím-hồng có mào đầu dài & cánh màng lớn)
// ============================================================================
fn render_pterodactyl(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [36, 42, 64];
    let back = [77, 91, 134];
    let light = [122, 146, 183];
    let sail = [225, 155, 131];
    let rib = [157, 93, 101];
    let cream = [242, 224, 187];
    let (bob, peck) = common_bob(p);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let spread = flying || p.pose == BirdPose::WingStretch;
    let flap = if flying { p.wing_stroke(1.) } else { (p.action_time * 9.0).sin() };
    let y = if flying { 54.0 + bob } else { 65.0 + bob };
    let foot = FOOT_Y - p.hop_offset_y;
    if !flying {
        c.fill_ellipse_rot(43.0, foot, 18.0, 2.1, 0.0, ink, 0.26);
        for offset in [-6.0, 6.0] {
            let toe = 43.0 + offset + (p.walk_phase + offset).sin() * 2.2;
            c.fill_capsule(43.0 + offset, y + 5.0, toe, foot - 2.0, 1.6, ink, 1.0);
            c.fill_capsule(toe - 1.0, foot - 1.5, toe + 4.0, foot - 1.5, 1.2, rib, 1.0);
        }
    }
    if spread {
        let far_tip = (28.0, y - 31.0 + flap * 10.0);
        c.fill_triangle((46.0, y - 5.0), far_tip, (15.0, y - 4.0), ink, 1.0);
        c.fill_triangle((43.5, y - 6.0), (far_tip.0, far_tip.1 + 3.0), (18.0, y - 5.0), rib, 1.0);
    }
    c.fill_ellipse_rot(43.0, y, 15.3, 8.6, -0.28, ink, 1.0);
    c.fill_ellipse_rot(43.0, y, 13.8, 7.1, -0.28, back, 1.0);
    c.fill_ellipse_rot(48.0, y + 2.5, 8.2, 3.9, -0.35, cream, 0.94);

    let shoulder = (46.0, y - 4.0);
    let tip = if spread { (9.0, y - 12.0 - flap * 18.0) } else { (24.0, y + 6.0) };
    let elbow = if spread { (30.0, y + 10.3) } else { (36.0, y + 7.6) };
    c.fill_triangle(shoulder, tip, elbow, ink, 1.0);
    c.fill_triangle((44.0, y - 2.0), (tip.0 + 3.0, tip.1 + 1.3), (elbow.0, elbow.1 - 1.8), sail, 1.0);
    c.fill_capsule(shoulder.0, shoulder.1, tip.0 + 1.4, tip.1 + 0.5, 1.1, back, 1.0);
    c.fill_capsule(shoulder.0 - 1.5, shoulder.1 + 1.5, elbow.0, elbow.1 - 2.0, 0.7, rib, 0.85);

    let hx = 54.0 + peck * 4.0;
    let hy = y - if sleeping { 8.0 } else { 15.0 } + peck * 11.0;
    c.fill_capsule(48.0, y - 2.0, hx, hy + 2.0, 5.0, ink, 1.0);
    c.fill_capsule(48.0, y - 2.0, hx, hy + 2.0, 3.6, light, 1.0);
    c.fill_triangle((hx - 2.0, hy + 1.0), (hx - 27.0, hy - 19.0), (hx + 5.0, hy - 7.0), ink, 1.0);
    c.fill_triangle((hx - 2.0, hy - 1.2), (hx - 21.0, hy - 16.2), (hx + 3.0, hy - 6.4), sail, 1.0);
    c.fill_triangle((hx + 1.0, hy - 6.0), (hx + 24.0, hy + 2.5), (hx + 1.0, hy + 5.4), ink, 1.0);
    c.fill_triangle((hx + 1.0, hy - 4.6), (hx + 20.5, hy + 2.3), (hx + 1.0, hy + 4.2), cream, 1.0);
    c.fill_ellipse_rot(hx, hy, 9.0, 7.8, 0.08, ink, 1.0);
    c.fill_ellipse_rot(hx, hy, 7.8, 6.5, 0.08, light, 1.0);
    if sleeping || p.blink {
        c.fill_capsule(hx + 0.9, hy - 1.0, hx + 5.2, hy - 0.7, 0.8, ink, 1.0);
    } else {
        c.fill_circle(hx + 3.3, hy - 1.2, 2.5, ink, 1.0);
        c.fill_circle(hx + 3.9, hy - 2.0, 0.82, [255, 248, 224], 1.0);
    }
    c.draw_effects(hx, hy, p, ink);
}

fn render_trex(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [23, 51, 45];
    let green = [86, 152, 98];
    let green_dark = [48, 112, 80];
    let highlight = [143, 189, 115];
    let belly = [216, 200, 126];
    let ivory = [255, 239, 195];

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking();
    let is_pecking = p.pose == BirdPose::Pecking;
    let is_singing = p.pose == BirdPose::Singing;
    let (bob, peck_dip) = common_bob(p);

    let bx = 40.0;
    let by = if is_flying { 49.0 + bob } else { 57.5 + bob };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx, FOOT_Y - 0.5, 19.0 * s, 2.8 * s, 0.0, [15, 20, 30], 0.34 * s);
    }

    let wag = (p.anim_time * 2.5).sin() * 2.0;
    c.fill_triangle((37.0, by - 4.0), (6.0, by - 2.0 + wag), (27.0, by + 11.0), outline, 1.0);
    c.fill_capsule(19.0, by + 3.0 + wag * 0.5, 34.0, by + 4.0, 5.0, outline, 1.0);
    c.fill_triangle((36.0, by - 2.6), (10.0, by - 1.3 + wag), (28.0, by + 8.8), green_dark, 1.0);
    c.fill_capsule(18.0, by + 1.8 + wag * 0.5, 32.0, by + 3.0, 1.1, green, 1.0);

    // Big stomping hind legs
    let foot_y = FOOT_Y - p.hop_offset_y;
    let (l_dx, l_lift, r_dx, r_lift) = if is_walking {
        let s = p.walk_phase.sin();
        (s * 6.0, (-p.walk_phase.cos()).max(0.0) * 4.0, -s * 6.0, (p.walk_phase.cos()).max(0.0) * 4.0)
    } else if is_flying {
        let s = p.flap_phase.sin();
        (s * 5.0, 3.0, -s * 5.0, 3.0)
    } else {
        (0.0, 0.0, 0.0, 0.0)
    };
    let leg_y = if is_flying { by + 18.0 } else { foot_y - 3.4 };
    // Back leg
    c.fill_capsule(bx - 7.0, by + 8.0, bx - 8.0 + l_dx, leg_y - l_lift, 4.8, outline, 0.95);
    c.fill_capsule(bx - 7.0, by + 8.0, bx - 8.0 + l_dx, leg_y - l_lift, 3.5, green_dark, 1.0);
    c.fill_capsule(bx - 9.0 + l_dx, leg_y - l_lift, bx - 4.0 + l_dx, leg_y - l_lift, 3.25, outline, 1.0);

    // Muscular torso
    let tilt = if is_pecking { -0.3 + peck_dip * 0.45 } else { -0.35 };
    c.fill_ellipse_rot(bx, by, 17.5, 13.8, tilt, outline, 0.95);
    c.fill_ellipse_rot(bx, by, 16.0, 12.3, tilt, green, 1.0);
    c.fill_ellipse_rot(bx + 7.0, by + 4.0, 8.6, 7.5, tilt, belly, 1.0);
    c.fill_ellipse_rot(bx - 4.0, by - 7.0, 9.5, 3.0, tilt, highlight, 0.78);

    for i in 0..3 {
        let x = bx - 12.0 + i as f32 * 4.0;
        c.fill_capsule(x, by - 7.0, x + 2.0, by - 2.0, 1.25, green_dark, 0.9);
    }

    let ankle_x = bx + 1.0 + r_dx;
    let ankle_y = leg_y - r_lift;
    c.fill_capsule(bx + 3.0, by + 8.0, ankle_x, ankle_y, 4.25, outline, 1.0);
    c.fill_capsule(ankle_x, ankle_y, ankle_x + 6.0, ankle_y, 3.2, outline, 1.0);
    c.fill_capsule(ankle_x, ankle_y - 0.6, ankle_x + 5.5, ankle_y - 0.6, 1.9, green_dark, 1.0);
    c.fill_ellipse_rot(bx + 1.0, by + 7.0, 7.2, 8.4, -0.3, outline, 1.0);
    c.fill_ellipse_rot(bx + 1.0, by + 6.8, 5.8, 7.1, -0.3, green, 1.0);
    c.fill_ellipse_rot(bx + 0.2, by + 4.7, 2.8, 3.5, -0.3, highlight, 0.8);
    c.fill_circle(ankle_x + 6.2, ankle_y - 0.8, 1.05, ivory, 1.0);

    let hand_y = by + 1.4 + (p.anim_time * 7.0).sin() * 1.5;
    c.fill_capsule(bx + 10.0, by - 1.5, bx + 12.0, hand_y + 1.0, 2.05, outline, 1.0);
    c.fill_capsule(bx + 12.0, hand_y + 1.0, bx + 17.2, hand_y, 1.85, outline, 1.0);
    c.fill_capsule(bx + 12.0, hand_y + 0.8, bx + 16.6, hand_y - 0.3, 0.9, highlight, 1.0);
    c.fill_circle(bx + 17.8, hand_y - 0.6, 0.75, ivory, 1.0);

    // Big boxy T-Rex head!
    let (hx, hy) = if is_sleeping {
        (bx + 12.0, by - 13.5)
    } else if is_pecking {
        (bx + 15.0 + peck_dip * 4.0, by - 15.0 + peck_dip * 15.0)
    } else if is_singing {
        (bx + 13.0, by - 18.5)
    } else {
        (bx + 13.5, by - 16.5)
    };
    let roar = if is_sleeping { 0.0 } else if is_singing {
        (p.action_time * 10.0).sin().abs() * 5.0 + 2.0
    } else if p.chirp_timer > 0.0 { 2.5 } else { 0.0 };

    let jaw_tip = hy + 6.3 + roar;
    c.fill_triangle((hx - 1.0, hy + 3.1), (hx + 21.0, hy + 2.7), (hx + 18.0, jaw_tip + 1.0), outline, 1.0);
    c.fill_capsule(hx + 1.0, hy + 6.5, hx + 17.5, jaw_tip, 4.1, outline, 1.0);
    c.fill_capsule(hx + 2.0, hy + 7.1, hx + 17.3, jaw_tip + 0.7, 2.45, belly, 1.0);
    if roar > 3.0 {
        c.fill_capsule(hx + 9.0, hy + 5.8 + roar * 0.34, hx + 16.5, jaw_tip - 1.9, 0.95, [207, 116, 114], 1.0);
    }

    c.fill_ellipse_rot(hx + 1.5, hy - 2.2, 10.3, 11.2, 0.12, outline, 1.0);
    c.fill_capsule(hx + 4.0, hy - 1.4, hx + 17.0, hy - 2.2, 7.4, outline, 1.0);
    c.fill_ellipse_rot(hx + 1.5, hy - 2.2, 8.8, 9.5, 0.12, green, 1.0);
    c.fill_capsule(hx + 4.0, hy - 1.5, hx + 17.0, hy - 2.2, 5.8, green, 1.0);
    c.fill_capsule(hx + 7.2, hy - 5.5, hx + 16.3, hy - 5.8, 1.55, highlight, 1.0);
    c.fill_ellipse_rot(hx + 20.0, hy - 3.2, 1.5, 0.95, -0.24, outline, 1.0);
    c.fill_capsule(hx + 4.6, hy + 4.2, hx + 19.5, hy + 3.6, 0.85, outline, 1.0);

    // Cute tiny white teeth along upper jaw!
    for i in 0..3 {
        let tx = hx + 8.5 + i as f32 * 4.7;
        let ty = hy + 4.5 - i as f32 * 0.18;
        c.fill_triangle((tx - 1.2, ty - 0.8), (tx + 1.25, ty - 0.8), (tx + 0.1, ty + 1.6 + roar * 0.16), ivory, 1.0);
    }

    // Eye & cheek
    c.fill_ellipse_rot(hx + 0.8, hy + 1.3, 3.5, 1.9, -0.15, green_dark, 0.85);
    c.fill_circle(hx - 0.6, hy + 1.0, 0.7, highlight, 1.0);
    c.fill_circle(hx + 1.7, hy + 1.6, 0.65, highlight, 1.0);
    let (ex, ey) = (hx + 2.2, hy - 4.4);
    if is_sleeping || p.blink {
        c.fill_capsule(ex - 2.5, ey + 0.4, ex + 2.5, ey + 0.4, 1.05, outline, 1.0);
    } else {
        c.fill_circle(ex, ey, 3.95, outline, 1.0);
        c.fill_circle(ex, ey, 3.0, [250, 174, 67], 1.0);
        c.fill_ellipse_rot(ex + 0.6, ey, 1.15, 2.2, 0.05, outline, 1.0);
        c.fill_circle(ex - 0.55, ey - 1.05, 0.82, ivory, 1.0);
        c.fill_capsule(ex - 3.1, ey - 3.8, ex + 2.5, ey - 2.9, 0.9, highlight, 1.0);
    }

    c.draw_effects(hx, hy, p, outline);
}

// ============================================================================
// CAT (Mèo cam trắng ria mép, tai nhọn, đuôi cong uyển chuyển)
// ============================================================================
fn render_cat(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [82, 46, 44];
    let fur = [233, 143, 80];
    let shine = [255, 186, 115];
    let stripe = [172, 80, 49];
    let cream = [255, 237, 204];
    let pink = [234, 128, 133];

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking();
    let is_pecking = p.pose == BirdPose::Pecking;
    let is_singing = p.pose == BirdPose::Singing;
    let (bob, peck_dip) = common_bob(p);

    let bx = 41.0;
    let by = if is_flying { 50.0 + bob } else if is_sleeping { 66.5 + bob * 0.5 } else { 61.5 + bob };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx + 1.0, FOOT_Y - 0.5, 19.0 * s, 2.6 * s, 0.0, [15, 20, 30], 0.30 * s);
    }

    // Graceful swaying long cat tail!
    let sway = (p.anim_time * 3.2).sin() * 4.0;
    let tail = if is_sleeping {
        [(26.0, by - 0.5), (18.5, by + 3.5), (20.5, by + 8.0), (28.5, by + 9.8), (35.0, by + 8.1)]
    } else {
        [(26.0, by - 0.5), (18.5, by - 5.0), (15.0 + sway * 0.4, by - 14.5), (18.0 + sway, by - 23.8), (23.0 + sway, by - 25.0)]
    };
    for (inset, color) in [(0.0, outline), (1.24, fur)] {
        for (i, pair) in tail.windows(2).enumerate() {
            c.fill_capsule(pair[0].0, pair[0].1, pair[1].0, pair[1].1, 3.95 - i as f32 * 0.19 - inset, color, 1.0);
        }
    }
    c.fill_circle(tail[4].0, tail[4].1, 2.15, stripe, 1.0);

    // 4 nimble cat legs
    let foot_y = FOOT_Y - p.hop_offset_y;
    if !is_sleeping {
        let stride = if is_walking { p.walk_phase.sin() * 6.0 } else if is_flying { p.flap_phase.sin() * 6.5 } else { 0.0 };
        let la = if is_walking { (-p.walk_phase.cos()).max(0.0) * 3.2 } else { 0.0 };
        let lb = if is_walking { (p.walk_phase.cos()).max(0.0) * 3.2 } else { 0.0 };
        let ly = if is_flying { by + 15.0 } else { foot_y - 1.8 };

        c.fill_capsule(bx - 11.0, by + 6.0, bx - 12.0 - stride, ly - lb, 3.2, outline, 0.95);
        c.fill_capsule(bx - 11.0, by + 6.0, bx - 12.0 - stride, ly - lb, 2.1, stripe, 1.0);
        c.fill_capsule(bx + 9.0, by + 6.0, bx + 10.0 + stride, ly - la, 3.2, outline, 0.95);
        c.fill_capsule(bx + 9.0, by + 6.0, bx + 10.0 + stride, ly - la, 2.1, stripe, 1.0);

        c.fill_capsule(bx - 8.0, by + 6.5, bx - 9.0 + stride, ly - la, 3.3, outline, 0.95);
        c.fill_capsule(bx - 8.0, by + 6.5, bx - 9.0 + stride, ly - la, 2.2, fur, 1.0);
        c.fill_capsule(bx + 11.5, by + 6.5, bx + 12.5 - stride, ly - lb, 3.3, outline, 0.95);
        c.fill_capsule(bx + 11.5, by + 6.5, bx + 12.5 - stride, ly - lb, 2.2, cream, 1.0);
        for (x, y) in [(bx - 9.0 + stride, ly - la), (bx + 12.5 - stride, ly - lb)] {
            c.fill_ellipse_rot(x + 0.9, y - 0.3, 3.9, 2.4, -0.07, outline, 1.0);
            c.fill_ellipse_rot(x + 1.1, y - 0.55, 2.75, 1.32, -0.07, cream, 1.0);
        }
    }

    // Sleek cat body + tabby stripes
    c.fill_ellipse_rot(bx, by, 19.5, 11.4, 0.0, outline, 0.95);
    c.fill_ellipse_rot(bx, by, 18.0, 10.0, 0.0, fur, 1.0);
    c.fill_ellipse_rot(bx - 6.0, by - 5.3, 9.3, 3.5, -0.12, shine, 0.82);
    c.fill_ellipse_rot(bx + 2.0, by + 4.2, 13.0, 5.2, 0.0, cream, 0.95);
    c.fill_capsule(bx - 4.0, by - 9.0, bx - 3.0, by - 3.5, 1.6, stripe, 0.85);
    c.fill_capsule(bx + 2.0, by - 9.2, bx + 2.5, by - 3.8, 1.6, stripe, 0.85);

    // Cat head
    let (hx, hy) = if is_sleeping {
        (bx + 13.5, by - 3.5)
    } else if is_pecking {
        (bx + 16.5 + peck_dip * 3.0, by - 8.5 + peck_dip * 11.0)
    } else {
        (bx + 15.0, by - 11.5)
    };

    // Sharp triangular cat ears
    c.fill_triangle((hx - 2.0, hy - 8.0), (hx + 2.0, hy - 20.5), (hx + 7.0, hy - 7.5), outline, 0.95);
    c.fill_triangle((hx - 1.2, hy - 8.2), (hx + 2.0, hy - 18.2), (hx + 6.0, hy - 8.0), fur, 1.0);
    c.fill_triangle((hx - 9.5, hy - 5.5), (hx - 10.5, hy - 19.5), (hx - 1.5, hy - 9.0), outline, 0.95);
    c.fill_triangle((hx - 8.5, hy - 6.2), (hx - 9.5, hy - 17.2), (hx - 2.5, hy - 9.0), fur, 1.0);
    c.fill_triangle((hx - 7.8, hy - 7.5), (hx - 8.6, hy - 14.5), (hx - 4.2, hy - 9.0), pink, 0.9);

    c.fill_ellipse_rot(hx, hy, 14.0, 12.2, 0.06, outline, 1.0);
    c.fill_ellipse_rot(hx, hy, 12.65, 10.85, 0.06, fur, 1.0);
    c.fill_ellipse_rot(hx - 3.5, hy - 6.4, 5.8, 2.9, -0.18, shine, 1.0);
    c.fill_ellipse_rot(hx + 3.3, hy + 4.8, 8.8, 4.8, 0.06, cream, 1.0);

    for stripe_index in 0..3 {
        let x = hx - 5.0 + stripe_index as f32 * 3.2;
        c.fill_capsule(x, hy - 8.3, x + 0.6, hy - 5.3, 0.7, stripe, 0.85);
    }

    // Pink triangle nose and whiskers
    c.fill_triangle((hx + 3.9, hy + 2.55), (hx + 7.8, hy + 2.55), (hx + 5.8, hy + 4.75), pink, 1.0);
    c.fill_capsule(hx + 5.8, hy + 4.5, hx + 5.5, hy + 5.8, 0.5, outline, 1.0);
    c.fill_capsule(hx + 5.5, hy + 5.8, hx + 7.9, hy + 5.45, 0.55, outline, 1.0);
    c.fill_capsule(hx - 6.6, hy + 3.2, hx - 14.0, hy + 1.9, 0.52, outline, 0.85);
    c.fill_capsule(hx - 6.6, hy + 5.0, hx - 14.0, hy + 6.0, 0.52, outline, 0.85);
    c.fill_capsule(hx + 9.5, hy + 2.0, hx + 16.5, hy + 0.5, 0.65, outline, 0.85);
    c.fill_capsule(hx + 9.5, hy + 3.2, hx + 16.8, hy + 3.4, 0.65, outline, 0.85);
    c.fill_capsule(hx + 9.5, hy + 4.4, hx + 16.0, hy + 6.0, 0.65, outline, 0.85);

    // Eye
    for (dx, size) in [(-2.9, 3.3), (7.15, 2.7)] {
        let (ex, ey) = (hx + dx, hy - 1.65);
        if is_sleeping || p.blink || is_singing {
            c.fill_capsule(ex - 1.8, ey + 0.4, ex + 1.8, ey, 0.8, outline, 1.0);
        } else {
            c.fill_ellipse_rot(ex, ey, size, size * 1.04, 0.07, outline, 1.0);
            c.fill_ellipse_rot(ex, ey, size - 0.65, size * 0.83, 0.07, [116, 187, 113], 1.0);
            c.fill_ellipse_rot(ex + 0.3, ey, 1.02, size * 0.69, 0.03, [34, 40, 36], 1.0);
            c.fill_circle(ex + 0.18, ey - 0.95, 0.82, cream, 1.0);
        }
    }

    c.draw_effects(hx, hy, p, outline);
}

// ============================================================================
// RABBIT (Thỏ trắng tai dài hồng & đuôi bông tròn)
// ============================================================================
fn render_rabbit(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [87, 68, 92];
    let fur = [255, 242, 229];
    let shade = [209, 177, 199];
    let pink = [241, 147, 178];

    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking();
    let is_pecking = p.pose == BirdPose::Pecking;
    let (bob, peck_dip) = common_bob(p);

    // Real physics-synced bunny hop: crouch -> spring up & stretch -> land & tuck!
    let air = if is_walking { p.walk_phase.sin().max(0.0) } else { 0.0 };
    let crouch = if is_walking { (-p.walk_phase.sin()).max(0.0) } else { 0.0 };
    let hop_vel = if is_walking && air > 0.01 { p.walk_phase.cos() } else { 0.0 };
    let bunny_hop = air.powf(0.85) * 14.0;
    let body_pitch = if is_walking { -0.10 - hop_vel * 0.24 * air } else { -0.10 };
    let bx = 43.0;
    let by = if is_flying { 50.0 + bob } else { 61.5 + bob * (1.0 - air) - bunny_hop + crouch * 2.4 };

    if !is_flying && p.hop_offset_y < 6.0 {
        let s = (1.0 - (p.hop_offset_y + bunny_hop) / 24.0).clamp(0.32, 1.0);
        c.fill_ellipse_rot(bx, FOOT_Y - 0.5, 15.5 * s, 2.5 * s, 0.0, [15, 20, 30], 0.30 * s);
    }

    // Fluffy cotton-ball tail!
    let tail_dx = -air * 3.2;
    let tail_dy = air * 2.2;
    for (inset, color) in [(0.0, outline), (1.15, fur)] {
        for (x, y, r) in [
            (bx - 17.0 + tail_dx, by + 2.0 + tail_dy, 6.4),
            (bx - 19.9 + tail_dx, by - 0.7 + tail_dy, 3.85),
            (bx - 15.0 + tail_dx, by - 3.2 + tail_dy, 3.8),
        ] {
            c.fill_circle(x, y, r - inset, color, 1.0);
        }
    }

    // Articulated hind feet (kick backward mid-hop, tuck forward on crouch)
    let foot_y = FOOT_Y - p.hop_offset_y - bunny_hop * 0.88;
    if !is_flying {
        let hind_x = bx - 5.0 - air * 10.5 + crouch * 2.2;
        let hind_y = foot_y - 2.2 + air * 4.5;
        let hind_ang = -air * 0.58;
        c.fill_ellipse_rot(hind_x, hind_y, 7.2 + air * 1.6, 3.0, hind_ang, outline, 0.92);
        c.fill_ellipse_rot(hind_x, hind_y, 5.9 + air * 1.4, 2.0, hind_ang, shade, 1.0);
        if air < 0.25 {
            let front_x = bx + 7.5 + air * 4.0;
            c.fill_ellipse_rot(front_x, foot_y - 2.2, 5.8, 2.6, 0.0, outline, 0.92);
            c.fill_ellipse_rot(front_x, foot_y - 2.2, 4.6, 1.7, 0.0, fur, 1.0);
        }
    }

    // Round fluffy body (stretches lengthwise in the air, squashes cozy on landing)
    let body_rx = 17.2 + air * 3.4 - crouch * 0.9;
    let body_ry = 13.8 - air * 1.9 + crouch * 1.1;
    c.fill_ellipse_rot(bx, by, body_rx, body_ry, body_pitch, outline, 0.95);
    c.fill_ellipse_rot(bx, by, body_rx - 1.4, body_ry - 1.4, body_pitch, shade, 1.0);
    c.fill_ellipse_rot(bx - 1.0, by - 2.1, body_rx - 2.5, body_ry - 3.1, body_pitch - 0.03, fur, 1.0);
    // Hind haunch muscle pivots back during leap
    let haunch_x = bx - 5.0 - air * 4.0;
    let haunch_y = by + 4.0 + air * 1.2;
    c.fill_ellipse_rot(haunch_x, haunch_y, 8.0 + air * 1.0, 7.4 - air * 0.8, -0.35 - air * 0.35, [178, 141, 163], 0.84);
    c.fill_ellipse_rot(haunch_x - 0.5, haunch_y - 0.9, 7.0 + air * 1.0, 6.5 - air * 0.8, -0.35 - air * 0.35, fur, 1.0);
    // Front paw reaches forward & up during leap
    let paw_x = bx + 11.2 + air * 6.5;
    let paw_y = if is_flying { by + 10.7 } else { foot_y - 2.7 - air * 3.2 };
    c.fill_capsule(bx + 9.0 + air * 1.5, by + 5.5, paw_x, paw_y, 2.75, outline, 1.0);
    c.fill_capsule(bx + 9.0 + air * 1.5, by + 5.5, paw_x, paw_y, 1.65, fur, 1.0);

    // Head (stretches slightly forward mid-hop)
    let (hx, hy) = if is_sleeping {
        (bx + 11.5, by - 7.0)
    } else if is_pecking {
        (bx + 13.5 + peck_dip * 3.5, by - 9.0 + peck_dip * 11.0)
    } else {
        (bx + 12.0 + air * 3.2, by - 11.0 - air * 1.2 + crouch * 1.2)
    };

    // Iconic LONG BUNNY EARS (sweep backward mid-hop, bounce forward on landing!)
    let ear_sweep = if is_flying {
        p.flap_phase.sin() * 4.0
    } else if is_walking {
        -air * 8.5 + crouch * 2.5
    } else {
        (p.anim_time * 3.0).sin() * 1.5
    };
    for (x, dx, top, outer) in [
        (hx + 3.7, 1.5 + ear_sweep, hy - 23.5 + air * 4.5, shade),
        (hx - 4.8, -5.0 + ear_sweep * 0.85, hy - 27.6 + air * 5.2, fur),
    ] {
        let tip = (x + dx - if is_sleeping { 7.0 } else { 0.0 }, top + if is_sleeping { 7.0 } else { 0.0 });
        c.fill_capsule(x, hy - 6.9, tip.0, tip.1, 4.45, outline, 1.0);
        c.fill_capsule(x, hy - 7.2, tip.0, tip.1, 3.25, outer, 1.0);
        c.fill_capsule(x + (tip.0 - x) * 0.2, hy - 11.0, tip.0, tip.1 + 1.7, 1.75, pink, 1.0);
    }

    c.fill_ellipse_rot(hx, hy, 13.75, 11.8, 0.07, outline, 1.0);
    c.fill_ellipse_rot(hx, hy, 12.4, 10.5, 0.07, shade, 1.0);
    c.fill_ellipse_rot(hx - 0.65, hy - 1.35, 11.25, 9.4, 0.07, fur, 1.0);

    c.fill_ellipse_rot(hx - 3.0, hy + 4.3, 6.1, 3.5, 0.08, [255, 247, 249], 0.95);
    c.fill_circle(hx - 6.0, hy + 4.0, 1.1, [221, 187, 217], 0.8);

    // Pink nose, rosy cheek and glossy eye
    c.fill_triangle((hx + 4.7, hy + 2.4), (hx + 9.0, hy + 2.4), (hx + 6.8, hy + 4.45), pink, 1.0);
    c.fill_capsule(hx + 6.8, hy + 4.1, hx + 6.6, hy + 5.65, 0.52, outline, 1.0);
    c.fill_capsule(hx + 6.6, hy + 5.65, hx + 8.7, hy + 5.2, 0.51, outline, 1.0);
    c.fill_ellipse_rot(hx - 4.0, hy + 3.4, 3.25, 1.55, -0.06, pink, 0.82);
    for (dx, size) in [(-1.6, 3.05), (8.1, 2.45)] {
        let (ex, ey) = (hx + dx, hy - 2.2);
        if is_sleeping || p.blink {
            c.fill_capsule(ex - 1.8, ey + 0.4, ex + 1.6, ey + 0.2, 0.86, outline, 1.0);
        } else {
            c.fill_ellipse_rot(ex, ey, size * 0.8, size, 0.08, [53, 36, 55], 1.0);
            c.fill_circle(ex + 0.55, ey - 0.9, 0.93, [255, 255, 245], 1.0);
        }
    }

    c.draw_effects(hx, hy, p, outline);
}

// ============================================================================
// PANDA (Gấu trúc trắng đen tròn mũm mĩm)
// ============================================================================
fn draw_bamboo_sprig(c: &mut Canvas<'_>, center: (f32, f32), angle: f32, opacity: f32) {
    let (sin, cos) = angle.sin_cos();
    let point = |x: f32, y: f32| (center.0 + x * cos - y * sin, center.1 + x * sin + y * cos);
    let a = point(-10.0, 0.0);
    let b = point(9.5, 0.0);
    c.fill_capsule(a.0, a.1, b.0, b.1, 2.0, [43, 79, 43], opacity);
    c.fill_capsule(a.0, a.1, b.0, b.1, 1.2, [115, 174, 72], opacity);
    for x in [-5.5, 0.0, 5.5] {
        let a = point(x, -1.55);
        let b = point(x, 1.55);
        c.fill_capsule(a.0, a.1, b.0, b.1, 0.6, [202, 220, 135], opacity);
    }
    for (x, y, tilt) in [(7.0, -3.7, -0.8), (9.4, 2.7, 0.58)] {
        let leaf = point(x, y);
        c.fill_ellipse_rot(leaf.0, leaf.1, 4.0, 1.35, angle + tilt, [76, 148, 63], opacity);
    }
}

const PANDA_HEAD_X: f32 = 15.8;
const PANDA_HEAD_Y: f32 = 13.25;
const PANDA_TORSO_X: f32 = 20.0;
const PANDA_TORSO_Y: f32 = 13.8;

fn draw_hanging_panda(
    c: &mut Canvas<'_>,
    p: &RenderParams,
    ink: [u8; 3],
    dark: [u8; 3],
    white: [u8; 3],
    shade: [u8; 3],
) {
    let hook = FOOT_Y - LEDGE_HANG_DEPTH;
    let swing = (p.action_time * 3.6).sin() * 0.24;
    let (sin, cos) = swing.sin_cos();
    // All points below the grip share one swinging body axis.
    let point = |x: f32, y: f32| (44.0 + x * cos + y * sin, hook - x * sin + y * cos);
    let torso = point(0.0, 22.1);
    let head = point(0.0, 13.2);

    let draw_arm = |c: &mut Canvas<'_>, side: f32| {
        let grip = (44.0 + side * 17.5, hook + 0.6);
        let shoulder = point(side * 10.0, 21.6);
        let elbow = point(side * 16.65, 11.3);
        let throw = p.ledge_throw_time.filter(|_| side > 0.0);
        let paw = if let Some(time) = throw {
            let release = (44.0 + BANANA_RELEASE_X, FOOT_Y - BANANA_RELEASE_Y);
            let reach = if time < 0.0 { 1.0 + time / BANANA_WINDUP } else { 1.0 - time / 0.34 };
            (grip.0 + (release.0 - grip.0) * reach, grip.1 + (release.1 - grip.1) * reach)
        } else {
            grip
        };
        c.fill_capsule(shoulder.0, shoulder.1, elbow.0, elbow.1, 3.35, ink, 1.0);
        c.fill_capsule(elbow.0, elbow.1, paw.0, paw.1, 2.95, ink, 1.0);
        c.fill_ellipse_rot(paw.0, paw.1, 3.1, 2.6, 0.0, ink, 1.0);
        c.fill_ellipse_rot(paw.0, paw.1 - 0.5, 2.15, 1.35, 0.0, dark, 1.0);
        if throw.is_some_and(|time| time < 0.0) {
            draw_bamboo_sprig(c, (paw.0 + 2.0, paw.1 - 3.0), -0.6, 0.78);
        }
    };
    draw_arm(c, -1.0);

    for side in [-1.0, 1.0] {
        let hip = point(side * 5.9, 29.5);
        let foot = point(side * 6.6, 35.1 + side * (p.action_time * 7.2).sin() * 0.8);
        c.fill_capsule(hip.0, hip.1, foot.0, foot.1, 4.4, ink, 1.0);
        c.fill_ellipse_rot(foot.0, foot.1 + 0.4, 5.45, 3.1, -swing, ink, 1.0);
    }
    c.fill_ellipse_rot(torso.0, torso.1, PANDA_TORSO_Y, PANDA_TORSO_X * 0.78, -swing, ink, 1.0);
    c.fill_ellipse_rot(torso.0, torso.1 + 0.9, PANDA_TORSO_Y - 1.5, PANDA_TORSO_X * 0.78 - 1.5, -swing, shade, 1.0);
    c.fill_ellipse_rot(torso.0 - 0.55, torso.1 + 1.45, PANDA_TORSO_Y - 3.5, PANDA_TORSO_X * 0.78 - 3.5, -swing, white, 1.0);

    for side in [-1.0, 1.0] {
        let ear = point(side * 10.0, 3.4);
        c.fill_circle(ear.0, ear.1, 5.45, ink, 1.0);
        c.fill_circle(ear.0, ear.1 - 0.3, 2.9, dark, 1.0);
    }
    c.fill_ellipse_rot(head.0, head.1, PANDA_HEAD_X, PANDA_HEAD_Y, -swing, ink, 1.0);
    c.fill_ellipse_rot(head.0, head.1, PANDA_HEAD_X - 1.4, PANDA_HEAD_Y - 1.4, -swing, white, 1.0);
    for side in [-1.0, 1.0] {
        let eye = point(side * 5.8, 14.1);
        c.fill_ellipse_rot(eye.0, eye.1, 4.25, 4.75, -swing - side * 0.25, ink, 1.0);
        if p.blink {
            c.fill_capsule(eye.0 - 0.85, eye.1, eye.0 + 0.85, eye.1, 0.45, shade, 1.0);
        } else {
            c.fill_circle(eye.0 + 0.55, eye.1 - 0.5, 1.25, white, 1.0);
        }
    }
    let nose = point(0.65, 17.3);
    c.fill_ellipse_rot(nose.0, nose.1, 1.6, 1.0, -swing, ink, 1.0);
    draw_arm(c, 1.0);
    c.draw_effects(head.0, head.1, p, ink);
}

fn render_panda(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let black = [35, 33, 47];
    let black_light = [69, 66, 85];
    let white = [255, 248, 232];
    let shade = [221, 208, 217];

    if p.pose == BirdPose::Hanging {
        draw_hanging_panda(&mut c, p, black, black_light, white, shade);
        return;
    }
    let stand = if p.pose == BirdPose::StandingUpright {
        let t = (p.action_time.min(1.0 - p.action_time) * 5.5).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    } else { 0.0 };
    let carrying = p.pose == BirdPose::CarryingPet;
    let riding = p.pose == BirdPose::RidingPet;
    let sway = (p.action_time * 4.0).sin();
    let cycling = p.pose == BirdPose::Cycling;
    let is_flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let is_sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let is_walking = p.walking() || (carrying && (0.78..3.2).contains(&p.action_time));
    let is_pecking = p.pose == BirdPose::Pecking;
    let chew = p.pose == BirdPose::ChewingBamboo;
    let bite = if chew { (p.action_time * 17.0).sin().max(0.0) } else { 0.0 };
    let (bob, peck_dip) = common_bob(p);

    let bx = 42.0;
    let by = if carrying { 64.5 + bob } else if cycling { 51.0 + (p.walk_phase * 2.0).sin() * 0.7 } else if is_flying { 50.0 + bob } else if is_sleeping { 64.5 + bob * 0.5 } else { 60.0 + bob - 5.5 * stand };

    if !is_flying && !riding && p.hop_offset_y < 6.0 {
        let s = (1.0 - p.hop_offset_y / 14.0).clamp(0.3, 1.0);
        c.fill_ellipse_rot(bx, FOOT_Y - 0.5, 19.0 * s, 2.8 * s, 0.0, [15, 20, 30], 0.32 * s);
    }

    if cycling {
        draw_bicycle(&mut c, p, black);
    }

    c.fill_circle(bx - 18.5, by + 3.0, 4.4, black, 1.0);
    c.fill_circle(bx - 18.5, by + 3.0, 3.2, shade, 1.0);

    // Chubby black legs
    let foot_y = FOOT_Y - p.hop_offset_y;
    let stride = if is_walking { p.walk_phase.sin() * 5.2 } else if is_flying { p.flap_phase.sin() * 5.5 } else { 0.0 };
    let ly = if is_flying { by + 15.0 } else { foot_y - 2.5 };
    if cycling {
        for (side, phase) in [(-1.0, p.walk_phase + std::f32::consts::PI), (1.0, p.walk_phase)] {
            let pedal = (44.0 + 4.1 * phase.cos(), 69.0 + 3.8 * phase.sin());
            let knee = (47.5 + side * 2.3, 61.0 + phase.sin() * 2.5);
            c.fill_capsule(44.0, 69.0, pedal.0, pedal.1, 0.84, black_light, 1.0);
            c.fill_capsule(bx + side * 3.5, by + 7.0, knee.0, knee.1, 4.25, black, 1.0);
            c.fill_capsule(knee.0, knee.1, pedal.0, pedal.1, 3.65, black, 1.0);
            c.fill_ellipse_rot(pedal.0 + 0.7, pedal.1, 4.15, 2.2, 0.0, black, 1.0);
        }
    } else {
        for side in [-1.0, 1.0] {
            let root = bx + side * (10.0 - 3.4 * stand);
            let toe = bx + side * (10.5 - 3.1 * stand) - side * stride;
            c.fill_capsule(root, by + 7.0, toe, ly, 4.4, black, 1.0);
            c.fill_ellipse_rot(toe + 0.8, ly - 0.9, 5.45, 3.1, -0.11, black, 1.0);
            c.fill_ellipse_rot(toe + 0.55, ly - 1.75, 2.7, 1.3, -0.11, black_light, 1.0);
        }
    }

    // Plump white body + black shoulder band
    c.fill_ellipse_rot(bx, by, PANDA_TORSO_X - 6.2 * stand, PANDA_TORSO_Y + 4.8 * stand, 0.0, black, 0.95);
    c.fill_ellipse_rot(bx, by, 18.5 - 6.2 * stand, 12.3 + 4.8 * stand, 0.0, shade, 1.0);
    c.fill_ellipse_rot(bx - 2.1, by - 2.0, 15.5 - 5.2 * stand, 9.8 + 4.2 * stand, -0.08, white, 1.0);
    if stand > 0.0 {
        for side in [-1.0, 1.0] {
            let shoulder = (bx + side * 9.5, by - 4.5);
            let paw = (bx + side * (12.0 + stand * 3.0), by + 7.0 - stand * 11.0 + side * sway * 1.5);
            c.fill_capsule(shoulder.0, shoulder.1, paw.0, paw.1, 4.1, black, 1.0);
            c.fill_circle(paw.0, paw.1, 2.45, black_light, 1.0);
        }
    } else {
        c.fill_ellipse_rot(bx + 10.0, by + 3.2, 7.6, 10.2, 0.49, black, 1.0);
        c.fill_ellipse_rot(bx + 9.5, by + 5.7, 4.1, 5.3, 0.5, black_light, 0.87);
    }

    if cycling {
        for (grip_x, grip_y) in [(55.9, 54.1), (59.6, 54.6)] {
            c.fill_capsule(bx + 11.0, by + 0.5, grip_x, grip_y, 3.35, black, 1.0);
            c.fill_circle(grip_x, grip_y, 2.55, black_light, 1.0);
        }
    }

    // Big round panda head
    let (hx, hy) = if riding {
        (bx + 12.0, by - 11.0)
    } else if chew {
        (bx + 12.7 + bite * 0.65, by - 12.5 + bite * 1.7)
    } else if is_sleeping {
        (bx + 12.5, by - 6.0)
    } else if is_pecking {
        (bx + 14.5 + peck_dip * 3.0, by - 9.0 + peck_dip * 10.0)
    } else {
        (bx + 11.7 - 9.0 * stand, by - 13.6 - 6.5 * stand)
    };

    // Round black panda ears!
    for (x, r) in [(hx - 10.25, 5.7), (hx + 9.8, 5.25)] {
        c.fill_circle(x, hy - 11.3, r, black, 1.0);
        c.fill_circle(x - 0.35, hy - 11.7, r * 0.54, black_light, 1.0);
    }

    c.fill_ellipse_rot(hx, hy, PANDA_HEAD_X, PANDA_HEAD_Y, 0.06, black, 1.0);
    c.fill_ellipse_rot(hx, hy, 14.35, 11.9, 0.06, shade, 1.0);
    c.fill_ellipse_rot(hx - 0.7, hy - 1.04, 13.2, 10.4, 0.06, white, 1.0);

    // Iconic black eye patch + cute eye
    for (dx, angle, width) in [(-4.7, 0.53, 4.7), (7.7, -0.32, 4.05)] {
        let (ex, ey) = (hx + dx, hy + 0.2);
        c.fill_ellipse_rot(ex, ey, width, 4.75, angle, black, 1.0);
        if is_sleeping || p.blink {
            c.fill_capsule(ex - 1.2, ey + 0.15, ex + 1.4, ey - 0.16, 0.53, [169, 145, 158], 1.0);
        } else {
            c.fill_circle(ex + 0.52, ey - 0.75, 1.27, white, 1.0);
            c.fill_circle(ex + 1.5, ey + 0.76, 0.52, [177, 157, 170], 1.0);
        }
    }
    for x in [hx - 7.3, hx + 11.0] {
        c.fill_ellipse_rot(x, hy + 5.5, 2.55, 1.25, 0.0, [236, 152, 160], 0.83);
    }
    c.fill_ellipse_rot(hx + 2.5, hy + 4.65, 2.15, 1.5, -0.06, black, 1.0);
    c.fill_capsule(hx + 2.5, hy + 5.55, hx + 2.45, hy + 7.05, 0.56, black, 1.0);
    c.fill_capsule(hx + 2.45, hy + 7.05, hx + 4.62, hy + 6.75, 0.58, black, 1.0);

    if riding {
        for side in [-1.0, 1.0] {
            c.fill_capsule(bx + 10.0 + side * 3.0, by + 1.0, bx + 17.5 + side * 3.0,
                by + 13.0, 3.3, black, 1.0);
        }
    }
    if chew {
        let progress = (p.action_time / BAMBOO_CHEW_DURATION).clamp(0.0, 1.0);
        let leaf_sway = (p.action_time * 17.0).sin() * 1.3;
        let mouth = (hx + 5.3, hy + 7.3);
        let tip = (mouth.0 + 16.5 - progress * 8.2, mouth.1 + 14.5 - progress * 7.0);
        let stem = |t: f32| (mouth.0 + (tip.0 - mouth.0) * t, mouth.1 + (tip.1 - mouth.1) * t);
        let green = [69, 152, 67];
        let dark_green = [37, 83, 50];
        let leaf_green = [121, 183, 80];
        c.fill_ellipse_rot(mouth.0 - 0.7, mouth.1 - 0.4, 1.85, 0.95 + bite * 0.9, -0.12, black, 1.0);
        c.fill_capsule(mouth.0, mouth.1, tip.0, tip.1, 2.15, dark_green, 1.0);
        c.fill_capsule(mouth.0, mouth.1, tip.0, tip.1, 1.24, green, 1.0);
        for t in [0.36, 0.72] {
            let (x, y) = stem(t);
            c.fill_capsule(x - 0.85, y + 0.9, x + 0.85, y - 0.9, 0.59, [171, 213, 120], 1.0);
        }
        if progress < 0.79 {
            let (x, y) = stem(0.74);
            c.fill_capsule(x, y, x + 4.6, y - 5.2 + leaf_sway, 0.69, dark_green, 1.0);
            c.fill_ellipse_rot(x + 4.65, y - 5.9 + leaf_sway, 4.25, 1.48, -0.74, dark_green, 1.0);
            c.fill_ellipse_rot(x + 4.65, y - 5.9 + leaf_sway, 3.44, 0.83, -0.74, leaf_green, 1.0);
            c.fill_ellipse_rot(x + 5.35, y - 1.1 + leaf_sway, 3.72, 1.25, 0.13, green, 1.0);
        }
        for (shoulder, t) in [((bx + 13.0, by + 3.2), 0.74), ((bx + 7.6, by + 5.4), 0.44)] {
            let (x, y) = stem(t);
            c.fill_capsule(shoulder.0, shoulder.1, x, y, 3.1, black, 1.0);
            c.fill_ellipse_rot(x, y, 3.4, 2.65, -0.26, black, 1.0);
            c.fill_ellipse_rot(x - 0.38, y - 0.62, 2.05, 1.31, -0.26, black_light, 1.0);
        }
    }
    c.draw_effects(hx, hy, p, black);
}

// ============================================================================
// DRAGON
// ============================================================================
fn render_dragon(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [28, 39, 56];
    let shadow = [70, 91, 114];
    let steel = [146, 174, 193];
    let chrome = [217, 235, 238];
    let copper = [227, 151, 75];
    let cyan = [71, 233, 249];
    let (bob, peck) = common_bob(p);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = p.walking();
    let floor = FOOT_Y - p.hop_offset_y;
    let y = if flying { 54.0 + bob } else if sleeping { floor - 12.0 } else { 62.0 + bob };
    let step = if walking { p.walk_phase.sin() * 4.4 } else { 0.0 };
    let power = if sleeping { 0.34 } else { 0.85 + (p.anim_time * 5.1).sin() * 0.15 };

    if !flying {
        c.fill_ellipse_rot(43.0, FOOT_Y - 0.5, 23.0, 2.4, 0.0, ink, 0.26);
    }

    let sway = if sleeping { 0.0 } else { (p.anim_time * 4.0).sin() * 3.0 };
    let tail = [(32.0, y + 4.2), (24.0, y + 5.5), (16.1, y + 3.1), (11.8, y - 2.8 + sway), (13.2, y - 9.7 + sway)];
    for (i, pair) in tail.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let r = 4.65 - i as f32 * 0.67;
        c.fill_capsule(a.0, a.1, b.0, b.1, r, ink, 1.0);
        c.fill_capsule(a.0, a.1, b.0, b.1, r - 1.1, shadow, 1.0);
        c.fill_capsule(a.0, a.1 - 0.55, b.0, b.1 - 0.55, r * 0.43, steel, 1.0);
        c.fill_circle(a.0, a.1, 1.05, copper, 1.0);
    }
    let (tx, ty) = tail[4];
    c.fill_triangle((tx - 3.9, ty + 1.4), (tx + 1.0, ty - 7.4), (tx + 4.6, ty + 1.4), ink, 1.0);
    c.fill_triangle((tx - 1.9, ty + 0.55), (tx + 0.9, ty - 4.5), (tx + 2.8, ty + 0.55), cyan, power);

    let spread = flying || p.pose == BirdPose::WingStretch;
    let flap = if flying { p.flap_phase.sin() } else { (p.action_time * 8.0).sin() };
    if spread {
        let tip_y = y - 25.0 - flap * 7.0;
        let panel = [(43.0, y - 9.0), (62.0, tip_y), (71.0, tip_y - 1.1), (76.0, y - 12.5), (65.0, y - 15.2)];
        c.fill_convex(&panel, shadow);
        for (&(x, y), &(tx, ty)) in panel.iter().zip(panel.iter().cycle().skip(1)) {
            c.fill_capsule(x, y, tx, ty, 0.85, ink, 1.0);
        }
        c.fill_capsule(59.5, tip_y + 4.8, 68.3, tip_y + 1.7, 0.85, cyan, power);
    }
    let tip_y = if spread { y - 27.0 - flap * 9.0 } else { y - 15.4 };
    let tip_x = if spread { 16.6 } else { 23.0 };
    let root = (44.4, y - 5.3);
    let plates = [
        (tip_x, tip_y),
        (tip_x + 11.0, tip_y + 1.9),
        (tip_x + 17.5, tip_y + 9.7),
        (tip_x + 17.8, y - 0.9),
        (tip_x + 8.2, y - 6.5),
        (tip_x + 4.5, y - 2.0),
    ];
    for (i, pair) in plates.windows(2).enumerate() {
        c.fill_triangle(root, pair[0], pair[1], if i % 2 == 0 { steel } else { shadow }, 1.0);
        c.fill_capsule(pair[0].0, pair[0].1, pair[1].0, pair[1].1, 1.02, ink, 1.0);
    }
    for i in [0, 1, 3, 5] {
        let joint = plates[i];
        c.fill_capsule(root.0, root.1, joint.0, joint.1, if i == 1 { 1.5 } else { 0.82 }, ink, 1.0);
    }
    c.fill_capsule(tip_x + 2.3, tip_y + 1.4, tip_x + 10.15, tip_y + 3.1, 0.65, chrome, 1.0);
    c.fill_capsule(tip_x + 10.15, tip_y + 3.1, tip_x + 14.5, tip_y + 8.6, 0.65, cyan, power);

    for (x, stride) in [(34.0, step), (49.0, -step)] {
        let foot = if flying || sleeping { y + 8.7 } else { floor - 3.5 };
        let lift = if walking { (p.walk_phase.cos() * stride.signum()).max(0.0) * 2.4 } else { 0.0 };
        c.fill_capsule(x, y + 4.0, x + stride, foot - lift, 3.9, ink, 1.0);
        c.fill_capsule(x, y + 4.0, x + stride, foot - lift, 2.4, steel, 1.0);
        c.fill_ellipse_rot(x + stride + 1.0, foot - lift, 5.55, 3.2, 0.0, ink, 1.0);
        c.fill_capsule(x + stride + 0.7, foot - lift - 0.4, x + stride + 4.0, foot - lift - 0.4, 1.15, chrome, 1.0);
    }

    let hull = [(26.0, y - 4.7), (34.2, y - 10.7), (50.6, y - 10.7),
        (59.1, y - 2.5), (54.8, y + 8.4), (40.0, y + 11.1), (29.5, y + 6.3)];
    c.fill_convex(&hull, shadow);
    for (&(x, y), &(tx, ty)) in hull.iter().zip(hull.iter().cycle().skip(1)) {
        c.fill_capsule(x, y, tx, ty, 1.05, ink, 1.0);
    }
    c.fill_convex(&[(29.0, y - 3.8), (35.0, y - 8.9), (49.1, y - 8.9), (55.9, y - 3.1), (49.8, y + 3.6), (34.2, y + 4.6)], steel);
    c.fill_capsule(31.3, y - 3.9, 35.7, y - 7.25, 0.7, chrome, 1.0);
    c.fill_capsule(35.7, y - 7.25, 43.1, y - 7.25, 0.7, chrome, 1.0);
    for offset in [0.0, 2.65, 5.3] {
        c.fill_capsule(31.0 + offset, y + 2.1, 32.5 + offset, y + 4.7, 0.58, ink, 1.0);
    }
    c.fill_circle(root.0, root.1, 3.05, ink, 1.0);
    c.fill_circle(root.0, root.1, 1.7, copper, 1.0);
    c.fill_circle(48.9, y + 4.15, 5.45, ink, 1.0);
    c.fill_circle(48.9, y + 4.15, 4.25, chrome, 1.0);
    c.fill_circle(48.9, y + 4.15, 3.2, [30, 121, 158], 1.0);
    c.fill_circle(48.9, y + 4.15, 2.4, cyan, power);
    c.fill_circle(48.35, y + 3.55, 0.95, [223, 255, 252], power);

    let hx = 58.0 + peck * 4.1;
    let hy = y - if sleeping { 5.0 } else { 12.6 } + peck * 10.1;
    c.fill_capsule(50.4, y - 5.9, hx - 3.1, hy + 5.5, 5.3, ink, 1.0);
    c.fill_capsule(50.4, y - 5.9, hx - 3.1, hy + 5.5, 3.9, shadow, 1.0);
    for (x, height) in [(hx - 7.5, 16.9), (hx + 1.8, 18.0)] {
        c.fill_triangle((x - 3.15, hy - 5.8), (x - 5.45, hy - height), (x + 4.0, hy - 7.4), ink, 1.0);
        c.fill_triangle((x - 1.95, hy - 7.0), (x - 3.2, hy - height + 3.05), (x + 1.9, hy - 8.35), copper, 1.0);
    }
    let helmet = [(hx - 10.2, hy - 4.35), (hx - 5.7, hy - 8.8), (hx + 5.9, hy - 8.8),
        (hx + 10.9, hy - 5.2), (hx + 14.2, hy - 3.0), (hx + 13.8, hy + 3.9),
        (hx + 7.7, hy + 7.3), (hx - 5.6, hy + 7.8), (hx - 10.8, hy + 2.3)];
    c.fill_convex(&helmet, steel);
    for (&(x, y), &(tx, ty)) in helmet.iter().zip(helmet.iter().cycle().skip(1)) {
        c.fill_capsule(x, y, tx, ty, 0.95, ink, 1.0);
    }
    c.fill_capsule(hx - 5.0, hy - 6.85, hx + 5.2, hy - 6.85, 0.86, chrome, 1.0);
    c.fill_convex(&[(hx - 5.1, hy - 3.15), (hx + 6.3, hy - 4.7), (hx + 10.2, hy - 2.15), (hx + 6.7, hy + 0.95), (hx - 4.2, hy + 1.7)], ink);
    c.fill_capsule(hx + 0.4, hy - 1.1, hx + 6.4, hy - 2.05, if sleeping || p.blink { 0.47 } else { 1.0 }, cyan, power);
    c.fill_capsule(hx + 4.3, hy + 3.75, hx + 12.6, hy + 2.25, 0.72, ink, 1.0);
    for x in [hx - 6.6, hx - 2.9] {
        c.fill_circle(x, hy + 4.55, 0.97, shadow, 1.0);
        c.fill_circle(x - 0.24, hy + 4.29, 0.39, chrome, 1.0);
    }
    c.draw_effects(hx, hy, p, ink);
}

fn render_fox(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [66, 41, 42];
    let red = [216, 103, 52];
    let russet = [169, 69, 43];
    let copper = [247, 154, 84];
    let cream = [255, 235, 199];
    let (bob, peck) = common_bob(p);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = p.walking();
    let floor = FOOT_Y - p.hop_offset_y;
    let y = if flying { 52.0 + bob } else if sleeping { floor - 10.0 } else { 61.5 + bob };
    let swish = (p.anim_time * 4.2).sin() * 3.7;
    let step = if walking { p.walk_phase.sin() * 5.85 } else if flying { p.flap_phase.sin() * 5.0 } else { 0.0 };
    if !flying {
        c.fill_ellipse_rot(43.0, FOOT_Y - 0.55, 23.0, 2.3, 0.0, ink, 0.24);
    }
    if !sleeping {
        let tail_y = y - 8.0 + swish;
        c.fill_capsule(33.0, y + 1.5, 19.0, tail_y + 3.8, 6.55, ink, 1.0);
        c.fill_ellipse_rot(15.0, tail_y, 11.3, 6.8, 0.43, ink, 1.0);
        c.fill_capsule(33.0, y + 1.3, 19.0, tail_y + 3.6, 5.2, russet, 1.0);
        c.fill_ellipse_rot(15.0, tail_y, 9.9, 5.45, 0.43, red, 1.0);
        c.fill_ellipse_rot(10.0, tail_y - 2.35, 5.65, 4.75, 0.47, cream, 1.0);
        c.fill_capsule(15.9, tail_y - 3.0, 22.5, tail_y, 0.9, copper, 1.0);
        for (x, offset, far) in [(34.0, -step, true), (49.0, step, true), (36.7, step, false), (52.5, -step, false)] {
            let foot = if flying { y + 14.0 } else { floor - if far { 3.4 } else { 2.05 } };
            let knee = (x - 1.1 - offset * 0.25, y + 7.2);
            c.fill_capsule(x, y + 3.0, knee.0, knee.1, 3.15, ink, 1.0);
            c.fill_capsule(x, y + 3.0, knee.0, knee.1, 2.13, if far { russet } else { red }, 1.0);
            c.fill_capsule(knee.0, knee.1, x + offset, foot, 2.55, ink, 1.0);
            c.fill_ellipse_rot(x + offset + 0.75, foot - 0.2, 3.6, 1.95, 0.02, [94, 59, 50], 1.0);
        }
    }
    c.fill_ellipse_rot(42.2, y, 16.6, 10.3, -0.12, ink, 1.0);
    c.fill_ellipse_rot(42.2, y, 15.3, 9.0, -0.12, red, 1.0);
    c.fill_ellipse_rot(39.1, y - 3.6, 10.5, 3.35, -0.16, copper, 0.88);
    c.fill_ellipse_rot(49.9, y + 3.2, 7.35, 4.6, -0.48, cream, 1.0);

    let hx = 59.0 + peck * 3.4;
    let hy = y - if sleeping { 4.2 } else { 11.9 - peck * 12.0 };
    for (x, dx, height) in [(hx + 3.3, 0.5, 17.5), (hx - 7.6, -4.5, 18.8)] {
        c.fill_triangle((x - 4.75, hy - 4.0), (x + dx, hy - height), (x + 5.6, hy - 6.25), ink, 1.0);
        c.fill_triangle((x - 3.35, hy - 4.8), (x + dx * 0.88, hy - height + 2.5), (x + 4.0, hy - 6.3), red, 1.0);
        c.fill_triangle((x - 2.05, hy - 5.2), (x + dx * 0.79, hy - height + 5.3), (x + 2.3, hy - 6.35), [208, 136, 125], 1.0);
    }
    let cheek = [(hx - 12.0, hy - 3.5), (hx - 8.2, hy - 8.0), (hx + 3.0, hy - 8.8),
        (hx + 9.1, hy - 2.3), (hx + 16.1, hy + 2.75), (hx + 7.7, hy + 6.9),
        (hx - 3.7, hy + 8.8), (hx - 12.5, hy + 3.8)];
    c.fill_convex(&cheek, red);
    for (&(x, y), &(tx, ty)) in cheek.iter().zip(cheek.iter().cycle().skip(1)) {
        c.fill_capsule(x, y, tx, ty, 0.83, ink, 1.0);
    }
    c.fill_ellipse_rot(hx - 4.0, hy - 4.7, 5.8, 2.15, -0.16, copper, 1.0);
    c.fill_convex(&[(hx - 8.9, hy + 2.8), (hx + 0.4, hy + 1.7), (hx + 7.5, hy + 0.2),
        (hx + 14.0, hy + 2.8), (hx + 6.55, hy + 6.05), (hx - 2.8, hy + 7.6)], cream);
    c.fill_ellipse_rot(hx + 14.75, hy + 2.1, 2.2, 1.65, 0.1, ink, 1.0);
    if sleeping || p.blink {
        c.fill_capsule(hx - 1.6, hy - 0.65, hx + 3.2, hy - 0.45, 0.85, ink, 1.0);
    } else {
        c.fill_ellipse_rot(hx + 1.8, hy - 1.55, 3.25, 2.28, -0.38, ink, 1.0);
        c.fill_ellipse_rot(hx + 2.25, hy - 1.6, 1.45, 1.55, -0.3, [242, 177, 78], 1.0);
        c.fill_circle(hx + 2.48, hy - 2.0, 0.63, cream, 1.0);
    }
    if sleeping {
        c.fill_capsule(30.2, y + 2.8, 43.2, y + 8.1, 6.4, ink, 1.0);
        c.fill_capsule(30.2, y + 2.6, 43.2, y + 7.9, 5.2, russet, 1.0);
        c.fill_capsule(41.5, y + 8.05, 52.0, y + 5.9, 4.8, ink, 1.0);
        c.fill_capsule(41.5, y + 7.85, 51.9, y + 5.9, 3.65, cream, 1.0);
    }
    c.draw_effects(hx, hy, p, ink);
}

fn draw_banana(c: &mut Canvas<'_>, x: f32, y: f32, scale: f32, angle: f32, opacity: f32) {
    let (sin, cos) = angle.sin_cos();
    let points = [(-7.8, 2.4), (-2.2, 6.1), (4.4, 2.2), (7.8, -8.2), (9.0, -9.8)]
        .map(|(dx, dy)| (x + (dx * cos - dy * sin) * scale, y + (dx * sin + dy * cos) * scale));
    for (r, color) in [(4.15, [102, 67, 36]), (2.9, [250, 196, 60])] {
        for (i, pair) in points[..4].windows(2).enumerate() {
            let radius = if i == 2 { r - 0.55 } else { r };
            c.fill_capsule(pair[0].0, pair[0].1, pair[1].0, pair[1].1, radius * scale, color, opacity);
        }
    }
    let (stem, tip) = (points[3], points[4]);
    c.fill_capsule(stem.0, stem.1, tip.0, tip.1, 1.05 * scale, [128, 117, 49], opacity);
}

fn goat_head(c: &mut Canvas, hx: f32, hy: f32, dip: f32, blink: bool) {
    let ink = [72, 50, 51];
    let light = [255, 239, 203];
    let tan = [178, 127, 97];
    let horn = [150, 111, 87];
    for (dx, height, side) in [(-0.25, 15.4, 1.0), (-5.6, 18.4, -1.0)] {
        let root = (hx + dx, hy - 5.1);
        let bend = (root.0 - 3.6 + dip * 5.0, hy - height * 0.7 + dip * 6.4);
        let tip = (root.0 - 7.8 + dip * (16.9 + side), hy - height + dip * 10.7);
        for (r, color) in [(2.95, ink), (1.72, horn)] {
            c.fill_capsule(root.0, root.1, bend.0, bend.1, r, color, 1.0);
            c.fill_capsule(bend.0, bend.1, tip.0, tip.1, r * 0.72, color, 1.0);
        }
        c.fill_circle(tip.0, tip.1, 0.83, light, 1.0);
    }
    c.fill_ellipse_rot(hx - 8.75, hy - 1.75, 6.45, 2.7, 0.35, ink, 1.0);
    c.fill_ellipse_rot(hx - 8.75, hy - 1.75, 5.1, 1.55, 0.35, tan, 1.0);
    c.fill_triangle((hx + 3.8, hy + 5.45), (hx + 7.1, hy + 13.6), (hx - 1.85, hy + 6.15), ink, 1.0);
    c.fill_triangle((hx + 3.55, hy + 5.5), (hx + 5.8, hy + 10.95), (hx - 0.45, hy + 6.15), tan, 1.0);
    c.fill_ellipse_rot(hx, hy, 9.3, 8.4, 0.16 + dip * 0.16, ink, 1.0);
    c.fill_ellipse_rot(hx, hy, 8.0, 7.05, 0.16 + dip * 0.16, tan, 1.0);
    c.fill_ellipse_rot(hx + 4.9, hy + 3.05, 6.55, 4.05, 0.2, ink, 1.0);
    c.fill_ellipse_rot(hx + 4.8, hy + 2.9, 5.24, 2.85, 0.2, light, 1.0);
    c.fill_circle(hx + 8.3, hy + 2.37, 1.1, ink, 1.0);
    if blink {
        c.fill_capsule(hx - 1.5, hy - 1.05, hx + 2.05, hy - 0.7, 0.74, ink, 1.0);
    } else {
        c.fill_ellipse_rot(hx + 1.25, hy - 2.1, 2.9, 2.17, dip * 0.34, ink, 1.0);
        c.fill_ellipse_rot(hx + 1.35, hy - 2.1, 1.94, 1.33, dip * 0.34, [249, 195, 102], 1.0);
        c.fill_capsule(hx + 0.31, hy - 2.0, hx + 2.48, hy - 2.0, 0.58, ink, 1.0);
    }
}

fn render_goat(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [72, 50, 51];
    let fur = [241, 215, 177];
    let light = [255, 239, 203];
    let tan = [178, 127, 97];
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let walking = p.walking();
    let sparring = p.pose == BirdPose::Sparring;
    let (bob, peck) = common_bob(p);
    let floor = FOOT_Y - p.hop_offset_y;
    let y = if flying { 52.0 + bob } else if sleeping { floor - 10.0 } else { 61.0 + bob };
    let time = p.action_time;
    let dip = if sparring {
        (time / 0.51).clamp(0.0, 1.0) * ((1.58 - time) / 0.55).clamp(0.0, 1.0)
    } else { peck * 0.73 };
    if !flying {
        c.fill_ellipse_rot(42.0, FOOT_Y - 0.55, 23.0, 2.3, 0.0, ink, 0.25);
    }
    let tail = (23.5, y - 5.3);
    c.fill_capsule(30.0, y - 3.5, tail.0, tail.1 - 5.2, 3.05, ink, 1.0);
    c.fill_capsule(30.0, y - 3.5, tail.0, tail.1 - 5.2, 1.9, tan, 1.0);
    if !sleeping {
        let motion = if sparring { time * if time < 0.55 { 10.0 } else { 19.5 } }
            else if flying { p.flap_phase } else { p.walk_phase };
        let stride = if walking || flying || sparring { motion.sin() * 4.55 } else { 0.0 };
        for (x, sign, far) in [(31.0, -1.0, true), (47.0, 1.0, true), (34.3, 1.0, false), (52.5, -1.0, false)] {
            let lift = if walking || sparring { (motion.cos() * sign).max(0.0) * 2.7 } else { 0.0 };
            let (fx, fy) = (x + sign * stride, if flying { y + 14.6 } else { floor - 2.4 - lift });
            c.fill_capsule(x, y + 4.7, fx, fy, 2.75, ink, 1.0);
            c.fill_capsule(x, y + 4.7, fx, fy - 2.0, 1.7, if far { tan } else { fur }, 1.0);
            c.fill_ellipse_rot(fx + 0.65, fy, 3.35, 1.95, -0.04, ink, 1.0);
        }
    }
    c.fill_ellipse_rot(40.7, y, 16.9, 10.75, -0.08, ink, 1.0);
    c.fill_ellipse_rot(40.7, y, 15.55, 9.35, -0.08, fur, 1.0);
    c.fill_ellipse_rot(36.3, y + 1.6, 7.4, 5.65, -0.25, tan, 0.91);
    c.fill_ellipse_rot(43.8, y - 4.3, 9.3, 3.25, -0.13, light, 0.9);

    let hx = 58.5 + dip * 2.1;
    let hy = y - if sleeping { 5.5 } else { 14.2 - dip * 10.75 };
    c.fill_capsule(49.75, y - 3.1, hx - 4.1, hy + 4.85, 6.1, ink, 1.0);
    c.fill_capsule(49.7, y - 3.2, hx - 4.1, hy + 4.75, 4.8, light, 1.0);
    goat_head(&mut c, hx, hy, dip, sleeping || p.blink);
    if sparring && (time - GOAT_SPARRING_IMPACT).abs() < 0.12 {
        let (x, y) = (66.5, hy - 6.65);
        for (dx, dy) in [(4.8, -6.1), (5.85, -1.05), (3.9, 3.25)] {
            c.fill_capsule(x + dx * 0.44, y + dy * 0.44, x + dx, y + dy, 0.79, [253, 196, 88], 1.0);
        }
    }
    c.draw_effects(hx, hy, p, ink);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Primate {
    Macaque,
    Capuchin,
    Chimpanzee,
    Orangutan,
    Gorilla,
    Mandrill,
}

type PrimateColors = [[u8; 3]; 3];

// Each species has two coats. Colors are fur, highlights, and bare skin.
const PRIMATES: [(Primate, [PrimateColors; 2]); 6] = [
    (Primate::Macaque, [[[148, 86, 61], [180, 111, 70], [239, 181, 130]],
                       [[106, 109, 116], [157, 156, 154], [237, 149, 148]]]),
    (Primate::Capuchin, [[[77, 51, 44], [118, 84, 62], [244, 215, 170]],
                        [[143, 104, 57], [187, 147, 83], [255, 229, 185]]]),
    (Primate::Chimpanzee, [[[55, 47, 54], [82, 71, 77], [181, 133, 111]],
                           [[96, 68, 55], [123, 91, 71], [215, 162, 129]]]),
    (Primate::Orangutan, [[[173, 72, 35], [225, 113, 49], [131, 95, 81]],
                          [[130, 51, 34], [191, 82, 48], [167, 119, 93]]]),
    (Primate::Gorilla, [[[62, 61, 72], [120, 121, 137], [118, 102, 111]],
                        [[81, 67, 73], [108, 89, 96], [147, 119, 111]]]),
    (Primate::Mandrill, [[[92, 102, 69], [147, 149, 92], [102, 171, 214]],
                         [[110, 84, 67], [174, 128, 83], [133, 191, 226]]]),
];
pub const PRIMATE_VARIANTS: usize = PRIMATES.len() * 2;

fn primate_appearance(variant: usize) -> (Primate, PrimateColors) {
    let (species, coats) = PRIMATES[variant / 2];
    (species, coats[variant % 2])
}

impl Primate {
    fn tail_scale(self) -> f32 {
        match self {
            Self::Macaque => 1.0,
            Self::Capuchin => 1.35,
            Self::Mandrill => 0.4,
            _ => 0.0,
        }
    }

    fn body_width(self) -> f32 {
        match self {
            Self::Gorilla => 1.38,
            Self::Orangutan => 1.23,
            Self::Chimpanzee | Self::Mandrill => 1.1,
            _ => 1.0,
        }
    }

    fn ear_scale(self) -> f32 {
        match self {
            Self::Orangutan | Self::Gorilla => 0.55,
            Self::Mandrill => 0.75,
            _ => 1.0,
        }
    }
}

pub fn monkey_gallop(anim_time: f32, variant: usize) -> f32 {
    let cycle = (anim_time + variant as f32 * 0.7).rem_euclid(8.0);
    ((cycle - 4.0) * 5.0).clamp(0.0, 1.0).min(((8.0 - cycle) * 5.0).clamp(0.0, 1.0))
}

fn draw_bicycle(c: &mut Canvas<'_>, p: &RenderParams, ink: [u8; 3]) {
    let axle_y = FOOT_Y - 8.7;
    let rim = [181, 185, 180];
    let frame = if p.tricycle { [222, 87, 58] } else { [31, 154, 132] };
    let wheels = if p.tricycle {
        &[(18.0, -5.0), (65.0, 0.0), (26.0, 0.0)][..]
    } else {
        &[(24.0, 0.0), (65.0, 0.0)][..]
    };
    if p.tricycle {
        c.fill_capsule(18.0, axle_y - 5.0, 26.0, axle_y, 2.0, ink, 1.0);
    }
    for &(axle, offset_y) in wheels {
        let axle_y = axle_y + offset_y;
        c.stroke_circle(axle, axle_y, 7.75, 2.0, ink);
        c.stroke_circle(axle, axle_y, 6.35, 0.95, rim);
        for i in 0..5 {
            let angle = p.walk_phase * 1.38 + i as f32 * std::f32::consts::TAU / 5.0;
            c.fill_capsule(axle, axle_y, axle + angle.cos() * 5.65, axle_y + angle.sin() * 5.65, 0.42, [105, 111, 106], 1.0);
        }
        c.fill_circle(axle, axle_y, 1.75, ink, 1.0);
    }
    let crank = (44.0, 69.0);
    let seat = (37.6, 61.5);
    let stem = (60.2, 59.7);
    let rear_axle = (if p.tricycle { 26.0 } else { 24.0 }, axle_y);
    let frame_tubes = [
        (rear_axle, seat), (rear_axle, crank), (seat, crank),
        (seat, stem), (crank, stem), (stem, (65.0, axle_y)), (stem, (57.7, 54.35)),
    ];
    for (r, color) in [(1.5, ink), (0.82, frame)] {
        for &(a, b) in &frame_tubes {
            c.fill_capsule(a.0, a.1, b.0, b.1, r, color, 1.0);
        }
    }
    c.fill_capsule(33.5, 61.2, 40.2, 61.2, 1.16, ink, 1.0);
    c.fill_capsule(54.3, 54.4, 61.5, 54.4, 1.08, ink, 1.0);
    c.fill_circle(crank.0, crank.1, 2.15, ink, 1.0);
    c.fill_circle(crank.0, crank.1, 1.18, rim, 1.0);
}

fn render_monkey(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [67, 42, 45];
    let (species, [fur, chestnut, peach]) = primate_appearance(p.primate_variant);
    let cream = peach.map(|channel| channel.saturating_add(24));
    let width = species.body_width();
    let ear_scale = species.ear_scale();
    let hanging = p.pose == BirdPose::Hanging;
    let tail_hanging = hanging && matches!(species, Primate::Macaque | Primate::Capuchin)
        && p.action_time >= 3.2;
    let cycling = p.pose == BirdPose::Cycling;
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let sparring = p.pose == BirdPose::Sparring;
    let punch = if sparring {
        (1.0 - (p.action_time - GOAT_SPARRING_IMPACT).abs() / 0.2).max(0.0)
    } else { 0.0 };
    let carrying = p.pose == BirdPose::CarryingPet;
    let riding = p.pose == BirdPose::RidingPet;
    let hauling_step = carrying && (0.78..3.2).contains(&p.action_time);
    let walking = p.walking() || sparring || hauling_step;
    let quadruped = if carrying { 0.58 } else if p.pose == BirdPose::Walking {
        monkey_gallop(p.anim_time, p.primate_variant)
    } else { 0.0 };
    let (fore_stride, fore_lift) = p.walk_phase.sin_cos();
    let (hind_stride, hind_lift) = (p.walk_phase - 1.85).sin_cos();
    let bound = ((p.walk_phase - 0.7).cos() - 0.42).max(0.0) * quadruped * 5.0;
    let (bob, peck) = common_bob(p);
    let bob = if sparring { (p.action_time * 18.0).sin() * 1.5 } else { bob };
    let floor = FOOT_Y - p.hop_offset_y;
    let ledge_y = FOOT_Y - LEDGE_HANG_DEPTH;
    let phase = p.action_time * 4.0;
    let swing = if tail_hanging {
        ((p.action_time - 3.2) * 3.9).sin() * 12.0
    } else if hanging { phase.sin() * 10.5 } else { 0.0 };
    let x = if cycling { 43.0 } else { 45.0 + swing };
    let torso_y = if tail_hanging { ledge_y + 24.0 - swing.abs() * 0.18 }
        else if hanging { ledge_y + 32.0 - swing.abs() * 0.26 }
        else if cycling { 52.0 + (p.walk_phase * 2.0).sin() * 0.55 }
        else if flying { 53.0 + bob } else { floor - 12.5 + bob + quadruped * 3.0 - bound };
    let head_x = x + if hanging { 0.9 + swing * 0.07 } else { 2.0 + quadruped * 12.0 };
    let head_y = if tail_hanging { torso_y + 13.0 }
        else { torso_y - if sleeping { 8.0 } else { 14.0 - peck * 8.0 - quadruped * 7.0 } };
    let step = if sparring { (p.action_time * 16.0).sin() * 3.5 } else if walking { p.walk_phase.sin() * 4.3 } else if flying { p.flap_phase.sin() * 3.4 } else { 0.0 };
    if !hanging && !flying && !riding {
        c.fill_ellipse_rot(44.0, FOOT_Y - 0.55, 19.0, 2.3, 0.0, ink, 0.24);
    }
    if cycling {
        draw_bicycle(&mut c, p, ink);
    }

    let curl = if hanging { -swing * 0.65 } else if sleeping { 0.0 } else { (p.anim_time * 4.0).sin() * 2.2 };
    let tail = [(x - 7.0, torso_y + 5.0), (x - 19.0 + curl, torso_y + 5.5),
        (x - 23.5 + curl, torso_y - 1.3), (x - 19.8 + curl, torso_y - 7.0),
        (x - 14.8 + curl, torso_y - 6.65), (x - 14.1 + curl, torso_y - 3.8)];
    let tail_scale = species.tail_scale();
    if tail_scale > 0.0 {
        let tail = if tail_hanging {
            [(x - 5.5, torso_y - 5.0), (44.0 + swing * 0.58, ledge_y + 9.0),
                (44.0, ledge_y + 3.5), (43.0, ledge_y - 0.75),
                (46.0, ledge_y - 2.0), (48.5, ledge_y + 0.3)]
        } else {
            tail.map(|(tx, ty)| (x - 7.0 + (tx - x + 7.0) * tail_scale, ty))
        };
        for (radius, color) in [(2.75, ink), (1.63, chestnut)] {
            for pair in tail.windows(2) {
                c.fill_capsule(pair[0].0, pair[0].1, pair[1].0, pair[1].1, radius, color, 1.0);
            }
        }
    }

    for side in [-1.0, 1.0] {
        let hip = (x + side * (4.7 - quadruped * 2.6) - quadruped * 8.0,
            torso_y + if tail_hanging { -5.3 } else { 6.15 });
        let leg_step = if hanging { phase.cos() * side * 2.2 } else { side * step };
        let foot_y = if tail_hanging { torso_y - 6.0 + phase.cos() * side * 2.4 }
            else if hanging { torso_y + 10.0 + phase.cos() * side * 2.1 }
            else if riding { floor - 3.6 + side * 1.4 }
            else if flying { torso_y + 12.8 } else { floor - 2.55 - (hind_lift.max(0.0) * 6.2 + bound) * quadruped };
        let knee = (hip.0 + side * 3.6 + leg_step * 0.4, (hip.1 + foot_y) * 0.5 + 0.6);
        let foot = if cycling {
            let angle = p.walk_phase + if side < 0.0 { std::f32::consts::PI } else { 0.0 };
            let (sin, cos) = angle.sin_cos();
            let pedal = (44.0 + 4.1 * cos, 69.0 + 3.8 * sin);
            c.fill_capsule(44.0, 69.0, pedal.0, pedal.1, 0.7, ink, 1.0);
            c.fill_capsule(pedal.0 - 1.75, pedal.1 + 1.15, pedal.0 + 2.2, pedal.1 + 1.15, 0.75, ink, 1.0);
            pedal
        } else {
            (hip.0 + side * 2.4 + leg_step * (1.0 - quadruped) + 1.0 + hind_stride * 7.8 * quadruped, foot_y)
        };
        for (r, color) in [(3.3, ink), (2.1, fur)] {
            c.fill_capsule(hip.0, hip.1, knee.0, knee.1, r, color, 1.0);
            c.fill_capsule(knee.0, knee.1, foot.0, foot.1, r * 0.85, color, 1.0);
        }
        c.fill_ellipse_rot(foot.0 + 1.1, foot.1 + 0.1, 3.75, 2.4, -0.10, ink, 1.0);
        c.fill_ellipse_rot(foot.0 + 1.15, foot.1 - 0.05, 2.65, 1.45, -0.10, peach, 1.0);
    }

    for side in [-1.0, 1.0] {
        let shoulder = (x + side * (7.3 * width * (1.0 - quadruped) + 2.3 * quadruped) + 8.0 * quadruped, torso_y + if tail_hanging { 5.0 } else { -4.6 + quadruped * 6.0 });
        let grip = (44.0 + side * 13.8, ledge_y + 0.1);
        let rest = if tail_hanging {
                (x + side * 13.5 - swing * 0.18, torso_y + 8.0 + phase.cos() * side * 3.0)
            }
            else if hanging { grip }
            else if sparring {
                let reach = if side > 0.0 { punch } else { 0.0 };
                (x + 8.0 + side * 3.8 + reach * 11.0, head_y + 6.0 - reach * 4.0)
            }
            else if riding { (x + 10.5 + side * 4.1, torso_y + 8.5 + side * 1.1) }
            else if cycling { (57.7 + side * 1.9, 53.75 + side * 0.52) }
            else if flying { (x + side * (14.5 + step * 0.6), torso_y - 6.0 + side * step) }
            else {
                let upright_x = x + side * 10.45 * width + side * step * 0.65;
                let forefoot_x = x + 13.5 + side * 2.6 + fore_stride * 8.5;
                let upright_y = torso_y + 5.95;
                let forefoot_y = floor - 2.8 - fore_lift.max(0.0) * 6.2 - bound;
                (upright_x + (forefoot_x - upright_x) * quadruped,
                    upright_y + (forefoot_y - upright_y) * quadruped)
            };
        let throwing = p.ledge_throw_time.filter(|_| side > 0.0 && !sparring && !tail_hanging);
        let hand = if let Some(time) = throwing {
            let release = (44.0 + BANANA_RELEASE_X, FOOT_Y - BANANA_RELEASE_Y);
            if time < 0.0 {
                let progress = 1.0 + time / BANANA_WINDUP;
                let windup = (progress * std::f32::consts::PI).sin();
                (rest.0 + (release.0 - rest.0) * progress - windup * 13.0,
                    rest.1 + (release.1 - rest.1) * progress - windup * 15.0)
            } else {
                let t = (time / 0.34).clamp(0.0, 1.0);
                (release.0 + (rest.0 - release.0) * t, release.1 + (rest.1 - release.1) * t)
            }
        } else { rest };
        let elbow = ((shoulder.0 + hand.0) * 0.5 + side * if hanging { 2.9 } else { 2.0 },
            (shoulder.1 + hand.1) * 0.5 + if hanging { 1.1 } else { 1.8 });
        for (r, color) in [(3.45, ink), (2.23, chestnut)] {
            c.fill_capsule(shoulder.0, shoulder.1, elbow.0, elbow.1, r, color, 1.0);
            c.fill_capsule(elbow.0, elbow.1, hand.0, hand.1, r * 0.89, color, 1.0);
        }
        c.fill_ellipse_rot(hand.0, hand.1, 3.7, 2.95, 0.04, ink, 1.0);
        c.fill_ellipse_rot(hand.0, hand.1, 2.62, 1.9, 0.04, peach, 1.0);
        if hanging && !tail_hanging && throwing.is_none() {
            for dx in [-1.75, 0.0, 1.75] {
                c.fill_capsule(hand.0 + dx, ledge_y - 1.5, hand.0 + dx, ledge_y + 0.35, 0.61, cream, 1.0);
            }
        }
        if let Some(time) = throwing.filter(|&time| time < 0.0) {
            let offset = (-time / BANANA_WINDUP).min(1.0);
            draw_banana(&mut c, hand.0 + 1.65 * offset, hand.1 - 5.25 * offset, 0.47, -0.22, 1.0);
        }
    }

    c.fill_ellipse_rot(x, torso_y, 10.95 * width + quadruped * 2.5, 9.8 - quadruped * 2.1, -swing * 0.026, ink, 1.0);
    c.fill_ellipse_rot(x, torso_y, 9.65 * width + quadruped * 2.5, 8.55 - quadruped * 2.1, -swing * 0.026, fur, 1.0);
    c.fill_ellipse_rot(x + 1.3, torso_y + 2.3, 5.75, 5.3, -swing * 0.02, peach, 1.0);
    for side in [-1.0, 1.0] {
        c.fill_circle(head_x + side * 10.25, head_y - 1.35, 4.4 * ear_scale, ink, 1.0);
        c.fill_circle(head_x + side * 10.55, head_y - 1.35, 3.05 * ear_scale, chestnut, 1.0);
        c.fill_circle(head_x + side * 10.75, head_y - 1.25, 1.55 * ear_scale, peach, 1.0);
    }
    c.fill_ellipse_rot(head_x, head_y, 11.55, 9.85, -swing * 0.021, ink, 1.0);
    c.fill_ellipse_rot(head_x, head_y, 10.25, 8.65, -swing * 0.021, chestnut, 1.0);
    c.fill_ellipse_rot(head_x - 2.7, head_y - 5.9, 4.9, 1.7, -0.26, fur, 1.0);
    if species == Primate::Orangutan {
        for side in [-1.0, 1.0] {
            c.fill_ellipse_rot(head_x + side * 8.2, head_y + 1.9, 4.5, 6.0, side * 0.18, fur, 1.0);
            c.fill_ellipse_rot(head_x + side * 7.5, head_y + 2.0, 3.25, 4.4, side * 0.18, peach, 1.0);
        }
        c.fill_ellipse_rot(head_x, head_y + 6.1, 5.9, 4.1, 0.0, chestnut, 1.0);
    }
    for dx in [-3.42, 3.42] {
        c.fill_ellipse_rot(head_x + dx, head_y - 1.15, 4.6, 4.7, 0.1, peach, 1.0);
    }
    c.fill_ellipse_rot(head_x, head_y + 3.4, 7.0, 4.05, 0.02, cream, 1.0);
    if species == Primate::Mandrill {
        c.fill_ellipse_rot(head_x, head_y + 2.7, 1.8, 3.25, 0.0, [210, 59, 78], 1.0);
    }
    if species == Primate::Gorilla {
        c.fill_capsule(head_x - 5.4, head_y - 3.5, head_x + 5.4, head_y - 3.5, 1.35, fur, 1.0);
    }
    for dx in [-3.55, 3.55] {
        let ex = head_x + dx;
        if sleeping || p.blink {
            c.fill_capsule(ex - 1.4, head_y - 0.65, ex + 1.4, head_y - 0.65, 0.65, ink, 1.0);
        } else {
            c.fill_ellipse_rot(ex + 0.45, head_y - 1.13, 1.65, 2.1, 0.0, ink, 1.0);
            c.fill_circle(ex + 0.69, head_y - 1.77, 0.61, [255, 247, 218], 1.0);
        }
    }
    c.fill_ellipse_rot(head_x, head_y + 2.0, 1.28, 0.82, 0.0, ink, 1.0);
    c.fill_capsule(head_x - 2.55, head_y + 4.03, head_x, head_y + 4.97, 0.65, ink, 1.0);
    c.fill_capsule(head_x, head_y + 4.97, head_x + 2.75, head_y + 3.92, 0.65, ink, 1.0);
    if punch > 0.42 {
        for (dx, dy) in [(4.0, -5.0), (6.0, 0.0), (3.5, 4.5)] {
            let (sx, sy) = (x + 23.0, head_y + 2.0);
            c.fill_capsule(sx + dx * 0.45, sy + dy * 0.45, sx + dx, sy + dy,
                0.85, [255, 199, 80], punch);
        }
    }
    c.draw_effects(head_x, head_y, p, ink);
}

fn render_bat(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, false);
    let ink = [40, 30, 55];
        let (fur, violet, wing, ear) = ([103, 76, 132], [163, 118, 175], [92, 60, 120], [224, 145, 173]);
    let hanging = p.pose == BirdPose::Hanging;
    let activity_time = match p.pose {
        BirdPose::Hanging => p.action_time,
        BirdPose::Perched => p.anim_time,
        _ => 0.0,
    }.rem_euclid(24.0);
    let singing = (3.0..7.0).contains(&activity_time);
    let eating = (9.0..13.5).contains(&activity_time);
    let one_foot = (15.0..18.0).contains(&activity_time);
    let juggling = (19.0..23.0).contains(&activity_time);
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged | BirdPose::WingStretch);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let (bob, _) = common_bob(p);
    let floor = FOOT_Y - p.hop_offset_y;
    let hook_y = FOOT_Y - LEDGE_HANG_DEPTH;
    let x = if hanging { 44.0 + (p.action_time * 3.3).sin() * 1.7 } else { 44.0 };
    let y = if hanging { hook_y + 14.0 } else if flying { 53.2 + bob } else { floor - 14.0 + bob };
    let head_y = if hanging { y + 12.0 } else { y - 10.0 };
    let ear_dir = if hanging { 1.0 } else { -1.0 };
    if hanging {
        for dx in [-4.3_f32, 4.3] {
            let stride = p.walk_phase.sin() * dx.signum();
            let toe_x = 44.0 + dx + stride * 2.0;
            let lift = if one_foot && dx > 0.0 { 6.0 } else { stride.max(0.0) * 4.5 };
            c.fill_capsule(toe_x, hook_y + 1.1 + lift, x + dx * 0.77, y - 7.0, 1.6, ink, 1.0);
            c.fill_capsule(toe_x - 1.9, hook_y + lift, toe_x + 1.3, hook_y - 0.3 + lift, 0.86, ear, 1.0);
        }
    } else if !flying {
        c.fill_ellipse_rot(x, FOOT_Y, 14.8, 2.2, 0.0, ink, 0.24);
        for dx in [-5.6_f32, 5.6] {
            let step = if p.walking() { p.walk_phase.sin() * dx.signum() * 2.4 } else { 0.0 };
            let toe_y = floor - if one_foot && dx > 0.0 { 6.5 } else { 1.3 };
            c.fill_capsule(x + dx, y + 6.0, x + dx + step, toe_y, 1.7, ink, 1.0);
            c.fill_capsule(x + dx + step - 1.7, toe_y, x + dx + step + 1.45, toe_y, 0.8, ear, 1.0);
        }
    }
    if flying {
        let sweep = p.wing_stroke(1.03) * 11.5;
        for side in [-1.0, 1.0] {
            let root = (x + side * 6.0, y - 2.5);
            let edge = [(x + side * 17.0, y - 15.0 - sweep), (x + side * 35.5, y - 9.8 - sweep),
                (x + side * 30.5, y + 9.0 - sweep * 0.55), (x + side * 22.0, y + 4.9),
                (x + side * 17.1, y + 13.1), (x + side * 10.5, y + 7.1)];
            for (i, pair) in edge.windows(2).enumerate() {
                c.fill_triangle(root, pair[0], pair[1], if i < 2 { violet } else { wing }, 1.0);
                c.fill_capsule(pair[0].0, pair[0].1, pair[1].0, pair[1].1, 1.03, ink, 1.0);
            }
            c.fill_capsule(root.0, root.1, edge[0].0, edge[0].1, 1.2, ink, 1.0);
            for tip in [edge[2], edge[4]] {
                c.fill_capsule(edge[0].0, edge[0].1, tip.0, tip.1, 0.65, ink, 0.83);
            }
        }
    }
    c.fill_ellipse_rot(x, y, 10.8, 12.5, 0.0, ink, 1.0);
    c.fill_ellipse_rot(x, y, 9.45, 11.05, 0.0, fur, 1.0);
    if !flying {
        for side in [-1.0, 1.0] {
            let bend = if hanging { -0.46 * side } else { 0.4 * side };
            c.fill_ellipse_rot(x + side * 6.1, y, 5.45, 10.9, bend, ink, 1.0);
            c.fill_ellipse_rot(x + side * 6.1, y, 4.28, 9.65, bend, wing, 1.0);
            c.fill_capsule(x + side * 6.9, y - 4.3 * ear_dir, x + side * 4.3, y + 5.6 * ear_dir, 0.72, violet, 0.87);
        }
    }
    for side in [-1.0, 1.0] {
        let tip = (x + side * 10.75, head_y + ear_dir * 14.8);
        c.fill_triangle((x + side * 3.9, head_y + ear_dir * 4.0), tip, (x + side * 11.45, head_y + ear_dir * 3.45), ink, 1.0);
        c.fill_triangle((x + side * 5.4, head_y + ear_dir * 4.2),
            (tip.0 - side * 0.65, tip.1 - ear_dir * 2.6), (x + side * 10.4, head_y + ear_dir * 4.1), ear, 1.0);
    }
    let head_width = 12.5;
    c.fill_ellipse_rot(x, head_y, head_width, 9.8, 0.0, ink, 1.0);
    c.fill_ellipse_rot(x, head_y, head_width - 1.35, 8.4, 0.0, fur, 1.0);
    c.fill_ellipse_rot(x, head_y + ear_dir * 3.5, 6.5, 2.95, 0.0, violet, 0.9);
    for dx in [-4.45, 4.45] {
        if sleeping || p.blink {
            c.fill_capsule(x + dx - 1.65, head_y + ear_dir, x + dx + 1.65, head_y + ear_dir, 0.77, ink, 1.0);
        } else {
            c.fill_circle(x + dx, head_y + ear_dir * 1.1, 2.65, ink, 1.0);
            c.fill_circle(x + dx + if p.facing_right { 0.52 } else { -0.52 }, head_y + ear_dir * 1.65, 0.83, [255, 221, 146], 1.0);
        }
    }
    c.fill_ellipse_rot(x, head_y - ear_dir * 2.65, 2.4, 1.45, 0.0, ink, 1.0);
    for dx in [-2.35, 2.35] {
        c.fill_triangle((x + dx - 0.7, head_y - ear_dir * 4.2), (x + dx + 0.7, head_y - ear_dir * 4.2),
            (x + dx, head_y - ear_dir * 6.3), [255, 238, 210], 1.0);
    }
    let mouth_y = head_y - ear_dir * 5.0;
    if singing || eating {
        let pulse = (activity_time * 15.0).sin().abs();
        c.fill_ellipse_rot(x, mouth_y, 2.3, 0.75 + pulse * 1.65, 0.0, ink, 1.0);
    }
    if singing {
        for offset in [0.0, 0.5] {
            let t = ((activity_time - 3.0) * 1.45 + offset).fract();
            c.draw_note(x + 15.0 + t * 12.0, mouth_y + 3.0 - t * 16.0, 1.0 - t * 0.8, ink);
        }
    }
    if eating {
        let elapsed = activity_time - 9.0;
        let reach = (elapsed / 0.85).clamp(0.0, 1.0);
        let mx = x + 18.0 - reach * 11.5;
        let my = y + (mouth_y - y) * reach + (elapsed * 13.0).sin() * 0.55 * reach;
        let size = (1.0 - (elapsed - 1.4).max(0.0) / 2.8).clamp(0.0, 1.0);
        c.fill_capsule(x + 8.0, y + 1.0, mx, my + 2.0, 2.25, wing, 1.0);
        if size > 0.0 {
            c.fill_capsule(mx + 4.5 * size, my, mx + 10.0 * size, my + 3.8 * size, 0.65 * size, ear, 1.0);
            c.fill_ellipse_rot(mx, my, 5.3 * size, 3.3 * size, 0.0, [148, 142, 158], 1.0);
            c.fill_circle(mx - 3.8 * size, my - 1.1 * size, 2.7 * size, [184, 177, 190], 1.0);
            c.fill_circle(mx - 2.8 * size, my - 3.45 * size, 1.2 * size, ear, 1.0);
            c.fill_circle(mx - 4.7 * size, my - 1.45 * size, 0.62 * size, ink, 1.0);
        }
    }
    if juggling {
        let t = (activity_time - 19.0) * 1.45;
        for side in [-1.0_f32, 1.0] {
            let tip_y = y + 4.0 + (t * std::f32::consts::TAU).sin() * side * 3.0;
            c.fill_capsule(x + side * 7.0, y + 2.0, x + side * 21.0, tip_y, 2.9, ink, 1.0);
            c.fill_capsule(x + side * 7.0, y + 2.0, x + side * 21.0, tip_y, 1.85, violet, 1.0);
        }
        for (i, color) in [[255, 198, 85], [114, 217, 204], [239, 112, 159]].into_iter().enumerate() {
            let orbit = t + i as f32 / 3.0;
            let arc = orbit.fract();
            let direction = if orbit.floor().rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 };
            let bx = x + (arc * 2.0 - 1.0) * 21.0 * direction;
            let by = y + 4.0 - 27.0 * 4.0 * arc * (1.0 - arc);
            c.fill_circle(bx, by, 2.75, ink, 1.0);
            c.fill_circle(bx, by, 1.95, color, 1.0);
        }
    }
    c.draw_effects(x + 2.0, head_y, p, ink);
}

fn render_owl(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [62, 42, 54];
    let plumage = [135, 86, 76];
    let cream = [248, 222, 177];
    let gold = [243, 172, 78];
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let (bob, peck) = common_bob(p);
    let base = FOOT_Y - p.hop_offset_y;
    let y = if flying { 52.0 + bob } else { base - 19.0 + bob };
    let hy = y - 18.0 + peck * 17.0;

    if !flying {
        c.fill_ellipse_rot(44.0, base, 17.0, 2.3, 0.0, ink, 0.28);
        for (x, dir) in [(38.0, 1.0), (50.0, -1.0)] {
            let stride = p.walk_phase.sin() * 4.0 * dir;
            c.fill_capsule(x - 2.8 + stride, base - 2.4, x + 3.4 + stride, base - 2.4, 1.95, ink, 1.0);
            c.fill_capsule(x - 2.0 + stride, base - 2.5, x + 2.8 + stride, base - 2.5, 1.1, gold, 1.0);
        }
    }
    let wing_pose = flying || p.pose == BirdPose::WingStretch;
    if wing_pose {
        let stroke = if flying {
            p.wing_stroke(1.)
        } else {
            (p.action_time * 9.0).sin() * 0.7 - 0.15
        };
        let feather_light = [166, 114, 96];
        let flap_angle = stroke * 0.92 - 0.12;
        for dir in [-1.0_f32, 1.0] {
            let angle = dir * flap_angle;
            let (sin_a, cos_a) = angle.sin_cos();
            let sx = 44.0 + dir * 10.5;
            let sy = y - 3.0;
            let wx = sx + dir * cos_a * 12.5;
            let wy = sy + dir * sin_a * 12.5;
            for &(reach, spread, r) in &[(22.0_f32, -2.5_f32, 2.3_f32), (24.0, 0.5, 2.4), (21.5, 3.3, 2.2)] {
                let fx = sx + dir * cos_a * reach - sin_a * spread;
                let fy = sy + dir * sin_a * reach + cos_a * spread;
                c.fill_capsule(wx, wy, fx, fy, r + 1.0, ink, 1.0);
                c.fill_capsule(wx, wy, fx, fy, r, plumage, 1.0);
            }
            c.fill_ellipse_rot(wx, wy, 15.0, 6.2, angle, ink, 1.0);
            c.fill_ellipse_rot(wx, wy, 13.6, 4.9, angle, plumage, 1.0);
            let hx_w = sx + dir * cos_a * 10.5;
            let hy_w = sy + dir * sin_a * 10.5 - 1.0;
            c.fill_ellipse_rot(hx_w, hy_w, 9.2, 2.6, angle, feather_light, 0.75);
        }
    }

    c.fill_ellipse_rot(44.0, y, 16.3, 17.0, 0.0, ink, 1.0);
    c.fill_ellipse_rot(44.0, y, 14.8, 15.6, 0.0, plumage, 1.0);
    c.fill_ellipse_rot(45.0, y + 3.2, 10.6, 10.5, 0.02, cream, 1.0);
    for (x, offset) in [(40.0, 4.0), (49.0, 4.0), (45.0, 9.0)] {
        c.fill_capsule(x - 1.6, y + offset, x, y + offset + 1.7, 0.68, plumage, 0.82);
        c.fill_capsule(x, y + offset + 1.7, x + 1.6, y + offset, 0.68, plumage, 0.82);
    }
    let hx = 45.5;
    for dir in [-1.0, 1.0] {
        c.fill_triangle((hx + dir * 7.0, hy - 6.0), (hx + dir * 14.7, hy - 20.0), (hx + dir * 17.5, hy - 2.0), ink, 1.0);
        c.fill_triangle((hx + dir * 8.9, hy - 6.5), (hx + dir * 14.3, hy - 16.4), (hx + dir * 15.6, hy - 3.5), plumage, 1.0);
    }
    c.fill_ellipse_rot(hx, hy, 19.3, 14.8, 0.0, ink, 1.0);
    c.fill_ellipse_rot(hx, hy, 17.8, 13.3, 0.0, plumage, 1.0);
    for ex in [hx - 7.4, hx + 7.4] {
        c.fill_circle(ex, hy + 0.5, 8.2, cream, 1.0);
        if sleeping || p.blink {
            c.fill_capsule(ex - 3.5, hy + 0.5, ex, hy + 2.1, 0.9, ink, 1.0);
            c.fill_capsule(ex, hy + 2.1, ex + 3.5, hy + 0.5, 0.9, ink, 1.0);
        } else {
            c.fill_circle(ex, hy, 4.7, gold, 1.0);
            c.fill_circle(ex + 0.65, hy + 0.1, 3.0, ink, 1.0);
            c.fill_circle(ex + 1.65, hy - 1.3, 1.1, [255, 252, 231], 1.0);
        }
    }
    c.fill_triangle((hx - 3.4, hy + 3.0), (hx + 3.4, hy + 3.0), (hx, hy + 9.1), ink, 1.0);
    c.fill_triangle((hx - 2.1, hy + 3.9), (hx + 2.1, hy + 3.9), (hx, hy + 7.6), gold, 1.0);
    c.draw_effects(hx, hy, p, ink);
}

fn draw_hanging_silk(c: &mut Canvas<'_>, anchor: (f32, f32), grip: (f32, f32)) {
    let drop = grip.1 - anchor.1;
    if drop <= 1.0 {
        return;
    }

    let opacity = (drop / 8.0).min(1.0);
    let bend = (grip.0 - anchor.0).clamp(-25.0, 25.0) * 0.24;
    let mut previous = anchor;
    for segment in 1..=8 {
        let t = segment as f32 / 8.0;
        let point = (
            anchor.0 + (grip.0 - anchor.0) * t + bend * t * (1.0 - t) * 4.0,
            anchor.1 + drop * t,
        );
        c.fill_capsule(previous.0, previous.1, point.0, point.1, 1.1, [40, 54, 71], opacity * 0.65);
        c.fill_capsule(previous.0, previous.1, point.0, point.1, 0.60, [234, 249, 255], opacity);
        previous = point;
    }
}

fn render_ghost(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let outline = [104, 122, 154];
    let inner_hem = [164, 184, 212];
    let fold = [208, 222, 240];
    let white = [250, 253, 255];
    let ink = [32, 38, 58];
    let phase = p.anim_time.rem_euclid(15.0);
    let drifting = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleep = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let wave = !sleep && (p.pose == BirdPose::WingStretch || (3.0..5.4).contains(&phase));
    let boo = !sleep && (p.chirp_timer > 0.0 || p.pose == BirdPose::Singing || (12.4..13.3).contains(&phase));
    let vanish_time = if p.pose == BirdPose::Preening { Some(p.action_time / 2.2) }
        else if (7.4..9.7).contains(&phase) { Some((phase - 7.4) / 2.3) } else { None };
    let opacity = vanish_time.map_or(1.0, |t| 1.0 - 0.86 * (t.clamp(0.0, 1.0) * std::f32::consts::PI).sin().powi(2));
    let puff = if boo { 2.0 + (p.anim_time * 9.0).sin() * 0.7 } else { 0.0 };

    let x = 44.0 + (p.anim_time * 2.0).sin() * 1.6;
    let y = if drifting { 45.0 } else { 52.0 } + (p.anim_time * 3.0).sin() * 2.8;
    let sway = (p.anim_time * 4.2).sin() * 3.8;

    if !drifting {
        c.fill_ellipse_rot(x, FOOT_Y, 15.5, 2.2, 0.0, [58, 72, 102], 0.22);
    }

    // Back underside of the draped white bedsheet (visible between the front wavy hem pleats).
    c.fill_ellipse_rot(x + sway * 0.35, y + 17.5, 16.5 + puff * 0.5, 6.8, 0.0, outline, 1.0);
    c.fill_ellipse_rot(x + sway * 0.35, y + 17.0, 15.0 + puff * 0.5, 5.5, 0.0, inner_hem, 1.0);

    // Classic draped-cloth bell silhouette: domed head flaring smoothly down into a flowing sheet.
    let head_y = y - 10.5;
    let hem_y = y + 20.5;
    let arm_lift_r = if wave { 6.5 + (p.anim_time * 11.0).sin() * 2.5 } else if boo { 4.8 } else { 0.0 };
    let arm_lift_l = if boo { 4.8 } else { (p.anim_time * 3.4).sin() * 1.4 };

    // Outline pass of the draped sheet + subtle cloth-covered arm billows underneath.
    c.fill_ellipse_rot(x, head_y, 14.2 + puff * 0.4, 13.8 + puff * 0.3, 0.0, outline, 1.0);
    for i in 0..=14 {
        let t = i as f32 / 14.0;
        let ly = head_y + 3.0 + t * (hem_y - head_y - 3.0);
        let half_w = 13.4 + 6.4 * t.powf(0.85) + puff * 0.45;
        let drift = sway * t * t;
        c.fill_capsule(x - half_w + drift, ly, x + half_w + drift, ly, 2.8, outline, 1.0);
    }
    // Subtle hands pushing out from under the bedsheet (cloth-draped nubs, not separate stick arms).
    c.fill_capsule(x - 12.0, y + 1.0, x - 20.0 - puff * 0.5, y + 5.0 - arm_lift_l, 4.6, outline, 1.0);
    c.fill_capsule(x + 12.0, y + 1.0, x + 20.0 + puff * 0.5, y + 4.5 - arm_lift_r, 4.6, outline, 1.0);
    // Wavy scalloped hem pleats (5 flowing cloth lobes).
    let lobes = [-15.0, -7.8, 0.0, 8.0, 15.2];
    for (idx, &dx) in lobes.iter().enumerate() {
        let wave_y = (p.anim_time * 4.5 + idx as f32 * 1.25).sin() * 2.4;
        let lx = x + dx + sway * (0.75 + 0.1 * (idx as f32 - 2.0).abs());
        let ly = hem_y + if idx % 2 == 0 { 1.6 } else { -0.4 } + wave_y;
        c.fill_capsule(x + dx * 0.78 + sway * 0.4, y + 8.0, lx, ly, 4.6, outline, 1.0);
    }

    // Inner bright-white cloth pass.
    c.fill_ellipse_rot(x, head_y, 12.8 + puff * 0.4, 12.4 + puff * 0.3, 0.0, white, 1.0);
    for i in 0..=14 {
        let t = i as f32 / 14.0;
        let ly = head_y + 3.0 + t * (hem_y - head_y - 4.0);
        let half_w = 12.0 + 6.2 * t.powf(0.85) + puff * 0.45;
        let drift = sway * t * t;
        c.fill_capsule(x - half_w + drift, ly, x + half_w + drift, ly, 2.3, white, 1.0);
    }
    c.fill_capsule(x - 11.5, y + 1.0, x - 19.6 - puff * 0.5, y + 4.8 - arm_lift_l, 3.35, white, 1.0);
    c.fill_capsule(x + 11.5, y + 1.0, x + 19.6 + puff * 0.5, y + 4.3 - arm_lift_r, 3.35, white, 1.0);
    for (idx, &dx) in lobes.iter().enumerate() {
        let wave_y = (p.anim_time * 4.5 + idx as f32 * 1.25).sin() * 2.4;
        let lx = x + dx + sway * (0.75 + 0.1 * (idx as f32 - 2.0).abs());
        let ly = hem_y - 0.3 + if idx % 2 == 0 { 1.5 } else { -0.5 } + wave_y;
        c.fill_capsule(x + dx * 0.76 + sway * 0.4, y + 7.5, lx, ly, 3.4, white, 1.0);
    }

    // Soft vertical drapery folds so it clearly reads as a draped white sheet over the head!
    for &(fx, strength) in &[(-10.5, 0.75), (-3.8, 0.55), (4.4, 0.58), (11.2, 0.72)] {
        let top_p = (x + fx * 0.72, y - 0.5);
        let bot_p = (x + fx + sway * 0.78, hem_y + 0.2);
        c.fill_capsule(top_p.0, top_p.1, bot_p.0, bot_p.1, 1.55, fold, strength);
    }
    // Soft highlight on crown of draped head
    c.fill_ellipse_rot(x - 4.2, head_y - 6.8, 4.6, 2.1, -0.35, [255, 255, 255], 0.95);

    // Expressive Casper-style face on the draped head (facing slightly right).
    for &(dx, rx) in &[(-3.6, 2.55), (5.8, 2.25)] {
        let eye_x = x + dx;
        let eye_y = head_y + 1.2;
        if p.blink || sleep {
            c.fill_capsule(eye_x - 1.7, eye_y + 0.4, eye_x + 1.7, eye_y + 0.4, 0.78, ink, 1.0);
        } else {
            let ry = if boo { 4.1 } else { 3.35 };
            c.fill_ellipse_rot(eye_x, eye_y, rx, ry, 0.04, ink, 1.0);
            c.fill_circle(eye_x + 0.55, eye_y - 1.1, 0.88, white, 0.95);
            c.fill_circle(eye_x - 0.5, eye_y + 0.9, 0.42, white, 0.65);
        }
    }
    // Subtle rosy cheeks
    for dx in [-8.2, 9.6] {
        c.fill_ellipse_rot(x + dx, head_y + 5.6, 2.4, 1.2, 0.0, [244, 180, 196], 0.55);
    }
    // Mouth: friendly Casper smile or surprised "O" boo mouth
    if boo {
        c.fill_ellipse_rot(x + 1.4, head_y + 7.6, 3.0, 3.8, 0.0, ink, 1.0);
        c.fill_ellipse_rot(x + 1.5, head_y + 9.0, 1.6, 0.95, 0.0, [238, 152, 174], 0.9);
        for side in [-1.0, 1.0] {
            let spark_x = x + side * 25.0;
            c.fill_capsule(spark_x, head_y - 2.0, spark_x + side * 4.0, head_y - 2.0, 0.72, [132, 176, 224], 0.9);
            c.fill_capsule(spark_x - side, head_y - 7.5, spark_x + side * 2.2, head_y - 10.5, 0.72, [132, 176, 224], 0.9);
        }
    } else if !sleep {
        c.fill_capsule(x - 1.4, head_y + 6.4, x + 1.3, head_y + 7.7, 0.76, ink, 1.0);
        c.fill_capsule(x + 1.3, head_y + 7.7, x + 3.9, head_y + 6.2, 0.76, ink, 1.0);
    }
    if p.heart_timer > 0.0 {
        c.draw_effects(x + 3.0, head_y + 4.0, p, ink);
    }
    // The layered window expects premultiplied BGRA, so fade color and alpha together.
    if opacity < 1.0 {
        for channel in buf {
            *channel = (*channel as f32 * opacity).round() as u8;
        }
    }
}

fn render_spider(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [29, 21, 44];
    let plum = [81, 54, 115];
    let violet = [139, 100, 178];
    let lilac = [188, 150, 218];
    let amber = [249, 181, 107];
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let (bob, _) = common_bob(p);
    let floor = FOOT_Y - p.hop_offset_y;
    let y = if flying { 56.0 + bob } else { floor - 12.0 + bob };
    let mut hang = 0.0;
    let mut sway = 0.0;
    if let Some((anchor_x, anchor_y)) = p.silk_anchor {
        let x = if p.facing_right { anchor_x } else { CANVAS_SIZE as f32 - 1.0 - anchor_x };
        hang = ((FOOT_Y - anchor_y) / 16.0).clamp(0.0, 1.0);
        sway = ((x - CANVAS_SIZE as f32 * 0.5) / 26.0).clamp(-1.0, 1.0) * hang;
        draw_hanging_silk(&mut c, (x, anchor_y), (35.0, y - 4.0));
    } else if !flying {
        c.fill_ellipse_rot(43.0, floor, 27.0, 2.2, 0.0, ink, 0.25);
    }
    for side in [-1.0, 1.0] {
        for i in 0..4 {
            let angle = p.walk_phase + (i as f32 + (side + 1.0) * 0.5) * std::f32::consts::PI;
            let flex = (p.action_time * 6.5 + i as f32 * 0.9 + side).sin();
            let stride = if sleeping {
                0.0
            } else {
                angle.sin() * 3.0 * (1.0 - hang) + (flex * 3.5 - sway * 4.0) * hang
            };
            let far = side < 0.0;
            let root = 34.0 + i as f32 * 6.0;
            let knee_x = [18.0, 31.0, 55.0, 70.0][i] + if far { 3.5 } else { 0.0 };
            let knee_y = y + if far { [-13.0, -21.0, -18.0, -12.0][i] } else { [-4.0, 1.0, 0.0, -5.0][i] };
            let knee = (knee_x + stride * 0.45, knee_y + hang * (5.0 + flex * 2.0));
            let tip_x = [9.0, 24.0, 64.0, 79.0][i] + if far { 4.0 } else { 0.0 };
            let tip_y = if far { y + 3.0 } else if flying { y + 13.0 } else { floor - 2.4 };
            let lift = if p.walking() { angle.cos().max(0.0) * 3.0 } else { 0.0 };
            let tip = (tip_x + stride, tip_y - lift + hang * (3.0 + flex * 2.0));
            let leg = if far { plum } else { violet };
            c.fill_capsule(root, y - 2.0, knee.0, knee.1, 2.5, ink, 1.0);
            c.fill_capsule(knee.0, knee.1, tip.0, tip.1, 1.8, ink, 1.0);
            c.fill_capsule(root, y - 2.0, knee.0, knee.1, 1.25, leg, 1.0);
            c.fill_capsule(knee.0, knee.1, tip.0, tip.1, 0.75, leg, 1.0);
            c.fill_circle(knee.0, knee.1, 1.35, if far { violet } else { lilac }, 1.0);
        }
    }
    let body_tilt = -0.28 + sway * 0.23;
    c.fill_ellipse_rot(32.0, y - 7.0, 15.4, 12.5, body_tilt, ink, 1.0);
    c.fill_ellipse_rot(32.0, y - 7.0, 13.8, 10.9, body_tilt, plum, 1.0);
    c.fill_ellipse_rot(29.0, y - 11.0, 8.3, 5.2, body_tilt, violet, 1.0);
    c.fill_ellipse_rot(27.0, y - 13.0, 4.3, 1.7, body_tilt, lilac, 0.9);
    c.fill_ellipse_rot(34.0, y - 9.0, 2.3, 4.3, -0.52, amber, 1.0);
    c.fill_circle(28.8, y - 6.5, 1.35, amber, 1.0);
    c.fill_ellipse_rot(53.0, y - 3.0, 13.4, 11.7, 0.12, ink, 1.0);
    c.fill_ellipse_rot(53.0, y - 3.0, 11.8, 10.0, 0.12, violet, 1.0);
    c.fill_ellipse_rot(53.0, y + 1.4, 9.6, 5.6, 0.12, plum, 1.0);
    c.fill_circle(44.8, y - 7.1, 1.65, ink, 1.0);
    c.fill_circle(45.1, y - 7.6, 0.58, lilac, 1.0);
    for (x, radius) in [(51.0, 4.4), (59.9, 3.6)] {
        if sleeping || p.blink {
            c.fill_capsule(x - 2.2, y - 2.5, x + 2.2, y - 2.9, 0.85, ink, 1.0);
        } else {
            c.fill_circle(x, y - 3.7, radius + 0.55, lilac, 1.0);
            c.fill_circle(x, y - 3.7, radius, ink, 1.0);
            c.fill_ellipse_rot(x + 0.7, y - 1.9, radius * 0.52, 1.1, -0.15, [101, 200, 192], 1.0);
            c.fill_circle(x - 0.85, y - 5.1, radius * 0.30, [255, 248, 232], 1.0);
        }
    }
    for x in [53.5, 58.5] {
        c.fill_ellipse_rot(x, y + 6.1, 2.15, 2.55, 0.25, ink, 1.0);
        c.fill_circle(x + 0.2, y + 5.6, 1.25, amber, 1.0);
    }
    c.draw_effects(55.0, y - 3.0, p, ink);
}

fn render_caterpillar(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [49, 71, 39];
    let body = [156, 196, 76];
    let light = [199, 222, 103];
    let head = [182, 211, 84];
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let (bob, _) = common_bob(p);
    let floor = FOOT_Y - p.hop_offset_y;
    let y = if flying { 57.0 + bob } else { floor - 7.5 };
    let phase = if p.walking() { p.walk_phase * 1.2 } else { p.anim_time * 4.5 };
    let mut spine = [(0.0, 0.0); 6];
    for (i, segment) in spine.iter_mut().enumerate() {
        let t = i as f32 / 5.0;
        let arch = (phase - t * 4.7).sin().max(0.0) * if sleeping { 2.0 } else { 7.0 };
        *segment = (22.0 + i as f32 * 6.3 + (phase - t * 3.2).cos() * 1.4, y - arch);
    }
    if !flying {
        c.fill_ellipse_rot(44.0, floor, 24.0, 2.1, 0.0, ink, 0.25);
    }
    for (i, &(x, sy)) in spine.iter().enumerate() {
        if !flying {
            c.fill_ellipse_rot(x - 1.0, (sy + 6.1).min(floor - 1.2), 2.1, 1.6, 0.0, ink, 1.0);
        }
        let radius = 5.0 + i as f32 * 0.48;
        c.fill_circle(x, sy, radius + 1.1, ink, 1.0);
        c.fill_circle(x, sy, radius, if i % 2 == 0 { light } else { body }, 1.0);
        c.fill_circle(x - 0.8, sy - radius * 0.47, 1.05, [243, 230, 143], 0.9);
    }
    let (nx, ny) = spine[5];
    let (hx, hy) = (nx + 8.0, ny - if sleeping { 0.0 } else { 5.0 });
    c.fill_circle(hx, hy, 10.5, ink, 1.0);
    c.fill_circle(hx, hy, 9.1, head, 1.0);
    for (dx, length) in [(-3.8, 12.5), (3.6, 13.6)] {
        let tip_x = hx + dx + phase.sin() * 0.8;
        c.fill_capsule(hx + dx * 0.63, hy - 6.8, tip_x, hy - length, 0.78, ink, 1.0);
        c.fill_circle(tip_x, hy - length, 1.35, ink, 1.0);
    }
    if sleeping || p.blink {
        c.fill_capsule(hx + 0.5, hy - 0.5, hx + 4.4, hy, 0.69, ink, 1.0);
    } else {
        c.fill_circle(hx + 3.0, hy - 0.6, 2.4, ink, 1.0);
        c.fill_circle(hx + 3.6, hy - 1.5, 0.73, [252, 249, 213], 1.0);
    }
    c.fill_ellipse_rot(hx + 3.5, hy + 3.1, 2.1, 0.95, 0.0, [221, 137, 102], 0.88);
    c.draw_effects(hx, hy, p, ink);
}

fn render_butterfly(buf: &mut [u8], p: &RenderParams) {
    let mut c = Canvas::new(buf, CANVAS_SIZE, CANVAS_SIZE, !p.facing_right);
    let ink = [58, 40, 69];
    let coral = [218, 107, 129];
    let violet = [152, 104, 174];
    let amber = [247, 167, 125];
    let cream = [255, 225, 167];
    let flying = matches!(p.pose, BirdPose::Flying | BirdPose::Dragged);
    let sleeping = matches!(p.pose, BirdPose::Sleeping | BirdPose::Fainted);
    let (bob, peck) = common_bob(p);
    let floor = FOOT_Y - p.hop_offset_y;
    let y = if flying { 49.0 + bob } else { floor - 13.0 + bob };
    let spread = if p.forest_stroke.is_some() {
        0.73 + 0.27 * p.wing_stroke(1.)
    } else if flying {
        0.47 + 0.53 * (p.flap_phase * 1.28).sin().abs()
    } else if p.pose == BirdPose::WingStretch {
        0.35 + 0.65 * (p.action_time * 5.0).sin().abs()
    } else if sleeping {
        0.26
    } else {
        0.55 + 0.11 * (p.anim_time * 2.2).sin()
    };

    if !flying {
        c.fill_ellipse_rot(44.0, floor, 14.5, 1.8, 0.0, ink, 0.24);
        for x in [39.0, 48.0] {
            c.fill_capsule(x, y + 5.0, x + 3.0, floor - 1.4, 0.9, ink, 1.0);
        }
    }
    for side in [-1.0, 1.0] {
        let lower_x = 43.0 + side * 12.4 * spread;
        let upper_x = 43.0 + side * 17.0 * spread;
        let lower_angle = side * 0.71;
        let upper_angle = -side * 0.77;
        c.fill_ellipse_rot(lower_x, y + 0.2, 14.9 * spread, 8.9, lower_angle, ink, 1.0);
        c.fill_ellipse_rot(lower_x, y + 0.2, 13.3 * spread, 7.5, lower_angle, violet, 1.0);
        c.fill_ellipse_rot(lower_x + side * 4.1 * spread, y + 3.2, 4.3 * spread, 4.4, lower_angle, cream, 0.94);
        c.fill_ellipse_rot(upper_x, y - 12.8, 19.4 * spread, 11.3, upper_angle, ink, 1.0);
        c.fill_ellipse_rot(upper_x, y - 12.8, 17.7 * spread, 9.9, upper_angle, coral, 1.0);
        c.fill_ellipse_rot(upper_x + side * 3.7 * spread, y - 17.0, 8.9 * spread, 5.8, upper_angle, amber, 1.0);
        c.fill_ellipse_rot(upper_x + side * 6.9 * spread, y - 20.9, 2.9 * spread, 2.5, upper_angle, cream, 1.0);
    }
    c.fill_capsule(43.0, y + 8.1, 47.0, y - 3.4, 3.0, ink, 1.0);
    c.fill_capsule(43.8, y + 6.0, 47.0, y - 3.4, 1.5, violet, 1.0);
    let hx = 48.0 + peck * 3.0;
    let hy = y - 4.4 + peck * 3.0;
    for (dx, top) in [(-3.0, 14.5), (6.8, 13.0)] {
        let tip_x = hx + dx + (p.anim_time * 4.0).sin() * 0.75;
        c.fill_capsule(hx, hy - 2.0, tip_x, hy - top, 0.78, ink, 1.0);
        c.fill_circle(tip_x, hy - top, 1.35, ink, 1.0);
    }
    c.fill_circle(hx, hy, 5.25, ink, 1.0);
    c.fill_circle(hx + 0.2, hy - 0.15, 3.9, violet, 1.0);
    if sleeping || p.blink {
        c.fill_capsule(hx + 0.4, hy - 0.2, hx + 2.5, hy + 0.1, 0.6, ink, 1.0);
    } else {
        c.fill_circle(hx + 1.4, hy - 0.6, 1.6, cream, 1.0);
        c.fill_circle(hx + 1.9, hy - 0.55, 0.85, ink, 1.0);
    }
    c.draw_effects(hx, hy, p, ink);
}
