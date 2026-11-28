//! Icône de la barre : pictogramme en haut, pourcentage ou temps restant en bas (grille de 16 × 16), ou anneau
//! de niveau autour d'un pictogramme lisse.

use crate::devices::Kind;
use std::ptr::{null_mut};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const DIGITS: [[u8; 7]; 10] = [
    [7, 5, 5, 5, 5, 5, 7],
    [2, 6, 2, 2, 2, 2, 7],
    [7, 1, 1, 7, 4, 4, 7],
    [7, 1, 1, 7, 1, 1, 7],
    [5, 5, 5, 7, 1, 1, 1],
    [7, 4, 4, 7, 1, 1, 7],
    [7, 4, 4, 7, 5, 5, 7],
    [7, 1, 1, 2, 2, 2, 2],
    [7, 5, 5, 7, 5, 5, 7],
    [7, 5, 5, 7, 1, 1, 7],
];

/// Unités de temps : heures, minutes, jours (« d » ou « j »).
fn glyph(c: char) -> Option<[u8; 7]> {
    match c {
        '0'..='9' => Some(DIGITS[c as usize - '0' as usize]),
        'h' => Some([4, 4, 4, 6, 5, 5, 5]),
        'm' => Some([0, 0, 0, 7, 7, 5, 5]),
        'd' => Some([1, 1, 1, 3, 5, 5, 3]),
        'j' => Some([1, 0, 1, 1, 1, 5, 2]),
        _ => None,
    }
}

const MOUSE: [&str; 7] = ["..###..", ".#.#.#.", ".#.#.#.", ".#####.", ".#...#.", ".#...#.", "..###.."];
const HEADSET: [&str; 7] = ["..#####..", ".#.....#.", "#.......#", "##.....##", "##.....##", "##.....##", "........."];

const KEYBOARD: [&str; 7] = [".........", "#########", "#.#.#.#.#", "#########", "#..###..#", "#########", "........."];
const GAMEPAD: [&str; 7] = [".........", ".##...##.", "#########", "#.#####.#", "#########", "##.....##", "........."];
const MICROPHONE: [&str; 7] = ["..###..", "..###..", "#.###.#", "#.###.#", ".#...#.", "..###..", "...#..."];
const OTHER: [&str; 7] = [".#####.", ".#...#.", ".#...#.", ".#...#.", ".#...#.", ".#...#.", ".#####."];

fn art(kind: Kind) -> &'static [&'static str; 7] {
    match kind {
        Kind::Mouse => &MOUSE,
        Kind::Headset => &HEADSET,
        Kind::Keyboard => &KEYBOARD,
        Kind::Gamepad => &GAMEPAD,
        Kind::Microphone => &MICROPHONE,
        Kind::Other => &OTHER,
    }
}

/// Texte court du temps restant : « 45m », « 8h », « 3d » (`day` = lettre des jours).
pub fn time_label(hours: f64, day: char) -> String {
    if hours < 1.0 {
        format!("{}m", ((hours * 60.0).round() as u32).clamp(1, 59))
    } else if hours < 48.0 {
        format!("{}h", hours as u32)
    } else {
        format!("{}{day}", ((hours / 24.0) as u32).min(99))
    }
}

/// Grille 16 × 16 : vrai = pixel allumé.
pub fn grid(kind: Kind, label: &str) -> [[bool; 16]; 16] {
    let mut g = [[false; 16]; 16];
    let art = art(kind);
    let left = (16 - art[0].len()) / 2;
    for (y, row) in art.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            g[y][left + x] = c == b'#';
        }
    }
    let glyphs: Vec<[u8; 7]> = label.chars().filter_map(glyph).take(4).collect();
    let mut x = (16 - (glyphs.len() * 4).saturating_sub(1)) / 2;
    for shape in glyphs {
        for (y, bits) in shape.iter().enumerate() {
            for column in 0..3 {
                if bits & (4 >> column) != 0 {
                    g[9 + y][x + column] = true;
                }
            }
        }
        x += 4;
    }
    g
}

// ---------------------------------------------------------------- Anneau : dessin lisse
// Coordonnées de -1 à 1 depuis le centre de l'icône ; chaque forme est donnée par sa distance.

/// Distance à un segment.
fn segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (px, py, bx, by) = (p.0 - a.0, p.1 - a.1, b.0 - a.0, b.1 - a.1);
    let along = ((px * bx + py * by) / (bx * bx + by * by).max(1e-6)).clamp(0.0, 1.0);
    ((px - bx * along).powi(2) + (py - by * along).powi(2)).sqrt()
}

/// Distance signée à un rectangle arrondi (négative à l'intérieur).
fn boxed(p: (f32, f32), center: (f32, f32), half: (f32, f32), radius: f32) -> f32 {
    let (x, y) = ((p.0 - center.0).abs() - half.0 + radius, (p.1 - center.1).abs() - half.1 + radius);
    x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - radius
}

/// Vrai si le point appartient au pictogramme ; `t` = demi-épaisseur du trait.
fn picture(kind: Kind, p: (f32, f32), t: f32) -> bool {
    let line = |a, b| segment(p, a, b) <= t;
    let dot = |x: f32, y: f32, r: f32| (p.0 - x).hypot(p.1 - y) <= r;
    let outline = |d: f32| d.abs() <= t;
    match kind {
        Kind::Mouse => outline(segment(p, (0.0, -0.17), (0.0, 0.17)) - 0.30) || line((0.0, -0.28), (0.0, -0.10)),
        Kind::Headset => {
            (p.1 <= 0.04 && outline(p.0.hypot(p.1 - 0.04) - 0.42))
                || boxed(p, (-0.36, 0.22), (0.11, 0.20), 0.08) <= 0.0
                || boxed(p, (0.36, 0.22), (0.11, 0.20), 0.08) <= 0.0
        }
        Kind::Keyboard => {
            outline(boxed(p, (0.0, 0.0), (0.50, 0.32), 0.10))
                || [-0.27f32, -0.09, 0.09, 0.27].iter().any(|&x| dot(x, -0.09, t))
                || line((-0.20, 0.12), (0.20, 0.12))
        }
        Kind::Gamepad => {
            outline(segment(p, (-0.22, 0.0), (0.22, 0.0)) - 0.30)
                || line((-0.34, 0.0), (-0.12, 0.0))
                || line((-0.23, -0.11), (-0.23, 0.11))
                || dot(0.18, -0.07, t * 1.2)
                || dot(0.30, 0.08, t * 1.2)
        }
        Kind::Microphone => {
            segment(p, (0.0, -0.28), (0.0, -0.04)) <= 0.17
                || (p.1 >= -0.04 && outline(p.0.hypot(p.1 + 0.04) - 0.33))
                || line((0.0, 0.30), (0.0, 0.48))
        }
        Kind::Other => outline(boxed(p, (0.0, 0.0), (0.30, 0.48), 0.12)),
    }
}

/// Pixels (0xAARRGGBB) d'un anneau fin rempli dans le sens horaire depuis le haut, pictogramme au centre.
pub fn ring(kind: Kind, percent: u8, rgb: u32, size: i32) -> Vec<u32> {
    const SAMPLES: i32 = 4;
    const TRACK: u32 = 0x8A8A8A;
    let half = size as f32 / 2.0;
    let inner = 1.0 - (1.7 / half).max(0.17);
    let stroke = (1.3 / size as f32).max(0.065);
    let filled = f32::from(percent.min(100)) / 100.0;
    let mut pixels = vec![0u32; (size * size) as usize];
    for y in 0..size {
        for x in 0..size {
            // bords lissés : plusieurs points par pixel
            let (mut drawn, mut lit, mut track) = (0u32, 0u32, 0u32);
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let at = |pixel: i32, sample: i32| (pixel as f32 + (sample as f32 + 0.5) / SAMPLES as f32 - half) / half;
                    let p = (at(x, sx), at(y, sy));
                    let distance = p.0.hypot(p.1);
                    if distance <= 1.0 && distance >= inner {
                        let turn = p.0.atan2(-p.1) / std::f32::consts::TAU;
                        if turn.rem_euclid(1.0) <= filled {
                            lit += 1;
                        } else {
                            track += 1;
                        }
                    } else if picture(kind, p, stroke) {
                        drawn += 1;
                    }
                }
            }
            let total = (SAMPLES * SAMPLES) as u32;
            let (covered, color, opacity) = if drawn > 0 {
                (drawn, rgb, 255)
            } else if lit >= track {
                (lit + track, rgb, 255)
            } else {
                (lit + track, TRACK, 120)
            };
            if covered > 0 {
                pixels[(y * size + x) as usize] = (covered * opacity / total) << 24 | color;
            }
        }
    }
    pixels
}

/// Crée l'icône Windows (à détruire avec DestroyIcon). `rgb` = 0xRRGGBB.
pub fn create(kind: Kind, percent: u8, label: &str, as_ring: bool, rgb: u32) -> HICON {
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64);
    let pixels_of_icon: Vec<u32> = if as_ring {
        ring(kind, percent, rgb, size)
    } else {
        let pattern = grid(kind, label);
        (0..size * size)
            .map(|i| if pattern[(i / size * 16 / size) as usize][(i % size * 16 / size) as usize] { 0xFF00_0000 | rgb } else { 0 })
            .collect()
    };
    unsafe {
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = size;
        info.bmiHeader.biHeight = -size; // de haut en bas
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits: *mut core::ffi::c_void = null_mut();
        let color = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color.is_null() || bits.is_null() {
            return null_mut();
        }
        std::slice::from_raw_parts_mut(bits as *mut u32, pixels_of_icon.len()).copy_from_slice(&pixels_of_icon);
        let mask_bits = vec![0u8; (((size + 15) / 16) * 2 * size) as usize];
        let mask = CreateBitmap(size, size, 1, 1, mask_bits.as_ptr() as _);
        let icon_info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&icon_info);
        DeleteObject(color);
        DeleteObject(mask);
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_fits() {
        for p in 0..=100 {
            assert!(grid(Kind::Mouse, &p.to_string())[9..].iter().flatten().any(|&b| b));
            assert!(grid(Kind::Headset, &p.to_string())[0].iter().any(|&b| b));
        }
    }

    #[test]
    fn time_labels() {
        assert_eq!(time_label(0.75, 'j'), "45m");
        assert_eq!(time_label(8.9, 'j'), "8h");
        assert_eq!(time_label(47.9, 'j'), "47h");
        assert_eq!(time_label(150.0, 'j'), "6j");
        assert_eq!(time_label(99999.0, 'd'), "99d");
        for label in ["45m", "47h", "99j", "99d"] {
            assert!(grid(Kind::Mouse, label)[9..].iter().flatten().any(|&b| b));
        }
    }

    #[test]
    fn ring_fills_clockwise() {
        let at = |pixels: &[u32], x: usize, y: usize| pixels[y * 32 + x] & 0x00FF_FFFF;
        let half = ring(Kind::Mouse, 50, 0x44D62C, 32);
        assert_eq!(at(&half, 30, 16), 0x44D62C); // à droite : rempli
        assert_eq!(at(&half, 1, 16), 0x8A8A8A); // à gauche : vide
        assert_eq!(at(&ring(Kind::Mouse, 100, 0x44D62C, 32), 1, 16), 0x44D62C);
        assert_eq!(ring(Kind::Gamepad, 7, 0, 16).len(), 256);
        // chaque type a un pictogramme au centre, même à la plus petite taille
        for kind in [Kind::Mouse, Kind::Headset, Kind::Keyboard, Kind::Gamepad, Kind::Microphone, Kind::Other] {
            let pixels = ring(kind, 0, 0xFFFFFF, 16);
            assert!((4..12).any(|y| (4..12).any(|x| pixels[y * 16 + x] >> 24 > 100)), "{kind:?}");
        }
    }
}
