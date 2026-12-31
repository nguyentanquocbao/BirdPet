use std::cell::RefCell;

use crate::win32::{work_area_at, RECT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FishSeam {
    pub work: RECT,
    pub rect: RECT,
    pub horizontal: bool,
}

thread_local! {
    static LINKS: RefCell<Vec<RECT>> = const { RefCell::new(Vec::new()) };
    static AREAS: RefCell<Vec<(RECT, RECT)>> = const { RefCell::new(Vec::new()) };
    static FISH_SEAMS: RefCell<Vec<FishSeam>> = const { RefCell::new(Vec::new()) };
}

pub fn set_fish_seams(seams: Vec<FishSeam>) {
    FISH_SEAMS.with(|current| *current.borrow_mut() = seams);
}

pub fn fish_seams_in(work: RECT) -> Vec<FishSeam> {
    FISH_SEAMS.with(|seams| {
        seams.borrow().iter().copied().filter(|s| s.work == work).collect()
    })
}

pub fn set_areas(areas: Vec<(RECT, RECT)>) {
    AREAS.with(|current| *current.borrow_mut() = areas);
}

pub fn work_area(x: i32, y: i32) -> RECT {
    active_work_area(x, y).unwrap_or_else(|| work_area_at(x, y))
}

pub fn active_work_area(x: i32, y: i32) -> Option<RECT> {
    AREAS.with(|areas| {
        areas.borrow().iter().find(|(bounds, _)| {
            (bounds.left..bounds.right).contains(&x) && (bounds.top..bounds.bottom).contains(&y)
        }).map(|(_, work)| *work)
    })
}

pub fn has_work_area(work: RECT) -> bool {
    AREAS.with(|areas| areas.borrow().iter().any(|&(_, area)| area == work))
}

pub const WIDTH: i32 = 56;
pub const SWING_WIDTH: i32 = 64;
pub const SWING_HEIGHT: i32 = 100;
pub const SWING_ANCHOR: (f32, f32) = (36.0, 19.0);
pub const TOP_INSET: i32 = 3;
pub const BRANCH_TIP: f32 = 49.0;
const BRANCH_PERCH: f32 = 35.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Branch {
    pub x: i32,
    pub y: i32,
    right: bool,
}

impl Branch {
    pub fn faces_inward(self) -> bool {
        !self.right
    }
}

pub fn branch_rows(height: i32) -> impl Iterator<Item = i32> {
    [30, 53, 76].into_iter().map(move |percent| height * percent / 100)
        .filter(move |&row| row >= 88 && row <= height - 45)
}

pub fn branches_in(work: RECT) -> impl Iterator<Item = Branch> {
    branch_rows(work.height()).flat_map(move |row| {
        [false, true].into_iter().map(move |right| Branch {
            x: screen_x(work, right, BRANCH_PERCH) as i32,
            y: work.top + row,
            right,
        })
    })
}

pub const LINK_HEIGHT: i32 = 21;
const MAX_GAP: i32 = 30;

// Merge the vertical projections of all windows intersecting this monitor.
pub fn open_links(work: RECT, windows: &[RECT]) -> Vec<RECT> {
    let mut spans: Vec<_> = windows.iter()
        .filter(|w| w.left < work.right && w.right > work.left && w.bottom > work.top && w.top < work.bottom)
        .map(|w| (w.top, w.bottom)).collect();
    spans.sort_unstable();
    let mut start = work.top;
    let mut links = Vec::new();
    for (end, bottom) in spans.into_iter().chain([(work.bottom, work.bottom)]) {
        if (25..=MAX_GAP).contains(&(end - start)) && start + 2 >= work.top + WIDTH + 6 {
            let top = if end == work.bottom { end - LINK_HEIGHT } else { start + (end - start - LINK_HEIGHT) / 2 };
            links.push(RECT { left: work.left + TOP_INSET, right: work.right - TOP_INSET, top, bottom: top + LINK_HEIGHT });
        }
        start = start.max(bottom);
    }
    links
}

// Only interior gaps bounded by windows on both sides can grow a tree.
pub fn open_trees(work: RECT, windows: &[RECT]) -> Vec<RECT> {
    let mut spans: Vec<_> = windows.iter()
        .filter(|w| w.left < work.right && w.right > work.left && w.bottom > work.top && w.top < work.bottom)
        .map(|w| (w.left, w.right)).collect();
    spans.sort_unstable();
    let mut trees = Vec::new();
    let Some(&(_, mut end)) = spans.first() else { return trees };
    for &(left, right) in spans.iter().skip(1) {
        let start = (end + 2).max(work.left + WIDTH);
        let stop = (left - 2).min(work.right - WIDTH);
        if (20..=MAX_GAP).contains(&(left - end)) && stop - start >= 16 {
            trees.push(RECT { left: start, right: stop, top: work.top, bottom: work.bottom });
        }
        end = end.max(right);
    }
    trees
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeaweedKind {
    /// Top edge of a window: `flush = true` when the window touches the top of the monitor,
    /// `flush = false` when open space sits above the window's top edge.
    WindowTop { flush: bool },
    /// Vertical divider between two side-by-side windows.
    VerticalSeam,
    /// Horizontal divider between two vertically stacked windows, sized to the gap height.
    HorizontalSeam,
    /// Distances from the junction center to the visible strips, zero for an absent arm.
    Junction { up: i32, down: i32, left: i32, right: i32 },
    /// Clinging tufts along a window's vertical edge near the left/right screen edge,
    /// alternating with the upright half-clumps on the monitor border.
    SideWindow { flip_x: bool },
}

pub fn add_seam_junctions(strips: &mut Vec<(SeaweedKind, RECT)>) {
    use SeaweedKind::*;
    // The seam builder insets each end by 4px and clamps strip thickness to 12..48.
    let meets = |distance: i32, thickness: i32| match thickness {
        12 => (2..=11).contains(&distance),
        48 => (28..=37).contains(&distance),
        _ => (4..=5).contains(&(distance - thickness / 2)),
    };
    let mut knots = std::collections::BTreeMap::new();
    for &(kind, v) in strips.iter() {
        if kind != VerticalSeam { continue; }
        let x = v.left + v.width() / 2;
        for &(kind, h) in strips.iter() {
            if kind != HorizontalSeam { continue; }
            let y = h.top + h.height() / 2;
            let left = meets(x - h.right, v.width());
            let right = meets(h.left - x, v.width());
            let up = meets(y - v.bottom, h.height());
            let down = meets(v.top - y, h.height());
            if !(left || right) || !(up || down) { continue; }
            let arms = knots.entry((x, y)).or_insert((0, 0, 0, 0));
            if up { arms.0 = y - v.bottom; }
            if down { arms.1 = v.top - y; }
            if left { arms.2 = x - h.right; }
            if right { arms.3 = h.left - x; }
        }
    }
    for ((x, y), (up, down, left, right)) in knots {
        if !(up > 0 && down > 0 || left > 0 && right > 0) { continue; }
        let rx = left.max(right) + 4;
        let ry = up.max(down) + 4;
        strips.push((Junction { up, down, left, right }, RECT {
            left: x - rx, right: x + rx, top: y - ry, bottom: y + ry,
        }));
    }
}

fn subtract_intervals(start: i32, end: i32, mut hidden: Vec<(i32, i32)>, min_len: i32) -> Vec<(i32, i32)> {
    hidden.sort_unstable();
    let mut visible = Vec::new();
    let mut cursor = start;
    for (h_start, h_end) in hidden.into_iter().chain([(end, end)]) {
        if h_start - cursor >= min_len {
            visible.push((cursor, h_start));
        }
        cursor = cursor.max(h_end);
    }
    visible
}

// Windows arrive front to back. Only a window above either neighbour can hide its seam or edge.
pub fn seaweed_strips(work: RECT, windows: &[RECT]) -> Vec<(SeaweedKind, RECT)> {
    let mut strips = Vec::new();
    let mut push_unique = |kind: SeaweedKind, rect: RECT| {
        if !strips.contains(&(kind, rect)) {
            strips.push((kind, rect));
        }
    };

    // 1. Vertical and horizontal seams between pairs of windows.
    let mut horiz_seams: Vec<RECT> = Vec::new();
    for (i, a) in windows.iter().enumerate() {
        if a.width() < 100 || a.height() < 100 { continue; }
        for (j, b) in windows[..i].iter().enumerate() {
            if b.width() < 100 || b.height() < 100 { continue; }

            // Vertical seam between side-by-side windows.
            let (left, right) = if a.left < b.left { (a, b) } else { (b, a) };
            let h_gap = right.left - left.right;
            if (-4..=64).contains(&h_gap) {
                let mid = left.right + h_gap / 2;
                let top = work.top.max(a.top).max(b.top) + 4;
                let bottom = work.bottom.min(a.bottom).min(b.bottom) - 4;
                if mid >= work.left + WIDTH && mid <= work.right - WIDTH && bottom - top >= 90 {
                    let width = h_gap.clamp(12, 48);
                    let x = mid - width / 2;
                    let hidden: Vec<_> = windows[..i].iter().enumerate()
                        .filter(|(k, w)| *k != j && w.intersects_horiz_band(
                            left.right.min(right.left) - 2, right.left.max(left.right) + 2, top, bottom))
                        .map(|(_, w)| (w.top.max(top), w.bottom.min(bottom))).collect();
                    for (s, e) in subtract_intervals(top, bottom, hidden, 90) {
                        push_unique(SeaweedKind::VerticalSeam, RECT { left: x, right: x + width, top: s, bottom: e });
                    }
                }
            }

            // Horizontal seam between vertically stacked windows.
            let (upper, lower) = if a.top < b.top { (a, b) } else { (b, a) };
            let v_gap = lower.top - upper.bottom;
            if (-4..=64).contains(&v_gap) {
                let mid = upper.bottom + v_gap / 2;
                let seg_left = work.left.max(a.left).max(b.left) + 4;
                let seg_right = work.right.min(a.right).min(b.right) - 4;
                if mid >= work.top + 8 && mid <= work.bottom - WIDTH && seg_right - seg_left >= 90 {
                    let height = v_gap.clamp(12, 48);
                    let y = mid - height / 2;
                    let hidden: Vec<_> = windows[..i].iter().enumerate()
                        .filter(|(k, w)| *k != j && w.intersects_horiz_band(
                            seg_left, seg_right, upper.bottom.min(lower.top) - 2, lower.top.max(upper.bottom) + 2))
                        .map(|(_, w)| (w.left.max(seg_left), w.right.min(seg_right))).collect();
                    for (s, e) in subtract_intervals(seg_left, seg_right, hidden, 90) {
                        let rect = RECT { left: s, right: e, top: y, bottom: y + height };
                        horiz_seams.push(rect);
                        push_unique(SeaweedKind::HorizontalSeam, rect);
                    }
                }
            }
        }
    }

    // 2. Top edges of windows (top seaweed only clings to windows, never empty desktop).
    for (i, w) in windows.iter().enumerate() {
        if w.width() < 100 || w.height() < 100 { continue; }
        if w.top < work.top - 8 || w.top > work.bottom - WIDTH { continue; }
        let seg_left = w.left.max(work.left);
        let seg_right = w.right.min(work.right);
        if seg_right - seg_left < 80 { continue; }

        let mut hidden: Vec<_> = windows[..i].iter()
            .filter(|u| u.intersects_horiz_band(seg_left, seg_right, w.top - 10, w.top + 14))
            .map(|u| (u.left.max(seg_left), u.right.min(seg_right))).collect();
        for seam in &horiz_seams {
            if seam.top <= w.top + 12 && seam.bottom >= w.top - 12
                && seam.left < seg_right && seam.right > seg_left
            {
                hidden.push((seam.left.max(seg_left), seam.right.min(seg_right)));
            }
        }
        let flush = w.top <= work.top + 12;
        let (top, bottom) = if flush {
            (work.top, work.top + WIDTH)
        } else {
            let avail = (w.top - work.top).min(WIDTH);
            if avail < 16 { continue; }
            (w.top - avail, w.top)
        };
        for (s, e) in subtract_intervals(seg_left, seg_right, hidden, 80) {
            push_unique(SeaweedKind::WindowTop { flush }, RECT { left: s, right: e, top, bottom });
        }
    }

    // 3. Side edges of windows near the left/right screen borders (alternating with the screen border).
    for (i, w) in windows.iter().enumerate() {
        if w.width() < 100 || w.height() < 100 { continue; }
        let top = w.top.max(work.top + 8);
        let bottom = w.bottom.min(work.bottom - WIDTH);
        if bottom - top < 90 { continue; }

        // Left screen edge
        let left_gap = w.left - work.left;
        if (-4..=64).contains(&left_gap) {
            let edge_x = w.left.max(work.left);
            let (strip_left, strip_right, flip_x) = if left_gap >= 12 {
                let sw = left_gap.clamp(12, 36);
                (edge_x - sw, edge_x, true)
            } else {
                (edge_x, edge_x + 32, false)
            };
            let hidden: Vec<_> = windows[..i].iter()
                .filter(|u| u.intersects_horiz_band(strip_left - 2, strip_right + 2, top, bottom))
                .map(|u| (u.top.max(top), u.bottom.min(bottom))).collect();
            for (s, e) in subtract_intervals(top, bottom, hidden, 90) {
                push_unique(SeaweedKind::SideWindow { flip_x }, RECT { left: strip_left, right: strip_right, top: s, bottom: e });
            }
        }

        // Right screen edge
        let right_gap = work.right - w.right;
        if (-4..=64).contains(&right_gap) {
            let edge_x = w.right.min(work.right);
            let (strip_left, strip_right, flip_x) = if right_gap >= 12 {
                let sw = right_gap.clamp(12, 36);
                (edge_x, edge_x + sw, false)
            } else {
                (edge_x - 32, edge_x, true)
            };
            let hidden: Vec<_> = windows[..i].iter()
                .filter(|u| u.intersects_horiz_band(strip_left - 2, strip_right + 2, top, bottom))
                .map(|u| (u.top.max(top), u.bottom.min(bottom))).collect();
            for (s, e) in subtract_intervals(top, bottom, hidden, 90) {
                push_unique(SeaweedKind::SideWindow { flip_x }, RECT { left: strip_left, right: strip_right, top: s, bottom: e });
            }
        }
    }

    strips
}

pub const CLOUD_BLEED: i32 = 10;
const CLOUD_MAX_GAP: i32 = 140;

/// Window-gap strips for Snow & Beach cloud-bed borders:
/// completely fills every gap between windows (and between windows and monitor edges)
/// and extends slightly (`CLOUD_BLEED`) onto neighboring window edges so billowing cloud
/// puffs can gently overlap the windows like they are resting on a single big cloud.
pub fn cloud_bed_strips(work: RECT, windows: &[RECT]) -> Vec<(SeaweedKind, RECT)> {
    let mut strips = Vec::new();
    let mut push_unique = |kind: SeaweedKind, rect: RECT| {
        if rect.width() > 0 && rect.height() > 0 && !strips.contains(&(kind, rect)) {
            strips.push((kind, rect));
        }
    };

    // 1. Vertical and horizontal seams between pairs of windows (100% gap fill + slight window bleed).
    let mut horiz_seams: Vec<RECT> = Vec::new();
    for (i, a) in windows.iter().enumerate() {
        if a.width() < 80 || a.height() < 80 { continue; }
        for (j, b) in windows[..i].iter().enumerate() {
            if b.width() < 80 || b.height() < 80 { continue; }

            // Vertical seam between side-by-side windows.
            let (left, right) = if a.left < b.left { (a, b) } else { (b, a) };
            let h_gap = right.left - left.right;
            if (-4..=CLOUD_MAX_GAP).contains(&h_gap) {
                let gap_left = left.right.min(right.left);
                let gap_right = right.left.max(left.right);
                let mid = (gap_left + gap_right) / 2;
                let overlap_top = work.top.max(a.top).max(b.top);
                let overlap_bottom = work.bottom.min(a.bottom).min(b.bottom);
                if mid > work.left && mid < work.right && overlap_bottom - overlap_top >= 40 {
                    let strip_left = (gap_left - CLOUD_BLEED).max(work.left);
                    let strip_right = (gap_right + CLOUD_BLEED).min(work.right);
                    let sea_tuck = work.bottom - 12;
                    let top = if overlap_top - work.top <= CLOUD_MAX_GAP {
                        work.top
                    } else if let Some(u_bot) = windows.iter()
                        .filter(|u| {
                            let d = overlap_top - u.bottom;
                            (0..=CLOUD_MAX_GAP).contains(&d)
                                && u.right >= gap_left - 4
                                && u.left <= gap_right + 4
                        })
                        .map(|u| u.bottom)
                        .max()
                    {
                        (u_bot - CLOUD_BLEED).max(work.top)
                    } else {
                        (overlap_top - CLOUD_BLEED).max(work.top)
                    };
                    let bottom = if sea_tuck - overlap_bottom <= CLOUD_MAX_GAP {
                        sea_tuck
                    } else if let Some(u_top) = windows.iter()
                        .filter(|u| {
                            let d = u.top - overlap_bottom;
                            (0..=CLOUD_MAX_GAP).contains(&d)
                                && u.right >= gap_left - 4
                                && u.left <= gap_right + 4
                        })
                        .map(|u| u.top)
                        .min()
                    {
                        (u_top + CLOUD_BLEED).min(sea_tuck)
                    } else {
                        (overlap_bottom + CLOUD_BLEED).min(sea_tuck)
                    };
                    if bottom - top < 40 { continue; }
                    let hidden: Vec<_> = windows[..i].iter().enumerate()
                        .filter(|(k, w)| *k != j && w.intersects_horiz_band(gap_left - 2, gap_right + 2, top, bottom))
                        .map(|(_, w)| (w.top.max(top), w.bottom.min(bottom))).collect();
                    for (s, e) in subtract_intervals(top, bottom, hidden, 40) {
                        push_unique(SeaweedKind::VerticalSeam, RECT { left: strip_left, right: strip_right, top: s, bottom: e });
                    }
                }
            }

            // Horizontal seam between vertically stacked windows.
            let (upper, lower) = if a.top < b.top { (a, b) } else { (b, a) };
            let v_gap = lower.top - upper.bottom;
            if (-4..=CLOUD_MAX_GAP).contains(&v_gap) {
                let gap_top = upper.bottom.min(lower.top);
                let gap_bottom = lower.top.max(upper.bottom);
                let mid = (gap_top + gap_bottom) / 2;
                let overlap_left = work.left.max(a.left).max(b.left);
                let overlap_right = work.right.min(a.right).min(b.right);
                if mid > work.top && mid < work.bottom - 16 && overlap_right - overlap_left >= 40 {
                    let strip_top = (gap_top - CLOUD_BLEED).max(work.top);
                    let strip_bottom = (gap_bottom + CLOUD_BLEED).min(work.bottom - 12);
                    if strip_bottom <= strip_top { continue; }
                    let seg_left = if overlap_left - work.left <= CLOUD_MAX_GAP {
                        work.left
                    } else if let Some(u_right) = windows.iter()
                        .filter(|u| {
                            let d = overlap_left - u.right;
                            (0..=CLOUD_MAX_GAP).contains(&d)
                                && u.bottom >= gap_top - 4
                                && u.top <= gap_bottom + 4
                        })
                        .map(|u| u.right)
                        .max()
                    {
                        (u_right - CLOUD_BLEED).max(work.left)
                    } else {
                        (overlap_left - CLOUD_BLEED).max(work.left)
                    };
                    let seg_right = if work.right - overlap_right <= CLOUD_MAX_GAP {
                        work.right
                    } else if let Some(u_left) = windows.iter()
                        .filter(|u| {
                            let d = u.left - overlap_right;
                            (0..=CLOUD_MAX_GAP).contains(&d)
                                && u.bottom >= gap_top - 4
                                && u.top <= gap_bottom + 4
                        })
                        .map(|u| u.left)
                        .min()
                    {
                        (u_left + CLOUD_BLEED).min(work.right)
                    } else {
                        (overlap_right + CLOUD_BLEED).min(work.right)
                    };
                    let hidden: Vec<_> = windows[..i].iter().enumerate()
                        .filter(|(k, w)| *k != j && w.intersects_horiz_band(seg_left, seg_right, gap_top - 2, gap_bottom + 2))
                        .map(|(_, w)| (w.left.max(seg_left), w.right.min(seg_right))).collect();
                    for (s, e) in subtract_intervals(seg_left, seg_right, hidden, 40) {
                        let rect = RECT { left: s, right: e, top: strip_top, bottom: strip_bottom };
                        horiz_seams.push(rect);
                        push_unique(SeaweedKind::HorizontalSeam, rect);
                    }
                }
            }
        }
    }

    // 2. Top edges of windows: fill the gap up to the monitor top (or draw a soft floating cloud cap).
    for (i, w) in windows.iter().enumerate() {
        if w.width() < 80 || w.height() < 80 { continue; }
        if w.top < work.top - 8 || w.top > work.bottom - 24 { continue; }
        let seg_left = if w.left - work.left <= CLOUD_MAX_GAP {
            work.left
        } else {
            (w.left - CLOUD_BLEED).max(work.left)
        };
        let seg_right = if work.right - w.right <= CLOUD_MAX_GAP {
            work.right
        } else {
            (w.right + CLOUD_BLEED).min(work.right)
        };
        if seg_right - seg_left < 60 { continue; }

        let mut hidden: Vec<_> = windows[..i].iter()
            .filter(|u| u.intersects_horiz_band(seg_left, seg_right, w.top - 10, w.top + 14))
            .map(|u| (u.left.max(seg_left), u.right.min(seg_right))).collect();
        for seam in &horiz_seams {
            if seam.top <= w.top + 12 && seam.bottom >= w.top - 12
                && seam.left < seg_right && seam.right > seg_left
            {
                hidden.push((seam.left.max(seg_left), seam.right.min(seg_right)));
            }
        }
        let top_gap = w.top - work.top;
        let (flush, top, bottom) = if top_gap <= CLOUD_MAX_GAP {
            let b = (w.top + CLOUD_BLEED).max(work.top + 14).min(work.bottom);
            (true, work.top, b)
        } else {
            let t = (w.top - 15).max(work.top);
            let b = (w.top + CLOUD_BLEED).min(work.bottom);
            (false, t, b)
        };
        for (s, e) in subtract_intervals(seg_left, seg_right, hidden, 60) {
            push_unique(SeaweedKind::WindowTop { flush }, RECT { left: s, right: e, top, bottom });
        }
    }

    // 3. Gaps between windows and the left/right monitor edges.
    for (i, w) in windows.iter().enumerate() {
        if w.width() < 80 || w.height() < 80 { continue; }
        let top = if w.top - work.top <= CLOUD_MAX_GAP {
            work.top
        } else {
            (w.top - CLOUD_BLEED).max(work.top)
        };
        let bottom = (w.bottom + CLOUD_BLEED).min(work.bottom - 14);
        if bottom - top < 60 { continue; }

        let left_gap = w.left - work.left;
        if (6..=CLOUD_MAX_GAP).contains(&left_gap) {
            let strip_left = work.left;
            let strip_right = (w.left + CLOUD_BLEED).min(work.right);
            let hidden: Vec<_> = windows[..i].iter()
                .filter(|u| u.intersects_horiz_band(work.left, w.left + 2, top, bottom))
                .map(|u| (u.top.max(top), u.bottom.min(bottom))).collect();
            for (s, e) in subtract_intervals(top, bottom, hidden, 60) {
                push_unique(SeaweedKind::SideWindow { flip_x: false }, RECT { left: strip_left, right: strip_right, top: s, bottom: e });
            }
        }

        let right_gap = work.right - w.right;
        if (6..=CLOUD_MAX_GAP).contains(&right_gap) {
            let strip_left = (w.right - CLOUD_BLEED).max(work.left);
            let strip_right = work.right;
            let hidden: Vec<_> = windows[..i].iter()
                .filter(|u| u.intersects_horiz_band(w.right - 2, work.right, top, bottom))
                .map(|u| (u.top.max(top), u.bottom.min(bottom))).collect();
            for (s, e) in subtract_intervals(top, bottom, hidden, 60) {
                push_unique(SeaweedKind::SideWindow { flip_x: true }, RECT { left: strip_left, right: strip_right, top: s, bottom: e });
            }
        }
    }

    // 4. Open gaps between a window's bottom edge and the bottom sea band.
    for (i, w) in windows.iter().enumerate() {
        if w.width() < 80 || w.height() < 80 { continue; }
        let sea_top = work.bottom - 16;
        let bottom_gap = sea_top - w.bottom;
        if (4..=CLOUD_MAX_GAP).contains(&bottom_gap) {
            let seg_left = if w.left - work.left <= CLOUD_MAX_GAP {
                work.left
            } else {
                (w.left - CLOUD_BLEED).max(work.left)
            };
            let seg_right = if work.right - w.right <= CLOUD_MAX_GAP {
                work.right
            } else {
                (w.right + CLOUD_BLEED).min(work.right)
            };
            if seg_right - seg_left < 60 { continue; }
            let strip_top = (w.bottom - CLOUD_BLEED).max(work.top);
            let strip_bottom = (work.bottom - 12).max(strip_top + 1);
            let hidden: Vec<_> = windows.iter().enumerate()
                .filter(|(k, u)| *k != i && u.intersects_horiz_band(seg_left, seg_right, w.bottom + 2, sea_top))
                .map(|(_, u)| (u.left.max(seg_left), u.right.min(seg_right))).collect();
            for (s, e) in subtract_intervals(seg_left, seg_right, hidden, 60) {
                push_unique(SeaweedKind::HorizontalSeam, RECT { left: s, right: e, top: strip_top, bottom: strip_bottom });
            }
        }
    }

    strips
}

pub fn set_links(links: Vec<RECT>) {
    LINKS.with(|rows| *rows.borrow_mut() = links);
}

pub fn link_depth(x: f32) -> f32 {
    15.0 + 2.1 * (x * 0.027).sin() + 1.4 * (x * 0.011).sin()
}

pub fn small_link_depth(x: f32) -> f32 {
    7.0 + (link_depth(x) - 15.0) * 0.35
}

fn link_perches(rect: RECT) -> impl Iterator<Item = Branch> {
    (78..rect.width() - 78).step_by(150).filter(move |&x| {
        (x - rect.width() / 2).abs() > (rect.width() / 6).min(220)
    }).map(move |x| Branch {
        x: rect.left + x, y: rect.top + small_link_depth(x as f32).round() as i32 - 2,
        right: x > rect.width() / 2,
    })
}

pub fn branches() -> Vec<Branch> {
    let mut result: Vec<_> = AREAS.with(|areas| areas.borrow().iter().flat_map(|&(_, work)| branches_in(work)).collect());
    LINKS.with(|rows| result.extend(rows.borrow().iter().copied().flat_map(link_perches)));
    result
}

pub fn has_branch(branch: Branch) -> bool {
    LINKS.with(|rows| rows.borrow().iter().copied().flat_map(link_perches).any(|b| b == branch))
        || AREAS.with(|areas| areas.borrow().iter().flat_map(|&(_, work)| branches_in(work)).any(|b| b == branch))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    Off,
    #[default]
    Mossy,
    Hemp,
    Flowering,
    Seaweed,
    Graveyard,
    Meadow,
    Cyberpunk,
    Farm,
    Space,
    Snow,
    Beach,
}

impl Style {
    pub const OPTIONS: [(Self, &'static str, &'static str); 12] = [
        (Self::Seaweed, "Đại dương", "seaweed"),
        (Self::Graveyard, "Nghĩa địa", "graveyard"),
        (Self::Meadow, "Đồng cỏ", "meadow"),
        (Self::Cyberpunk, "Cyberpunk", "cyberpunk"),
        (Self::Farm, "Trang trại", "farm"),
        (Self::Space, "Không gian", "space"),
        (Self::Snow, "Vùng tuyết", "snow"),
        (Self::Beach, "Bãi biển", "beach"),
        (Self::Off, "Off", "off"),
        (Self::Mossy, "Rừng", "mossy"),
        (Self::Hemp, "Dây thừng", "hemp"),
        (Self::Flowering, "Dây leo hoa", "flowering"),
    ];

    pub fn for_pet(kind: crate::render::PetKind) -> Self {
        use crate::render::PetKind::*;
        match kind {
            Fish => Self::Seaweed,
            Skeleton | Ghost | Mummy | Werewolf | Witch | Pumpkin => Self::Graveyard,
            Horse | Goat | Rabbit | Fox => Self::Meadow,
            Chicken | Rooster | Chick | Duck | Dog | Cat | Pig | Cow | Buffalo | Sheep => Self::Farm,
            Dragon | TRex => Self::Cyberpunk,
            Spaceship | Rocket | Ufo | Alien | Astronaut | SpaceBot | Satellite | Comet => Self::Space,
            Penguin | PolarBear | Whale | Snowman | Bigfoot | SnowyOwl | Reindeer | Seal | ArcticFox => Self::Snow,
            Crab | SeaTurtle | Seagull | Pelican | Starfish | HermitCrab | Flamingo | Dolphin | BeachDog => Self::Beach,
            Bird | Eagle | Owl | Pterodactyl | Bat | Butterfly | Bee | Snake
            | Monkey | Spider | Worm | Panda | MonitorLizard => Self::Mossy,
        }
    }

    pub fn uses_window_strips(self) -> bool {
        matches!(self, Self::Seaweed | Self::Graveyard | Self::Meadow | Self::Cyberpunk | Self::Farm | Self::Space | Self::Snow | Self::Beach)
    }

    pub fn is_cloud_bed(self) -> bool {
        matches!(self, Self::Snow | Self::Beach)
    }

    pub fn is_trunk(self) -> bool {
        self == Self::Mossy
    }

    pub fn key(self) -> &'static str {
        Self::OPTIONS.iter().find(|option| option.0 == self).unwrap().2
    }

    pub fn colors(self) -> ([u8; 3], [u8; 3], [u8; 3]) {
        match self {
            Self::Mossy => ([58, 38, 25], [121, 77, 43], [193, 139, 81]),
            Self::Hemp => ([83, 56, 37], [151, 107, 62], [229, 189, 121]),
            Self::Graveyard => ([40, 42, 52], [92, 98, 112], [156, 164, 178]),
            Self::Meadow => ([68, 48, 32], [136, 98, 62], [202, 168, 118]),
            Self::Cyberpunk => ([22, 24, 36], [48, 56, 78], [0, 238, 255]),
            Self::Farm => ([92, 58, 34], [176, 126, 74], [244, 212, 122]),
            Self::Space => ([16, 18, 44], [52, 42, 114], [128, 224, 255]),
            Self::Snow => ([136, 168, 202], [218, 236, 250], [250, 253, 255]),
            Self::Beach => ([178, 134, 68], [238, 198, 118], [255, 234, 174]),
            _ => ([24, 68, 39], [51, 113, 52], [110, 163, 65]),
        }
    }
}

pub fn stem(style: Style, along: f32) -> f32 {
    if style.is_trunk() || style == Style::Graveyard {
        10.0 + 3.8 * (along * 0.026).sin() + 1.1 * (along * 0.071).sin()
    } else if style == Style::Meadow {
        // Slim zig-zag staircase path along vertical edges for 4-legged animals to climb.
        let phase = along.rem_euclid(132.0) / 132.0;
        let tri = if phase < 0.5 { phase * 2.0 } else { (1.0 - phase) * 2.0 };
        5.0 + tri * 15.0
    } else if style == Style::Cyberpunk || style == Style::Farm || style == Style::Space || style == Style::Snow || style == Style::Beach {
        10.0
    } else if style == Style::Hemp {
        4.5 + 0.65 * (along * 0.037).sin()
    } else {
        // Negative offsets let the Canvas clip the widest bends at the display edge.
        7.0 + 8.5 * (along * 0.026).sin() + 1.3 * (along * 0.071).sin()
    }
}

pub fn screen_x(work: RECT, right: bool, local: f32) -> f32 {
    if right { (work.right - 1) as f32 - local } else { work.left as f32 + local }
}

pub fn top_stem(style: Style, work: RECT, x: f32) -> f32 {
    let along = x - (work.left + TOP_INSET) as f32;
    work.top as f32 + if style.is_trunk() { link_depth(along) } else { stem(style, along) }
}

pub fn rests_on_limb(kind: crate::render::PetKind) -> bool {
    use crate::render::PetKind::*;
    matches!(kind, Goat | Dog | Fox | Cat | Rabbit | MonitorLizard | Skeleton | Horse
        | Pig | Cow | Buffalo | Sheep | Mummy | Werewolf | Pumpkin
        | Penguin | PolarBear | Snowman | Bigfoot | Reindeer | Seal | ArcticFox
        | Crab | SeaTurtle | Starfish | HermitCrab | Flamingo | BeachDog)
}

pub fn can_use(kind: crate::render::PetKind) -> bool {
    use crate::render::PetKind::*;
    rests_on_limb(kind) || kind.has_bat_behavior() || matches!(kind, Monkey | Panda | Snake | Spider)
}

#[cfg(test)]
mod link_tests {
    use super::*;

    #[test]
    fn trees_only_fill_clear_interior_columns() {
        let work = RECT { left: -1200, right: 0, top: 0, bottom: 800 };
        let window = |left, right| RECT { left, right, top: 12, bottom: 790 };
        let a = window(-1200, -800);
        let b = window(-775, -400);
        let c = window(-370, 0);
        assert!(open_trees(work, &[a, window(-769, 0)]).is_empty());
        assert!(open_trees(work, &[b]).is_empty());
        assert!(open_trees(work, &[a, window(-781, 0)]).is_empty());
        assert_eq!(open_trees(work, &[a, window(-780, 0)])[0].width(), 16);
        let trees = open_trees(work, &[c, b, a]);
        assert_eq!(trees.len(), 2);
        assert_eq!((trees[0].left, trees[0].right), (-798, -777));
        assert_eq!(trees[1].height(), work.height());
        assert!(open_trees(work, &[a, b, c, window(-850, -150)]).is_empty());
    }

    #[test]
    fn horizontal_links_respect_overlaps_and_monitor_boundaries() {
        let work = RECT { left: -1200, right: 0, top: 10, bottom: 810 };
        let window = |left, top, bottom| RECT { left, right: left + 300, top, bottom };
        let windows = [window(-450, 315, 785), window(-900, 170, 280),
            window(-1100, 200, 285), window(0, 10, 810)];
        let links = open_links(work, &windows);
        assert_eq!(links.len(), 2);
        for link in links {
            assert_eq!(link.height(), LINK_HEIGHT);
            assert!(windows.iter().all(|w| w.left >= work.right || w.bottom <= link.top || w.top >= link.bottom));
        }
        assert!(open_links(work, &[window(-100, 10, 810)]).is_empty());
        assert!(open_links(work, &[]).is_empty());
        assert!(open_links(work, &[window(-500, 10, 779)]).is_empty());
        let gap = |size| open_links(work, &[window(-500, 10, 300), window(-500, 300 + size, 810)]);
        assert_eq!(gap(25).len(), 1);
        assert!(gap(24).is_empty());
        assert_eq!(gap(30).len(), 1);
        assert!(gap(31).is_empty());
    }

    #[test]
    fn seaweed_strips_cover_window_tops_side_edges_and_both_seams() {
        let work = RECT { left: 0, right: 1200, top: 0, bottom: 800 };
        // No windows -> no dynamic top/seam/side-window strips.
        assert!(seaweed_strips(work, &[]).is_empty());

        // Top-left window flush with top & left, bottom-left window stacked below with a 24px horizontal gap,
        // and a right-side window separated by a 20px vertical gap and 18px from the right edge.
        let top_left = RECT { left: 0, right: 580, top: 0, bottom: 360 };
        let bottom_left = RECT { left: 0, right: 580, top: 384, bottom: 760 };
        let right_win = RECT { left: 600, right: 1182, top: 100, bottom: 740 };
        let strips = seaweed_strips(work, &[top_left, bottom_left, right_win]);

        // Vertical seam between left column and right_win (gap = 20).
        let v_seams: Vec<_> = strips.iter().filter(|(k, _)| *k == SeaweedKind::VerticalSeam).collect();
        assert!(!v_seams.is_empty());
        assert!(v_seams.iter().all(|(_, r)| r.width() == 20));

        // Horizontal seam between top_left and bottom_left (gap = 24).
        let h_seams: Vec<_> = strips.iter().filter(|(k, _)| *k == SeaweedKind::HorizontalSeam).collect();
        assert_eq!(h_seams.len(), 1);
        assert_eq!(h_seams[0].1.height(), 24);

        // Window tops: flush top on top_left, floating ledge on right_win, and NONE on bottom_left (covered by horizontal seam).
        let tops: Vec<_> = strips.iter().filter(|(k, _)| matches!(k, SeaweedKind::WindowTop { .. })).collect();
        assert!(tops.iter().any(|(k, r)| *k == SeaweedKind::WindowTop { flush: true } && r.left == 0 && r.right == 580));
        assert!(tops.iter().any(|(k, r)| *k == SeaweedKind::WindowTop { flush: false } && r.bottom == 100 && r.left == 600));
        assert!(!tops.iter().any(|(_, r)| r.bottom == 384));

        // Side-window clinging strips on both left (flush) and right (18px gap).
        let sides: Vec<_> = strips.iter().filter(|(k, _)| matches!(k, SeaweedKind::SideWindow { .. })).collect();
        assert!(sides.iter().any(|(_, r)| r.left == 0));
        assert!(sides.iter().any(|(_, r)| r.left == 1182 && r.width() == 18));
    }

    #[test]
    fn cloud_bed_strips_completely_fill_gaps_and_bleed_into_windows() {
        let work = RECT { left: 0, right: 1200, top: 0, bottom: 800 };
        let left_win = RECT { left: 24, right: 560, top: 28, bottom: 400 };
        let right_win = RECT { left: 640, right: 1170, top: 28, bottom: 400 };
        let bot_win = RECT { left: 24, right: 1170, top: 470, bottom: 760 };
        let strips = cloud_bed_strips(work, &[left_win, right_win, bot_win]);

        // Vertical gap of 80px (560..640) must be completely filled + bleed on both sides.
        let v_seams: Vec<_> = strips.iter().filter(|(k, _)| *k == SeaweedKind::VerticalSeam).collect();
        assert_eq!(v_seams.len(), 1);
        assert_eq!(v_seams[0].1.left, 560 - CLOUD_BLEED);
        assert_eq!(v_seams[0].1.right, 640 + CLOUD_BLEED);

        // Horizontal gap of 70px (400..470) must be completely filled + bleed on top & bottom.
        let h_seams: Vec<_> = strips.iter().filter(|(k, _)| *k == SeaweedKind::HorizontalSeam).collect();
        assert!(h_seams.iter().any(|(_, r)| r.top == 400 - CLOUD_BLEED && r.bottom == 470 + CLOUD_BLEED));

        // Top gap of 28px must be filled from work.top (0) down to 28 + CLOUD_BLEED.
        let tops: Vec<_> = strips.iter().filter(|(k, _)| matches!(k, SeaweedKind::WindowTop { flush: true })).collect();
        assert!(tops.iter().any(|(_, r)| r.top == 0 && r.bottom == 28 + CLOUD_BLEED));

        // Left & right screen-edge gaps must be completely filled + bleed into the windows.
        let sides: Vec<_> = strips.iter().filter(|(k, _)| matches!(k, SeaweedKind::SideWindow { .. })).collect();
        assert!(sides.iter().any(|(k, r)| *k == SeaweedKind::SideWindow { flip_x: false } && r.left == 0 && r.right == 24 + CLOUD_BLEED));
        assert!(sides.iter().any(|(k, r)| *k == SeaweedKind::SideWindow { flip_x: true } && r.left == 1170 - CLOUD_BLEED && r.right == 1200));
    }
}
