#![windows_subsystem = "windows"]

mod bird;
mod edge;
mod render;
mod settings;
mod win32;

use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::path::PathBuf;

use bird::{Bird, Rng};
use render::{
    render_bird, render_food, render_tray_icon, PetKind, CANVAS_SIZE, FOOD_SIZE, PALETTES,
    PET_KINDS, PET_NAMES,
};
use settings::Settings;
use win32::*;

const TIMER_ID: usize = 1;
const FRAME_MS: UINT = 33; // ~30 FPS
const AUTO_REROLL_INTERVAL_MS: u64 = 20 * 60 * 1000;

fn overlaps_rdp(areas: &[RECT], x: i32, y: i32, width: i32, height: i32) -> bool {
    areas.iter().any(|area| area.intersects_horiz_band(x, x + width, y, y + height))
}

struct PetWindow {
    hwnd: HWND,
    bird: Bird,
    surface: LayeredSurface,
    food_hwnd: HWND,
    food_surface: LayeredSurface,
    edge_swing_surface: Option<LayeredSurface>,
    food_visible: bool,
    mouse_down: bool,
    dragging: bool,
    down_pt: POINT,
}

impl PetWindow {
    fn present(&mut self, rdp_areas: &[RECT]) {
        let (wx, wy) = self.bird.window_top_left();
        if self.bird.attached_to_hidden_edge() || overlaps_rdp(rdp_areas, wx, wy, CANVAS_SIZE, CANVAS_SIZE) {
            unsafe {
                ShowWindow(self.hwnd, SW_HIDE);
                ShowWindow(self.food_hwnd, SW_HIDE);
            }
            self.food_visible = false;
            return;
        }
        let params = self.bird.render_params();
        if self.bird.hangs_under_top_vine() {
            render::render_overhead_climber(self.surface.pixels_mut(), &params);
        } else {
            render_bird(self.surface.pixels_mut(), &params);
        }
        self.surface.present(self.hwnd, wx, wy);
        unsafe {
            if IsWindowVisible(self.hwnd) == 0 {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }

        let swing = self.bird.edge_swing_line().map(|(anchor, grip, style)| {
            let x = anchor.0.round() as i32 - edge::SWING_WIDTH / 2;
            let y = anchor.1.round() as i32 - 4;
            (anchor, grip, style, x, y)
        }).filter(|&(_, _, _, x, y)| !overlaps_rdp(rdp_areas, x, y, edge::SWING_WIDTH, edge::SWING_HEIGHT));
        let food = self.bird.food_render_info().filter(|&(_, x, y, _)| {
            !overlaps_rdp(rdp_areas, x, y, FOOD_SIZE, FOOD_SIZE)
        });
        if let Some((anchor, grip, style, x, y)) = swing {
            let local = |(px, py): (f32, f32)| (px - x as f32, py - y as f32);
            let surface = self.edge_swing_surface.get_or_insert_with(|| {
                LayeredSurface::new(edge::SWING_WIDTH, edge::SWING_HEIGHT)
            });
            render::render_edge_swing(surface.pixels_mut(), style, local(anchor), local(grip));
            surface.present(self.food_hwnd, x, y);
            if !self.food_visible {
                unsafe { ShowWindow(self.food_hwnd, SW_SHOWNOACTIVATE); }
                self.food_visible = true;
            }
        } else if let Some((kind, fx, fy, scale)) = food {
            render_food(self.food_surface.pixels_mut(), kind, scale);
            if !self.food_visible {
                unsafe {
                    ShowWindow(self.food_hwnd, SW_SHOWNOACTIVATE);
                }
                self.food_visible = true;
            }
            self.food_surface.present(self.food_hwnd, fx, fy);
        } else if self.food_visible {
            unsafe {
                ShowWindow(self.food_hwnd, SW_HIDE);
            }
            self.food_visible = false;
        }
    }

    fn destroy_windows(&self) {
        unsafe {
            if !self.food_hwnd.is_null() {
                DestroyWindow(self.food_hwnd);
            }
            if !self.hwnd.is_null() {
                DestroyWindow(self.hwnd);
            }
        }
    }
}

struct FallingDecoration {
    work: RECT,
    fall_work: RECT,
    style: edge::Style,
    source_index: Option<usize>,
    side: Option<bool>,
    regrow_at: u64,
    window: Option<(HWND, LayeredSurface)>,
    origin: (f32, f32),
    flower_index: Option<usize>,
    started_at: u64,
    lands_at: u64,
    expires_at: u64,
    drift: Option<f32>,
    rotation: f32,
    landed: bool,
    position: (i32, i32),
}

impl FallingDecoration {
    fn update(&mut self, now: u64, visible: bool) {
        if now >= self.expires_at {
            self.close_window();
        }
        let Some((hwnd, surface)) = &mut self.window else { return };
        unsafe {
            if visible != (IsWindowVisible(*hwnd) != 0) {
                ShowWindow(*hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
        }
        if !visible || self.landed {
            return;
        }
        let progress = (now.saturating_sub(self.started_at) as f32 / (self.lands_at - self.started_at) as f32).min(1.0);
        let half = render::DECORATION_SIZE as f32 * 0.5;
        let (x, descent) = if let Some(drift) = self.drift {
            self.rotation = progress * 12.0 + drift * 0.03;
            (self.origin.0 + progress * drift + (progress * 18.0).sin() * 24.0 * (1.0 - progress), progress)
        } else {
            (self.origin.0, progress * progress)
        };
        let x = x.clamp(self.fall_work.left as f32 + half, self.fall_work.right as f32 - half);
        let floor = self.fall_work.bottom as f32 - half;
        let y = self.origin.1 + (floor - self.origin.1) * descent;
        render::render_fallen_decoration(surface.pixels_mut(), self.flower_index, self.rotation);
        self.position = ((x - half).round() as i32, (y - half).round() as i32);
        surface.present(*hwnd, self.position.0, self.position.1);
        self.landed = progress >= 1.0;
    }

    fn close_window(&mut self) {
        if let Some((hwnd, _surface)) = self.window.take() {
            unsafe { DestroyWindow(hwnd); }
        }
    }
}

struct DecorationDrag {
    hwnd: HWND,
    cursor: POINT,
    position: (i32, i32),
    moved: bool,
}

struct VineInsect {
    hwnd: HWND,
    surface: LayeredSurface,
    kind: render::VineInsectKind,
    work: RECT,
    style: edge::Style,
    right: bool,
    start_y: f32,
    speed: f32,
    started_at: u64,
}

impl VineInsect {
    fn path_point(&self, distance: f32) -> Option<(f32, f32, usize)> {
        let corner = 18.0;
        let top = self.work.top as f32;
        let side_x = |right, y| edge::screen_x(self.work, right, edge::stem(self.style, y).max(3.0));
        let top_y = |x| edge::top_stem(self.style, self.work, x).max(top + 3.0);
        let from = edge::screen_x(self.work, self.right, corner);
        let to = edge::screen_x(self.work, !self.right, corner);
        let turn = if self.right { 3 } else { 1 };
        let across = (to - from).abs();
        let up = self.start_y - corner;
        let blend = |a: f32, b: f32, t: f32| a + (b - a) * t;

        if distance < up {
            let y = self.start_y - distance;
            Some((side_x(self.right, y), top + y, 0))
        } else if distance < up + corner {
            let t = (distance - up) / corner;
            Some((blend(side_x(self.right, corner), from, t), blend(top + corner, top_y(from), t), turn))
        } else if distance < up + corner + across {
            let x = blend(from, to, (distance - up - corner) / across);
            Some((x, top_y(x), turn))
        } else if distance < up + 2.0 * corner + across {
            let t = (distance - up - corner - across) / corner;
            Some((blend(to, side_x(!self.right, corner), t), blend(top_y(to), top + corner, t), 2))
        } else {
            let y = distance - up - corner - across;
            let half = (render::DECORATION_SIZE / 2) as f32;
            let height = self.work.height() as f32;
            (y < height + half).then(|| (side_x(!self.right, y.min(height)), top + y, 2))
        }
    }

    fn present(&mut self, now: u64) -> bool {
        let age = now.saturating_sub(self.started_at) as f32 / 1000.0;
        let Some((x, y, turns)) = self.path_point(age * self.speed) else { return false };
        let size = render::DECORATION_SIZE;
        let left = x.round() as i32 - size / 2;
        let top = y.round() as i32 - size / 2;
        let pixels = self.surface.pixels_mut();
        render::render_vine_insect(pixels, self.kind, age, turns);
        let visible_rows = (self.work.bottom - top).clamp(0, size);
        pixels[(visible_rows * size * 4) as usize..].fill(0);
        if visible_rows < size && !pixels.chunks_exact(4).any(|pixel| pixel[3] != 0) {
            return false;
        }
        self.surface.present(self.hwnd, left, top);
        true
    }
}

struct EdgeStrip {
    bottom: bool,
    seaweed: Option<edge::SeaweedKind>,
    hwnd: HWND,
    surface: LayeredSurface,
    base_pixels: Vec<u8>,
    bubbles: Vec<render::SeaweedBubble>,
    snow_lights: Vec<render::SnowLight>,
    rect: RECT,
    work: RECT,
    side: Option<bool>,
    missing: Vec<usize>,
}

impl EdgeStrip {
    fn interior_tree(&self) -> bool {
        self.side.is_none() && self.seaweed.is_none() && self.rect.height() == self.work.height()
    }

    fn fixed(&self) -> bool {
        self.seaweed.is_none()
            && (self.bottom || self.side.is_some() || (self.rect.top == self.work.top && !self.interior_tree()))
    }

    fn present(&mut self, style: edge::Style) {
        let tree = self.interior_tree();
        let pixels = self.surface.pixels_mut();
        self.snow_lights.clear();
        if self.bottom {
            if style == edge::Style::Snow {
                self.snow_lights = render::render_snow_sea_bottom_with_lights(
                    pixels,
                    self.rect.width(),
                    edge::WIDTH,
                );
            } else {
                render::render_horizontal_edge(pixels, self.rect.width(), style, &[], true);
            }
        } else if let Some(kind) = self.seaweed {
            match (style, kind) {
                (_, edge::SeaweedKind::Junction { up, down, left, right }) => {
                    render::render_seam_junction(pixels, self.rect.width(), self.rect.height(), style, [up, down, left, right]);
                }
                (edge::Style::Graveyard, edge::SeaweedKind::VerticalSeam) => {
                    render::render_graveyard_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Graveyard, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_graveyard_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Graveyard, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_graveyard_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (edge::Style::Graveyard, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_graveyard_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
                (edge::Style::Meadow, edge::SeaweedKind::VerticalSeam) => {
                    render::render_meadow_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Meadow, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_meadow_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Meadow, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_meadow_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (edge::Style::Meadow, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_meadow_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
                (edge::Style::Cyberpunk, edge::SeaweedKind::VerticalSeam) => {
                    render::render_cyberpunk_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Cyberpunk, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_cyberpunk_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Cyberpunk, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_cyberpunk_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (edge::Style::Cyberpunk, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_cyberpunk_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
                (edge::Style::Farm, edge::SeaweedKind::VerticalSeam) => {
                    render::render_farm_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Farm, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_farm_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Farm, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_farm_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (edge::Style::Farm, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_farm_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
                (edge::Style::Space, edge::SeaweedKind::VerticalSeam) => {
                    render::render_space_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Space, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_space_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Space, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_space_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (edge::Style::Space, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_space_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
                (edge::Style::Snow, edge::SeaweedKind::VerticalSeam) => {
                    render::render_snow_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Snow, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_snow_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Snow, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_snow_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (edge::Style::Snow, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_snow_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
                (edge::Style::Beach, edge::SeaweedKind::VerticalSeam) => {
                    render::render_beach_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Beach, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_beach_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (edge::Style::Beach, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_beach_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (edge::Style::Beach, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_beach_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
                (_, edge::SeaweedKind::VerticalSeam) => {
                    render::render_seaweed_seam(pixels, self.rect.width(), self.rect.height());
                }
                (_, edge::SeaweedKind::HorizontalSeam) => {
                    render::render_seaweed_horizontal_seam(pixels, self.rect.width(), self.rect.height());
                }
                (_, edge::SeaweedKind::WindowTop { flush }) => {
                    render::render_seaweed_window_top(pixels, self.rect.width(), self.rect.height(), flush);
                }
                (_, edge::SeaweedKind::SideWindow { flip_x }) => {
                    render::render_seaweed_side_window(pixels, self.rect.width(), self.rect.height(), flip_x);
                }
            }
        } else if tree {
            render::render_tree(pixels, self.rect.width(), self.rect.height(), style);
        } else if let Some(right) = self.side {
            render::render_edge(pixels, self.rect.height(), right, style, &self.missing);
        } else {
            let missing = if self.rect.top == self.work.top { self.missing.as_slice() } else { &[] };
            if style.is_trunk() || self.rect.top != self.work.top {
                render::render_link(pixels, self.rect.width(), style, self.rect.top - self.work.top, missing);
            } else {
                render::render_top_edge(pixels, self.rect.width(), style, missing);
            }
        }
        if style.uses_window_strips() {
            self.base_pixels.clear();
            self.base_pixels.extend_from_slice(self.surface.pixels_mut());
            self.bubbles = render::seaweed_bubbles_for_strip(
                self.rect.width(),
                self.rect.height(),
                self.seaweed,
                self.side,
                self.bottom,
            );
            let time = (unsafe { GetTickCount64() } as f32) * 0.001;
            render::draw_seaweed_bubbles(
                self.surface.pixels_mut(),
                self.rect.width(),
                self.rect.height(),
                &self.bubbles,
                time,
                style,
            );
            if !self.snow_lights.is_empty() {
                render::draw_snow_lights(
                    self.surface.pixels_mut(),
                    self.rect.width(),
                    self.rect.height(),
                    &self.snow_lights,
                    time,
                );
            }
        } else {
            self.base_pixels.clear();
            self.bubbles.clear();
            self.snow_lights.clear();
        }
        self.surface.present(self.hwnd, self.rect.left, self.rect.top);
    }

    fn present_snow_cloud(&mut self, regions: &[render::SnowCloudRegion], index: usize) {
        let pixels = self.surface.pixels_mut();
        pixels.fill(0);
        self.snow_lights = render::render_snow_cloud_strip(pixels, regions, index, self.side);
        self.base_pixels.clear();
        self.base_pixels.extend_from_slice(pixels);
        if self.bubbles.is_empty() {
            self.bubbles = render::seaweed_bubbles_for_strip(
                self.rect.width(),
                self.rect.height(),
                self.seaweed,
                self.side,
                self.bottom,
            );
        }
        let time = (unsafe { GetTickCount64() } as f32) * 0.001;
        render::draw_seaweed_bubbles(
            self.surface.pixels_mut(),
            self.rect.width(),
            self.rect.height(),
            &self.bubbles,
            time,
            edge::Style::Snow,
        );
        if !self.snow_lights.is_empty() {
            render::draw_snow_lights(
                self.surface.pixels_mut(),
                self.rect.width(),
                self.rect.height(),
                &self.snow_lights,
                time,
            );
        }
        self.surface.present(self.hwnd, self.rect.left, self.rect.top);
    }

    fn present_bubbles(&mut self, time: f32, style: edge::Style) {
        if (self.bubbles.is_empty() && self.snow_lights.is_empty()) || self.base_pixels.is_empty() {
            return;
        }
        let pixels = self.surface.pixels_mut();
        pixels.copy_from_slice(&self.base_pixels);
        render::draw_seaweed_bubbles(pixels, self.rect.width(), self.rect.height(), &self.bubbles, time, style);
        if !self.snow_lights.is_empty() {
            render::draw_snow_lights(pixels, self.rect.width(), self.rect.height(), &self.snow_lights, time);
        }
        self.surface.present(self.hwnd, self.rect.left, self.rect.top);
    }
}

struct AppState {
    hinst: HINSTANCE,
    pet_class: Vec<u16>,
    food_class: Vec<u16>,
    title_w: Vec<u16>,
    pets: Vec<PetWindow>,
    _tray: TrayIcon,
    settings_path: Option<PathBuf>,
    edge_enabled: bool,
    edge_style: edge::Style,
    edge_layout: Option<(Vec<(RECT, RECT)>, edge::Style)>,
    edge_windows: Vec<EdgeStrip>,
    decorations: Vec<FallingDecoration>,
    decoration_class: Vec<u16>,
    decoration_drag: Option<DecorationDrag>,
    next_cleanup_at: u64,
    next_decoration_at: u64,
    decoration_rng: Rng,
    vine_insects: Vec<VineInsect>,
    insect_rng: Rng,
    rdp_areas: Vec<RECT>,
    maximized_areas: Vec<RECT>,
    fullscreen_areas: Vec<RECT>,

    selected_kind: PetKind,
    border_only: bool,
    paused: bool,
    mix_species: bool,
    auto_reroll: bool,
    next_auto_reroll_at: u64,
    palette_idx: usize,
    spawn_counter: u64,
    flock_rng: Rng,
    last_tick: u64,
    topmost_counter: u32,
}

impl AppState {
    fn clear_edges(&mut self) {
        for strip in self.edge_windows.drain(..) {
            unsafe { DestroyWindow(strip.hwnd); }
        }
        edge::set_links(Vec::new());
        edge::set_areas(Vec::new());
        edge::set_fish_seams(Vec::new());
    }

    fn refresh_edges(&mut self) -> bool {
        let style = self.edge_style;
        let bounds = if style == edge::Style::Off { Vec::new() } else { monitor_bounds() };
        let work_areas: Vec<_> = bounds.into_iter().filter(|area| {
            !self.maximized_areas.contains(area)
                && !self.rdp_areas.contains(area)
                && !self.fullscreen_areas.contains(area)
        }).filter_map(|bounds| {
            let work = work_area_at(bounds.left + bounds.width() / 2, bounds.top + bounds.height() / 2);
            (work.width() >= 180 && work.height() >= 160).then_some((bounds, work))
        }).collect();
        let has_fish = self.pets.iter().any(|p| matches!(p.bird.pet_kind, PetKind::Fish | PetKind::Ghost));
        let mut links: Vec<(RECT, RECT, Option<edge::SeaweedKind>)> = Vec::new();
        let mut fish_seams: Vec<edge::FishSeam> = Vec::new();
        if !work_areas.is_empty() || has_fish {
            let windows = edge_obstacles();
            for &(_, work) in &work_areas {
                if style.uses_window_strips() {
                    let mut strips = if style.is_cloud_bed() {
                        edge::cloud_bed_strips(work, &windows)
                    } else {
                        edge::seaweed_strips(work, &windows)
                    };
                    if !style.is_cloud_bed() {
                        edge::add_seam_junctions(&mut strips);
                    }
                    for &(kind, rect) in &strips {
                        match kind {
                            edge::SeaweedKind::VerticalSeam => fish_seams.push(edge::FishSeam { work, rect, horizontal: false }),
                            edge::SeaweedKind::HorizontalSeam => fish_seams.push(edge::FishSeam { work, rect, horizontal: true }),
                            _ => {}
                        }
                    }
                    links.extend(strips.into_iter()
                        .filter(|&(kind, _)| style == edge::Style::Seaweed || style.is_cloud_bed() || !matches!(kind, edge::SeaweedKind::SideWindow { .. }))
                        .map(|(kind, rect)| (work, rect, Some(kind))));
                    continue;
                }
                if has_fish {
                    for (kind, rect) in edge::seaweed_strips(work, &windows) {
                        match kind {
                            edge::SeaweedKind::VerticalSeam => fish_seams.push(edge::FishSeam { work, rect, horizontal: false }),
                            edge::SeaweedKind::HorizontalSeam => fish_seams.push(edge::FishSeam { work, rect, horizontal: true }),
                            _ => {}
                        }
                    }
                }
                links.extend(edge::open_links(work, &windows).into_iter()
                    .chain(edge::open_trees(work, &windows)).map(|rect| (work, rect, None)));
            }
            if work_areas.is_empty() && has_fish {
                for work in self.active_monitor_work_areas() {
                    for (kind, rect) in edge::seaweed_strips(work, &windows) {
                        match kind {
                            edge::SeaweedKind::VerticalSeam => fish_seams.push(edge::FishSeam { work, rect, horizontal: false }),
                            edge::SeaweedKind::HorizontalSeam => fish_seams.push(edge::FishSeam { work, rect, horizontal: true }),
                            _ => {}
                        }
                    }
                }
            }
        }
        edge::set_fish_seams(fish_seams);
        if self.edge_layout.as_ref().is_some_and(|(old_areas, old_style)| {
            *old_style == style && *old_areas == work_areas
        }) {
            // Keep the trees and unchanged links alive while windows move.
            let before = self.edge_windows.len();
            self.edge_windows.retain(|strip| {
                if strip.fixed() || links.contains(&(strip.work, strip.rect, strip.seaweed)) {
                    return true;
                }
                unsafe { DestroyWindow(strip.hwnd); }
                false
            });
            let mut changed = before != self.edge_windows.len();
            for &(work, rect, seaweed) in &links {
                if !self.edge_windows.iter().any(|strip| strip.rect == rect && strip.seaweed == seaweed) {
                    self.show_edge(work, style, None, seaweed, rect);
                    changed = true;
                }
            }
            if changed {
                if style == edge::Style::Snow {
                    self.present_snow_clouds();
                }
                self.raise_bottom_edges();
                self.sync_links();
            }
            return changed;
        }
        self.clear_edges();
        for &(_, work) in &work_areas {
            if !style.uses_window_strips() {
                self.show_edge(work, style, None, None, RECT { left: work.left + edge::TOP_INSET, top: work.top,
                    right: work.right - edge::TOP_INSET, bottom: work.top + edge::WIDTH });
            }
            for right in [false, true] {
                let x = if right { work.right - edge::WIDTH } else { work.left };
                self.show_edge(work, style, Some(right), None, RECT { left: x, top: work.top,
                    right: x + edge::WIDTH, bottom: work.bottom });
            }
        }
        for (work, rect, seaweed) in links {
            self.show_edge(work, style, None, seaweed, rect);
        }
        if style.uses_window_strips() {
            for &(_, work) in &work_areas {
                self.show_edge(work, style, None, None, RECT { left: work.left, top: work.bottom - edge::WIDTH,
                    right: work.right, bottom: work.bottom });
            }
        }
        if style == edge::Style::Snow {
            self.present_snow_clouds();
        }
        self.sync_links();
        edge::set_areas(work_areas.clone());
        self.edge_layout = Some((work_areas, style));
        true
    }

    fn present_snow_clouds(&mut self) {
        let mut works: Vec<RECT> = Vec::new();
        for strip in &self.edge_windows {
            if !strip.bottom && !works.contains(&strip.work) {
                works.push(strip.work);
            }
        }
        for work in works {
            let mut indices = Vec::new();
            let mut regions = Vec::new();
            for (idx, strip) in self.edge_windows.iter().enumerate() {
                if strip.bottom || strip.work != work {
                    continue;
                }
                let region = if let Some(right) = strip.side {
                    render::SnowCloudRegion::monitor_side(strip.rect, work, right)
                } else {
                    render::SnowCloudRegion::from_strip(strip.rect, work)
                };
                indices.push(idx);
                regions.push(region);
            }
            for (pos, idx) in indices.into_iter().enumerate() {
                self.edge_windows[idx].present_snow_cloud(&regions, pos);
            }
        }
    }

    fn raise_bottom_edges(&self) {
        for strip in &self.edge_windows {
            if strip.bottom {
                unsafe {
                    SetWindowPos(
                        strip.hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }

    fn sync_links(&self) {
        edge::set_links(self.edge_windows.iter()
            .filter(|strip| !self.edge_style.uses_window_strips() && !strip.fixed())
            .map(|strip| strip.rect).collect());
    }

    fn show_edge(&mut self, work: RECT, style: edge::Style, side: Option<bool>, seaweed: Option<edge::SeaweedKind>, rect: RECT) {
        let hwnd = self.create_decoration_window(rect, false);
        if hwnd.is_null() {
            return;
        }
        let mut strip = EdgeStrip {
            bottom: style.uses_window_strips() && side.is_none() && seaweed.is_none() && rect.bottom == work.bottom,
            seaweed,
            hwnd, work, side, rect,
            surface: LayeredSurface::new(rect.width(), rect.height()),
            base_pixels: Vec::new(),
            bubbles: Vec::new(),
            snow_lights: Vec::new(),
            missing: self.missing_decorations(work, style, side),
        };
        if !(style == edge::Style::Snow && !strip.bottom) {
            strip.present(style);
        }
        unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE); }
        self.edge_windows.push(strip);
    }

    fn redraw_edge_decorations(&mut self) {
        let style = self.edge_style;
        for i in 0..self.edge_windows.len() {
            if !self.edge_windows[i].fixed() { continue; }
            let (work, side) = (self.edge_windows[i].work, self.edge_windows[i].side);
            let missing = self.missing_decorations(work, style, side);
            let strip = &mut self.edge_windows[i];
            if strip.missing == missing {
                continue;
            }
            strip.missing = missing;
            strip.present(style);
        }
    }

    fn create_decoration_window(&self, rect: RECT, interactive: bool) -> HWND {
        let (class, extra_style) = if interactive {
            (&self.decoration_class, 0)
        } else {
            (&self.food_class, WS_EX_TRANSPARENT)
        };
        unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW
                    | extra_style | WS_EX_NOACTIVATE,
                class.as_ptr(), self.title_w.as_ptr(), WS_POPUP,
                rect.left, rect.top, rect.width(), rect.height(), null_mut(), null_mut(), self.hinst, null_mut(),
            )
        }
    }

    fn update_decorations(&mut self, now: u64) -> bool {
        let mut redraw_decorations = false;
        let dragged = self.decoration_drag.as_ref().map(|drag| drag.hwnd);
        self.decorations.retain_mut(|drop| {
            let source_visible = drop.style == self.edge_style && edge::has_work_area(drop.work);
            let half = render::DECORATION_SIZE / 2;
            let visible = if drop.landed {
                drop.style == self.edge_style
                    && edge::active_work_area(drop.position.0 + half, drop.position.1 + half).is_some()
            } else {
                drop.style == self.edge_style && edge::has_work_area(drop.fall_work)
            };
            if !drop.window.as_ref().is_some_and(|(hwnd, _)| Some(*hwnd) == dragged) {
                drop.update(now, visible);
            }
            if now >= drop.regrow_at && drop.source_index.take().is_some() {
                redraw_decorations |= source_visible;
            }
            drop.window.is_some() || drop.source_index.is_some()
        });

        let Some((areas, style)) = &self.edge_layout else { return redraw_decorations };
        if areas.is_empty() || matches!(style, edge::Style::Off | edge::Style::Hemp | edge::Style::Seaweed | edge::Style::Graveyard | edge::Style::Meadow | edge::Style::Cyberpunk | edge::Style::Farm | edge::Style::Space | edge::Style::Snow | edge::Style::Beach) || self.paused {
            return redraw_decorations;
        }
        if self.next_decoration_at == 0 {
            self.next_decoration_at = now + 20_000 + self.decoration_rng.usize_below(25_001) as u64;
        }
        if now < self.next_decoration_at {
            return redraw_decorations;
        }
        self.next_decoration_at = now + 25_000 + self.decoration_rng.usize_below(45_001) as u64;
        let (_, work) = areas[self.decoration_rng.usize_below(areas.len())];
        let style = *style;
        let flower = matches!(style, edge::Style::Flowering) && self.decoration_rng.usize_below(2) == 0;
        let span = work.width() - 2 * edge::TOP_INSET;
        let spacing = if style.is_trunk() { 83 } else { 31 };
        let sources: Vec<_> = (1..=((span - 17) / spacing) as usize)
            .filter(|&index| {
                flower == (style != edge::Style::Mossy && index % 3 == 1)
                    && !self.decorations.iter().any(|drop| {
                        drop.work == work && drop.style == style && drop.side.is_none() && drop.source_index == Some(index)
                    })
            })
            .collect();
        if let Some(&index) = sources.get(self.decoration_rng.usize_below(sources.len())) {
            redraw_decorations |= self.drop_decoration(now, work, style, index, None, flower);
        }
        redraw_decorations
    }

    fn missing_decorations(&self, work: RECT, style: edge::Style, side: Option<bool>) -> Vec<usize> {
        self.decorations.iter()
            .filter(|drop| drop.work == work && drop.style == style && drop.side == side)
            .filter_map(|drop| drop.source_index)
            .collect()
    }

    fn decoration_rect(work: RECT, style: edge::Style, index: usize, side: Option<bool>) -> RECT {
        let (mut depth, offset) = render::twig_tip(style, index);
        if side.is_none() && style.is_trunk() {
            depth += edge::link_depth(offset) - edge::stem(style, offset + 17.0);
        }
        let size = render::DECORATION_SIZE;
        let (x, y) = match side {
            Some(false) => (work.left + depth.round() as i32, work.top + offset.round() as i32),
            Some(true) => (work.right - 1 - depth.round() as i32, work.top + offset.round() as i32),
            None => (work.left + edge::TOP_INSET + offset.round() as i32, work.top + depth.round() as i32),
        };
        let (left, top) = (x - size / 2, y - size / 2);
        RECT { left, top, right: left + size, bottom: top + size }
    }

    fn drop_decoration(&mut self, now: u64, work: RECT, style: edge::Style, index: usize, side: Option<bool>, flower: bool) -> bool {
        let size = render::DECORATION_SIZE;
        let rect = Self::decoration_rect(work, style, index, side);
        let hwnd = self.create_decoration_window(rect, true);
        if hwnd.is_null() {
            return false;
        }
        let origin = ((rect.left + size / 2) as f32, (rect.top + size / 2) as f32);
        let lands_at = now + ((work.bottom as f32 - origin.1) * 9.0).max(200.0) as u64;
        let mut drop = FallingDecoration {
            work, fall_work: work, style, origin, flower_index: flower.then_some(index), lands_at,
            source_index: Some(index), side,
            regrow_at: now + 60_000 + self.decoration_rng.usize_below(120_001) as u64,
            window: Some((hwnd, LayeredSurface::new(size, size))),
            started_at: now,
            expires_at: lands_at + 300_000 + self.decoration_rng.usize_below(300_001) as u64,
            drift: Some(self.decoration_rng.usize_below(181) as f32 - 90.0),
            rotation: 0.0,
            landed: false,
            position: (rect.left, rect.top),
        };
        drop.update(now, true);
        self.decorations.push(drop);
        true
    }

    fn move_dragged_decoration(&mut self) {
        let Some(drag) = &mut self.decoration_drag else { return };
        let mut cursor = POINT::default();
        if unsafe { GetCursorPos(&mut cursor) } == 0 {
            return;
        }
        let Some(drop) = self.decorations.iter_mut().find(|drop| {
            drop.window.as_ref().is_some_and(|(hwnd, _)| *hwnd == drag.hwnd)
        }) else {
            self.decoration_drag = None;
            return;
        };
        let dx = cursor.x - drag.cursor.x;
        let dy = cursor.y - drag.cursor.y;
        if !drag.moved && dx.abs() + dy.abs() <= 5 {
            return;
        }
        drag.moved = true;
        let position = (drag.position.0 + dx, drag.position.1 + dy);
        if position != drop.position {
            if let Some((hwnd, surface)) = &drop.window {
                surface.present(*hwnd, position.0, position.1);
            }
            drop.position = position;
        }
    }

    fn release_dragged_decoration(&mut self, now: u64) {
        let Some(drag) = self.decoration_drag.take().filter(|drag| drag.moved) else { return };
        let Some(drop) = self.decorations.iter_mut().find(|drop| {
            drop.window.as_ref().is_some_and(|(hwnd, _)| *hwnd == drag.hwnd)
        }) else { return };
        let half = render::DECORATION_SIZE / 2;
        let (x, y) = (drop.position.0 + half, drop.position.1 + half);
        let work = work_area_at(x, y);
        let floor = work.bottom - half;
        let distance = (floor - y).max(0) as f32;
        let fall_ms = ((2.0 * distance / 1800.0).sqrt() * 1000.0).max(1.0) as u64;
        drop.origin = (x as f32, y.min(floor) as f32);
        drop.fall_work = work;
        drop.started_at = now;
        drop.lands_at = now + fall_ms;
        drop.expires_at += fall_ms;
        drop.drift = None;
        drop.landed = false;
        drop.update(now, drop.style == self.edge_style && edge::has_work_area(work));
    }

    fn maybe_clean_decoration(&mut self, now: u64) {
        if self.paused || now < self.next_cleanup_at {
            return;
        }
        self.next_cleanup_at = now + 4_000;
        if self.decoration_rng.usize_below(20) != 0 {
            return;
        }
        let drag = self.decoration_drag.as_ref().map(|drag| drag.hwnd);
        let half = (render::DECORATION_SIZE / 2) as f32;
        if let Some(drop) = self.decorations.iter_mut().find(|drop| {
            drop.landed && drop.window.as_ref().is_some_and(|(hwnd, _)| {
                Some(*hwnd) != drag && unsafe { IsWindowVisible(*hwnd) != 0 }
            }) && self.pets.iter().any(|pet| {
                pet.bird.can_clean_ground()
                    && (pet.bird.x - drop.position.0 as f32 - half).abs() <= 38.0
                    && (pet.bird.y - drop.position.1 as f32 - half).abs() <= 24.0
            })
        }) {
            drop.close_window();
        }
    }

    fn clear_vine_insects(&mut self) {
        for insect in self.vine_insects.drain(..) {
            unsafe { DestroyWindow(insect.hwnd); }
        }
    }

    fn update_vine_insects(&mut self, now: u64) {
        self.vine_insects.retain_mut(|insect| {
            let keep = insect.style == self.edge_style && edge::has_work_area(insect.work)
                && insect.present(now);
            if !keep {
                unsafe { DestroyWindow(insect.hwnd); }
            }
            keep
        });
        let Some((areas, style)) = &self.edge_layout else { return };
        if !matches!(style, edge::Style::Flowering | edge::Style::Mossy) {
            return;
        }
        let style = *style;
        let work_areas: Vec<_> = areas.iter().map(|&(_, work)| work).collect();
        for work in work_areas {
            if !self.vine_insects.iter().any(|insect| insect.work == work) {
                if let Some(insect) = self.spawn_vine_insect(now, work, style) {
                    self.vine_insects.push(insect);
                }
            }
        }
    }

    fn spawn_vine_insect(&mut self, now: u64, work: RECT, style: edge::Style) -> Option<VineInsect> {
        let size = render::DECORATION_SIZE;
        let hwnd = self.create_decoration_window(
            RECT { left: work.left, top: work.top, right: work.left + size, bottom: work.top + size },
            false,
        );
        if hwnd.is_null() {
            return None;
        }
        let kinds = render::VineInsectKind::ALL;
        let mut insect = VineInsect {
            hwnd, work, style,
            surface: LayeredSurface::new(size, size),
            kind: kinds[self.insect_rng.usize_below(kinds.len())],
            right: self.insect_rng.usize_below(2) == 0,
            start_y: (190 + self.insect_rng.usize_below(281) as i32).min(work.height() - size) as f32,
            speed: 18.0 + self.insect_rng.usize_below(15) as f32,
            started_at: now,
        };
        insect.present(now);
        unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE); }
        Some(insect)
    }

    fn save_settings(&self) {
        if let Some(path) = &self.settings_path {
            let settings = Settings {
                edge_style: self.edge_style,
                kind: self.selected_kind,
                count: self.pets.len(),
                mix_species: self.mix_species,
                auto_reroll: self.auto_reroll,
                border_only: self.border_only,
                top_clearance_px: top_clearance_px(),
            };
            let _ = settings.save(path);
        }
    }

    fn flock_kinds(&mut self, count: usize, resizing: bool) -> Vec<PetKind> {
        if self.mix_species {
            return PET_KINDS.iter().copied().cycle().skip(self.selected_kind.index())
                .take(count)
                .collect();
        }
        let mut group = if self.selected_kind == PetKind::Bird {
            PetKind::FOREST.to_vec()
        } else if count >= 2 && PetKind::FARM.contains(&self.selected_kind) {
            PetKind::FARM.to_vec()
        } else if count >= 2 && PetKind::GRAVEYARD.contains(&self.selected_kind) {
            PetKind::GRAVEYARD.to_vec()
        } else if count >= 2 && PetKind::MEADOW.contains(&self.selected_kind) {
            PetKind::MEADOW.to_vec()
        } else if count >= 2 && PetKind::CYBERPUNK.contains(&self.selected_kind) {
            PetKind::CYBERPUNK.to_vec()
        } else if count >= 2 && PetKind::SPACE.contains(&self.selected_kind) {
            PetKind::SPACE.to_vec()
        } else if count >= 2 && PetKind::SNOW.contains(&self.selected_kind) {
            PetKind::SNOW.to_vec()
        } else if count >= 2 && PetKind::BEACH.contains(&self.selected_kind) {
            PetKind::BEACH.to_vec()
        } else {
            return vec![self.selected_kind; count];
        };

        // Finish a partial set before repeating a species when the flock grows.
        let mut kinds = Vec::with_capacity(count);
        if resizing && self.selected_kind == PetKind::Bird {
            kinds.extend(self.pets.iter().take(count).map(|pet| pet.bird.pet_kind));
        }
        while kinds.len() < count {
            self.flock_rng.shuffle(&mut group);
            let partial = kinds.len() % group.len();
            let used = &kinds[kinds.len() - partial..];
            group.sort_by_key(|kind| used.contains(kind));
            kinds.extend(group.iter().copied().take((group.len() - partial).min(count - kinds.len())));
        }
        kinds
    }

    fn palette_count(&self) -> usize {
        PALETTES.len()
    }

    fn flock_palettes(&mut self, count: usize) -> Vec<usize> {
        if !self.mix_species && self.selected_kind == PetKind::Fish {
            let mut species: Vec<_> = (0..render::FISH_COUNT).collect();
            self.flock_rng.shuffle(&mut species);
            species.truncate(count);
            return species;
        }
        if self.mix_species {
            return (0..count).map(|i| (self.palette_idx + i) % PALETTES.len()).collect();
        }
        if !matches!(self.selected_kind, PetKind::Bird) || count < 2 {
            return vec![self.palette_idx; count];
        }

        let mut palettes = Vec::with_capacity(count);
        let mut group: Vec<_> = (0..self.palette_count()).collect();
        while palettes.len() < count {
            self.flock_rng.shuffle(&mut group);
            palettes.extend(group.iter().copied().take(count - palettes.len()));
        }
        palettes
    }

    fn active_monitor_work_areas(&self) -> Vec<RECT> {
        let mut areas: Vec<RECT> = monitor_bounds().into_iter()
            .filter(|area| !self.rdp_areas.contains(area))
            .filter_map(|bounds| {
                let work = work_area_at(bounds.left + bounds.width() / 2, bounds.top + bounds.height() / 2);
                (work.width() >= 180 && work.height() >= 160).then_some(work)
            })
            .collect();
        if areas.is_empty() {
            areas.push(win32::get_work_area());
        }
        areas
    }

    fn monitor_index_for_pet(areas: &[RECT], pet: &PetWindow) -> usize {
        let x = pet.bird.x.round() as i32;
        let y = pet.bird.y.round() as i32;
        let work = work_area_at(x, y);
        areas.iter().position(|&a| a == work).unwrap_or_else(|| {
            areas.iter().enumerate().min_by_key(|(_, a)| {
                let cx = a.left + a.width() / 2;
                let cy = a.top + a.height() / 2;
                (x - cx).abs() + (y - cy).abs()
            }).map_or(0, |(i, _)| i)
        })
    }

    fn pick_spawn_work_area(&self) -> RECT {
        let areas = self.active_monitor_work_areas();
        let mut counts = vec![0usize; areas.len()];
        for p in &self.pets {
            counts[Self::monitor_index_for_pet(&areas, p)] += 1;
        }
        let best = counts.iter().enumerate().min_by_key(|&(_, &c)| c).map_or(0, |(i, _)| i);
        areas[best]
    }

    fn distribute_across_monitors(&mut self) {
        let areas = self.active_monitor_work_areas();
        if areas.len() < 2 || self.pets.len() < 2 {
            return;
        }
        let mut pet_mon: Vec<usize> = self.pets.iter().map(|p| Self::monitor_index_for_pet(&areas, p)).collect();
        let mut counts = vec![0usize; areas.len()];
        for &m in &pet_mon {
            counts[m] += 1;
        }
        loop {
            let Some(empty) = counts.iter().position(|&c| c == 0) else { break };
            let Some((donor, &max_c)) = counts.iter().enumerate().max_by_key(|&(_, &c)| c) else { break };
            if max_c < 2 {
                break;
            }
            let Some(pet_idx) = self.pets.iter().enumerate()
                .position(|(i, p)| pet_mon[i] == donor && !p.dragging)
            else {
                break;
            };
            self.pets[pet_idx].bird.relocate_to_work_area(areas[empty]);
            self.pets[pet_idx].present(&self.rdp_areas);
            pet_mon[pet_idx] = empty;
            counts[donor] -= 1;
            counts[empty] += 1;
        }
    }

    fn spawn_one(&mut self, kind: PetKind, pal: usize) -> Option<PetWindow> {
        self.spawn_counter += 1;
        let work = self.pick_spawn_work_area();
        let mut bird = Bird::new_in_work_area(self.spawn_counter, kind, false, pal, work);
        bird.border_only = self.border_only;
        bird.paused = self.paused;
        bird.set_edge_style(self.edge_style);
        let (wx, wy) = bird.window_top_left();

        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                self.pet_class.as_ptr(),
                self.title_w.as_ptr(),
                WS_POPUP,
                wx,
                wy,
                CANVAS_SIZE,
                CANVAS_SIZE,
                null_mut(),
                null_mut(),
                self.hinst,
                null_mut(),
            );
            if hwnd.is_null() {
                return None;
            }

            let food_hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE,
                self.food_class.as_ptr(),
                self.title_w.as_ptr(),
                WS_POPUP,
                0,
                0,
                FOOD_SIZE,
                FOOD_SIZE,
                null_mut(),
                null_mut(),
                self.hinst,
                null_mut(),
            );

            let mut pw = PetWindow {
                hwnd,
                bird,
                surface: LayeredSurface::new(CANVAS_SIZE, CANVAS_SIZE),
                food_hwnd,
                food_surface: LayeredSurface::new(FOOD_SIZE, FOOD_SIZE),
                edge_swing_surface: None,
                food_visible: false,
                mouse_down: false,
                dragging: false,
                down_pt: POINT::default(),
            };
            pw.present(&self.rdp_areas);
            Some(pw)
        }
    }

    fn set_pet_count(&mut self, target: usize) {
        let target = target.clamp(1, render::FISH_COUNT);
        let kinds = self.flock_kinds(target, true);
        let mut palettes = self.flock_palettes(target);
        if !self.mix_species && self.selected_kind == PetKind::Fish {
            // Keep existing fish when resizing and fill open slots without duplicates.
            let mut used = vec![false; render::FISH_COUNT];
            for pet in self.pets.iter().take(target) {
                used[pet.bird.palette_idx] = true;
            }
            palettes = (0..render::FISH_COUNT).filter(|&i| !used[i]).collect();
            self.flock_rng.shuffle(&mut palettes);
            palettes.splice(..0, self.pets.iter().map(|p| p.bird.palette_idx));
        }
        while self.pets.len() > target {
            if let Some(p) = self.pets.pop() {
                p.destroy_windows();
            }
        }
        while self.pets.len() < target {
            let idx = self.pets.len();
            if let Some(pw) = self.spawn_one(kinds[idx], palettes[idx]) {
                self.pets.push(pw);
            } else {
                break;
            }
        }
        if !self.mix_species
            && (PetKind::FARM.contains(&self.selected_kind)
                || PetKind::GRAVEYARD.contains(&self.selected_kind)
                || PetKind::MEADOW.contains(&self.selected_kind)
                || PetKind::CYBERPUNK.contains(&self.selected_kind)
                || PetKind::SPACE.contains(&self.selected_kind)
                || PetKind::SNOW.contains(&self.selected_kind)
                || PetKind::BEACH.contains(&self.selected_kind))
        {
            let single = self.pets.len() == 1;
            for (pet, kind) in self.pets.iter_mut().zip(kinds) {
                let kind = if single { self.selected_kind } else { kind };
                if pet.bird.pet_kind != kind {
                    pet.bird.set_pet_kind(kind);
                    pet.present(&self.rdp_areas);
                }
            }
        }
        if !self.mix_species && self.selected_kind == PetKind::Bird && self.pets.len() == 1 {
            self.palette_idx = self.pets[0].bird.palette_idx;
        }
        self.distribute_across_monitors();
    }

    fn apply_species(&mut self) {
        let kinds = self.flock_kinds(self.pets.len(), false);
        let palettes = self.flock_palettes(self.pets.len());
        for ((p, kind), palette) in self.pets.iter_mut().zip(kinds).zip(palettes) {
            p.bird.set_pet_kind(kind);
            p.bird.palette_idx = palette;
            p.present(&self.rdp_areas);
        }
        self.distribute_across_monitors();
    }

    fn reroll_group(&mut self) {
        let count = self.pets.len();
        if count == 0 {
            return;
        }
        if self.mix_species {
            let mut pool: Vec<PetKind> = PET_KINDS
                .iter()
                .copied()
                .collect();
            let mut kinds = Vec::with_capacity(count);
            while kinds.len() < count {
                self.flock_rng.shuffle(&mut pool);
                kinds.extend(pool.iter().copied().take(count - kinds.len()));
            }
            for (pet, kind) in self.pets.iter_mut().zip(kinds) {
                let pal = self.flock_rng.usize_below(PALETTES.len());
                pet.bird.set_pet_kind(kind);
                pet.bird.palette_idx = pal;
                pet.present(&self.rdp_areas);
            }
            return;
        }
        if self.selected_kind == PetKind::Fish {
            let mut species: Vec<usize> = (0..render::FISH_COUNT).collect();
            self.flock_rng.shuffle(&mut species);
            if count == 1 && species.len() > 1 && species[0] == self.pets[0].bird.palette_idx {
                species.swap(0, 1);
            }
            for (pet, pal) in self.pets.iter_mut().zip(species) {
                pet.bird.palette_idx = pal;
                pet.present(&self.rdp_areas);
            }
            return;
        }
        let mut group = if self.selected_kind == PetKind::Bird {
            PetKind::FOREST.to_vec()
        } else if PetKind::FARM.contains(&self.selected_kind) {
            PetKind::FARM.to_vec()
        } else if PetKind::GRAVEYARD.contains(&self.selected_kind) {
            PetKind::GRAVEYARD.to_vec()
        } else if PetKind::MEADOW.contains(&self.selected_kind) {
            PetKind::MEADOW.to_vec()
        } else if PetKind::CYBERPUNK.contains(&self.selected_kind) {
            PetKind::CYBERPUNK.to_vec()
        } else if PetKind::SPACE.contains(&self.selected_kind) {
            PetKind::SPACE.to_vec()
        } else if PetKind::SNOW.contains(&self.selected_kind) {
            PetKind::SNOW.to_vec()
        } else if PetKind::BEACH.contains(&self.selected_kind) {
            PetKind::BEACH.to_vec()
        } else {
            vec![self.selected_kind]
        };

        let mut kinds = Vec::with_capacity(count);
        while kinds.len() < count {
            self.flock_rng.shuffle(&mut group);
            if count == 1 && group.len() > 1 && group[0] == self.pets[0].bird.pet_kind {
                group.swap(0, 1);
            }
            kinds.extend(group.iter().copied().take(count - kinds.len()));
        }
        let pal_count = self.palette_count().max(4);
        for (pet, kind) in self.pets.iter_mut().zip(kinds) {
            let pal = self.flock_rng.usize_below(pal_count);
            pet.bird.set_pet_kind(kind);
            pet.bird.palette_idx = pal;
            pet.present(&self.rdp_areas);
        }
    }

    fn start_pet_interactions(&mut self) {
        for i in 1..self.pets.len() {
            let (earlier, rest) = self.pets.split_at_mut(i);
            let pet = &mut rest[0];
            if matches!(pet.bird.pet_kind, PetKind::Goat | PetKind::Monkey | PetKind::Dog | PetKind::Panda) {
                for other in earlier {
                    if pet.bird.try_start_bone_tug(pet.hwnd, &mut other.bird, other.hwnd)
                        || pet.bird.try_start_carry(pet.hwnd, &mut other.bird, other.hwnd)
                        || pet.bird.try_start_spar(pet.hwnd, &mut other.bird, other.hwnd)
                    {
                        break;
                    }
                }
            }
        }
    }
}

thread_local! {
    static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

fn open_menu(host_hwnd: HWND) {
    let (edge_enabled, show_edge_action) = APP.with(|cell| {
        cell.borrow().as_ref().map_or((false, false), |app| {
            let enabled = app.edge_enabled && app.edge_style != edge::Style::Off;
            (app.edge_enabled,
                enabled && app.pets.iter().any(|pet| edge::can_use(pet.bird.pet_kind)))
        })
    });
    let (paused, border_only, pet_idx, pet_count, mix_species, auto_reroll, show_color, show_cycle, show_monkey_cycle, color_name) =
        APP.with(|cell| {
            cell.borrow()
                .as_ref()
                .map(|a| {
                    (
                        a.paused,
                        a.border_only,
                        a.selected_kind.index(),
                        a.pets.len(),
                        a.mix_species,
                        a.auto_reroll,
                        !a.mix_species && a.pets.iter().any(|p| matches!(p.bird.pet_kind, PetKind::Bird)),
                        a.pets.iter().any(|pet| matches!(pet.bird.pet_kind, PetKind::Monkey | PetKind::Panda)),
                        a.pets.iter().any(|pet| pet.bird.pet_kind == PetKind::Monkey),
                            PALETTES[a.palette_idx % PALETTES.len()].name,
                    )
                })
                .unwrap_or((false, true, 0, 1, false, true, true, false, false, ""))
        });

    let cmd = show_context_menu(
        host_hwnd,
        &MenuState {
            edge_enabled,
            show_edge_action,
            paused,
            border_only,
            pet_idx,
            pet_names: PET_NAMES,
            pet_count,
            mix_species,
            auto_reroll,
            show_color,
            show_cycle,
            show_monkey_cycle,
            color_name,
        },
    );

    if cmd == CMD_EDGE_BASE || cmd == CMD_EDGE_BASE + 1 {
        let enabled = cmd == CMD_EDGE_BASE + 1;
        APP.with(|cell| {
            if let Some(app) = cell.borrow_mut().as_mut() {
                app.edge_enabled = enabled;
                app.edge_style = if enabled { edge::Style::for_pet(app.selected_kind) } else { edge::Style::Off };
                app.edge_layout = None;
                for pet in &mut app.pets {
                    pet.bird.set_edge_style(app.edge_style);
                }
                app.save_settings();
            }
        });
        return;
    }

    if cmd >= CMD_PET_BASE && cmd < CMD_PET_BASE + PET_NAMES.len() as u32 {
        let kind = PetKind::from_index((cmd - CMD_PET_BASE) as usize);
        let kind = match kind {
            k if PetKind::FARM.contains(&k) => PetKind::Chicken,
            k if PetKind::GRAVEYARD.contains(&k) => PetKind::Skeleton,
            k if PetKind::MEADOW.contains(&k) => PetKind::Horse,
            k if PetKind::CYBERPUNK.contains(&k) => PetKind::Dragon,
            k if PetKind::SPACE.contains(&k) => PetKind::Spaceship,
            k if PetKind::SNOW.contains(&k) => PetKind::Penguin,
            k if PetKind::BEACH.contains(&k) => PetKind::Crab,
            _ => kind,
        };
        APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.selected_kind = kind;
                app.mix_species = false;
                let new_style = if app.edge_enabled { edge::Style::for_pet(kind) } else { edge::Style::Off };
                if app.edge_style != new_style {
                    app.edge_style = new_style;
                    app.edge_layout = None;
                    for pet in &mut app.pets { pet.bird.set_edge_style(app.edge_style); }
                }
                app.apply_species();
                app.next_auto_reroll_at = unsafe { GetTickCount64() }.saturating_add(AUTO_REROLL_INTERVAL_MS);
                app.save_settings();
            }
        });
        return;
    }

    match cmd {
        CMD_EDGE_ACTION => APP.with(|cell| {
            if let Some(app) = cell.borrow_mut().as_mut() {
                app.paused = false;
                for pet in &mut app.pets {
                    pet.bird.paused = false;
                    let work = edge::work_area(pet.bird.x.round() as i32, pet.bird.y.round() as i32);
                    pet.bird.start_screen_edge(work, true);
                }
            }
        }),
        CMD_COUNT_1 | CMD_COUNT_2 | CMD_COUNT_3 | CMD_COUNT_4 | CMD_COUNT_5 | CMD_COUNT_8 | CMD_COUNT_12 | CMD_COUNT_15 => {
            let n = match cmd {
                CMD_COUNT_1 => 1,
                CMD_COUNT_2 => 2,
                CMD_COUNT_3 => 3,
                CMD_COUNT_4 => 4,
                CMD_COUNT_5 => 5,
                CMD_COUNT_12 => 12,
                CMD_COUNT_15 => 15,
                _ => 8,
            };
            APP.with(|c| {
                if let Some(app) = c.borrow_mut().as_mut() {
                    app.set_pet_count(n);
                    app.save_settings();
                }
            });
        }
        CMD_MIX_SPECIES => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.mix_species = !app.mix_species;
                app.apply_species();
                app.next_auto_reroll_at = unsafe { GetTickCount64() }.saturating_add(AUTO_REROLL_INTERVAL_MS);
                app.save_settings();
            }
        }),
        CMD_REROLL_GROUP => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.reroll_group();
                app.next_auto_reroll_at = unsafe { GetTickCount64() }.saturating_add(AUTO_REROLL_INTERVAL_MS);
            }
        }),
        CMD_AUTO_REROLL => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.auto_reroll = !app.auto_reroll;
                app.next_auto_reroll_at = unsafe { GetTickCount64() }.saturating_add(AUTO_REROLL_INTERVAL_MS);
                app.save_settings();
            }
        }),
        CMD_MODE_PERCH => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.paused = false;
                app.border_only = false;
                for p in &mut app.pets {
                    p.bird.paused = false;
                    p.bird.set_border_only(false);
                }
                app.save_settings();
            }
        }),
        CMD_MODE_FLY => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.paused = false;
                app.border_only = true;
                for p in &mut app.pets {
                    p.bird.paused = false;
                    p.bird.set_border_only(true);
                }
                app.distribute_across_monitors();
                app.save_settings();
            }
        }),
        CMD_CYCLE_MONKEY | CMD_TRICYCLE_MONKEY => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.paused = false;
                for pet in &mut app.pets {
                    pet.bird.paused = false;
                    let tricycle = cmd == CMD_TRICYCLE_MONKEY;
                    let kind = pet.bird.pet_kind;
                    if kind == PetKind::Monkey || (kind == PetKind::Panda && !tricycle) {
                        pet.bird.start_cycling(tricycle);
                        pet.present(&app.rdp_areas);
                    }
                }
            }
        }),
        CMD_CYCLE_COLOR => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                if app.pets.len() <= 1 {
                    app.palette_idx = (app.palette_idx + 1) % app.palette_count();
                }
                let palettes = app.flock_palettes(app.pets.len());
                for (p, palette) in app.pets.iter_mut().zip(palettes) {
                    p.bird.change_color(palette);
                    p.present(&app.rdp_areas);
                }
            }
        }),
        CMD_PAUSE => APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.paused = !app.paused;
                let paused = app.paused;
                for p in &mut app.pets {
                    p.bird.paused = paused;
                }
            }
        }),
        CMD_EXIT => unsafe {
            DestroyWindow(host_hwnd);
        },
        _ => {}
    }
}

unsafe extern "system" fn host_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TIMER if wparam == TIMER_ID => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    let now = GetTickCount64();
                    let dt = ((now.saturating_sub(app.last_tick)) as f32 / 1000.0).clamp(0.005, 0.06);
                    app.last_tick = now;

                    app.topmost_counter = app.topmost_counter.wrapping_add(1);
                    let mut visibility_changed = false;
                    if app.topmost_counter % 6 == 0 {
                        let rdp = fullscreen_rdp_areas();
                        let maximized = maximized_window_areas();
                        let fullscreen = fullscreen_window_areas();
                        visibility_changed = app.rdp_areas != rdp
                            || app.maximized_areas != maximized
                            || app.fullscreen_areas != fullscreen;
                        app.rdp_areas = rdp;
                        app.maximized_areas = maximized;
                        app.fullscreen_areas = fullscreen;
                    }
                    let edges_changed = (visibility_changed || app.edge_layout.is_none() || app.topmost_counter % 6 == 0)
                        && app.refresh_edges();
                    if app.update_decorations(now) {
                        app.redraw_edge_decorations();
                    }
                    if app.edge_style.uses_window_strips() && !app.paused && app.topmost_counter % 2 == 0 {
                        let time = (now as f32) * 0.001;
                        let style = app.edge_style;
                        for strip in &mut app.edge_windows {
                            strip.present_bubbles(time, style);
                        }
                    }
                    app.update_vine_insects(now);
                    let periodic_topmost = app.topmost_counter % 60 == 0;
                    if app.auto_reroll
                        && !app.paused
                        && now >= app.next_auto_reroll_at
                        && !app.pets.iter().any(|p| p.dragging)
                    {
                        app.reroll_group();
                        app.next_auto_reroll_at = now.saturating_add(AUTO_REROLL_INTERVAL_MS);
                    }
                    if periodic_topmost && !app.paused {
                        app.start_pet_interactions();
                    }

                    let mut claims: Vec<_> = app.pets.iter().map(|p| p.bird.perch_claim(p.hwnd)).collect();
                    for (i, p) in app.pets.iter_mut().enumerate() {
                        claims[i] = None;
                        p.bird.forest_scene = !app.mix_species && app.selected_kind == PetKind::Bird;
                        p.bird.tick(dt, p.hwnd, &claims);
                        claims[i] = p.bird.perch_claim(p.hwnd);
                        p.present(&app.rdp_areas);
                    }
                    if app.decoration_drag.is_some() {
                        app.move_dragged_decoration();
                        if GetAsyncKeyState(VK_LBUTTON) >= 0 {
                            app.release_dragged_decoration(now);
                        }
                    }
                    app.maybe_clean_decoration(now);
                    if edges_changed || periodic_topmost {
                        for p in &app.pets {
                            SetWindowPos(
                                p.hwnd,
                                HWND_TOPMOST,
                                0,
                                0,
                                0,
                                0,
                                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                            );
                        }
                    }
                }
            });
            0
        }

        WM_TRAYICON => {
            let ev = (lparam as u32) & 0xFFFF;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                open_menu(hwnd);
            }
            0
        }

        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            APP.with(|cell| {
                if let Some(mut app) = cell.borrow_mut().take() {
                    app.clear_edges();
                    app.clear_vine_insects();
                    for drop in &mut app.decorations {
                        drop.close_window();
                    }
                    for p in &app.pets {
                        p.destroy_windows();
                    }
                }
            });
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn decoration_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if !matches!(msg, WM_LBUTTONDOWN | WM_LBUTTONUP) {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    APP.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else { return };
        let Some(app) = state.as_mut() else { return };
        match msg {
            WM_LBUTTONDOWN => {
                if let Some(drop) = app.decorations.iter().find(|item| {
                    item.landed && item.window.as_ref().is_some_and(|(window, _)| *window == hwnd)
                }) {
                    let mut cursor = POINT::default();
                    if unsafe { GetCursorPos(&mut cursor) } != 0 {
                        app.decoration_drag = Some(DecorationDrag { hwnd, cursor, position: drop.position, moved: false });
                    }
                }
            }
            WM_LBUTTONUP => {
                if app.decoration_drag.as_ref().is_some_and(|drag| drag.hwnd == hwnd) {
                    app.move_dragged_decoration();
                    app.release_dragged_decoration(unsafe { GetTickCount64() });
                }
            }
            _ => {}
        }
    });
    0
}

unsafe extern "system" fn pet_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetCapture(hwnd);
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if let Some(p) = app.pets.iter_mut().find(|p| p.hwnd == hwnd) {
                        p.mouse_down = true;
                        p.dragging = false;
                        p.down_pt = pt;
                    }
                }
            });
            0
        }

        WM_MOUSEMOVE => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if let Some(p) = app.pets.iter_mut().find(|p| p.hwnd == hwnd) {
                        if p.mouse_down {
                            let mut pt = POINT::default();
                            GetCursorPos(&mut pt);
                            if !p.dragging {
                                let dx = (pt.x - p.down_pt.x).abs();
                                let dy = (pt.y - p.down_pt.y).abs();
                                if dx + dy > 5 {
                                    p.dragging = true;
                                    p.bird.start_drag(p.down_pt.x, p.down_pt.y);
                                }
                            }
                            if p.dragging {
                                p.bird.update_drag(pt.x, pt.y);
                                p.present(&app.rdp_areas);
                            }
                        }
                    }
                }
            });
            0
        }

        WM_LBUTTONUP => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    let claims: Vec<_> = app.pets.iter().map(|p| p.bird.perch_claim(p.hwnd)).collect();
                    if let Some(p) = app.pets.iter_mut().find(|p| p.hwnd == hwnd) {
                        if p.mouse_down {
                            p.mouse_down = false;
                            ReleaseCapture();
                            if p.dragging {
                                p.dragging = false;
                                let mut cursor = POINT::default();
                                if GetCursorPos(&mut cursor) != 0 { p.bird.update_drag(cursor.x, cursor.y); }
                                p.bird.end_drag(p.hwnd, &claims);
                            } else {
                                p.bird.poke();
                            }
                            p.present(&app.rdp_areas);
                        }
                    }
                }
            });
            0
        }

        WM_LBUTTONDBLCLK => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if let Some(p) = app.pets.iter_mut().find(|p| p.hwnd == hwnd) {
                        p.bird.activate_perch_trick(hwnd);
                        p.present(&app.rdp_areas);
                    }
                }
            });
            0
        }

        WM_RBUTTONUP => {
            APP.with(|cell| {
                if let Some(app) = cell.borrow_mut().as_mut() {
                    if let Some(p) = app.pets.iter_mut().find(|p| p.hwnd == hwnd) {
                        p.bird.paused = false;
                        p.bird.drop_food(p.hwnd);
                        p.present(&app.rdp_areas);
                    }
                }
            });
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    enable_dpi_awareness();

    unsafe {
        let hinst = GetModuleHandleW(null());
        let host_class = to_wide("BirdPetHostWindowClass");
        let pet_class = to_wide("BirdPetRustWindowClass");
        let food_class = to_wide("BirdPetFoodWindowClass");
        let decoration_class = to_wide("BirdPetDecorationWindowClass");
        let title_w = to_wide("Desktop Pet");

        let host_wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as UINT,
            style: 0,
            lpfnWndProc: Some(host_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: host_class.as_ptr(),
            hIconSm: null_mut(),
        };
        if RegisterClassExW(&host_wc) == 0 {
            return;
        }

        let pet_wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as UINT,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(pet_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: pet_class.as_ptr(),
            hIconSm: null_mut(),
        };
        if RegisterClassExW(&pet_wc) == 0 {
            return;
        }

        let food_wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as UINT,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(DefWindowProcW),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: food_class.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&food_wc);
        let decoration_wc = WNDCLASSEXW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(decoration_wnd_proc),
            hCursor: LoadCursorW(null_mut(), 32512 as *const u16),
            lpszClassName: decoration_class.as_ptr(),
            ..food_wc
        };
        if RegisterClassExW(&decoration_wc) == 0 {
            return;
        }

        let host_hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            host_class.as_ptr(),
            title_w.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        if host_hwnd.is_null() {
            return;
        }

        let icon_pixels = render_tray_icon();
        let hicon = create_argb_icon(32, &icon_pixels);
        let tray = TrayIcon::add(host_hwnd, hicon, "Desktop Pet (Click để chọn nhân vật & số lượng)");

        let settings_path = Settings::path();
        let settings = settings_path.as_deref().map(Settings::load).unwrap_or_default();
        set_top_clearance_px(settings.top_clearance_px);
        let now = GetTickCount64();
        let mut state = AppState {
            hinst,
            pet_class,
            food_class,
            title_w,
            pets: Vec::new(),
            _tray: tray,
            settings_path,
            edge_enabled: settings.edge_style != edge::Style::Off,
            edge_style: settings.edge_style,
            edge_layout: None,
            edge_windows: Vec::new(),
            decorations: Vec::new(),
            decoration_class,
            decoration_drag: None,
            next_cleanup_at: 0,
            next_decoration_at: 0,
            decoration_rng: Rng::new_with_salt(741),
            vine_insects: Vec::new(),
            insect_rng: Rng::new_with_salt(742),
            rdp_areas: fullscreen_rdp_areas(),
            maximized_areas: maximized_window_areas(),
            fullscreen_areas: fullscreen_window_areas(),
            selected_kind: settings.kind,
            border_only: settings.border_only,
            paused: false,
            mix_species: settings.mix_species,
            auto_reroll: settings.auto_reroll,
            next_auto_reroll_at: now.saturating_add(AUTO_REROLL_INTERVAL_MS),
            palette_idx: 0,
            spawn_counter: 0,
            flock_rng: Rng::new_with_salt(0),
            last_tick: now,
            topmost_counter: 0,
        };
        state.set_pet_count(settings.count);

        APP.with(|cell| {
            *cell.borrow_mut() = Some(state);
        });

        SetTimer(host_hwnd, TIMER_ID, FRAME_MS, null_mut());

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        APP.with(|cell| {
            *cell.borrow_mut() = None;
        });
    }
}
