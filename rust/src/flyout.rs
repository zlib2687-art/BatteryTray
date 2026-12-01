//! Panneau « Périphériques » ouvert au clic : une carte par appareil avec sa jauge, graphique au clic, engrenage.

use crate::autonomy::Sample;
use crate::history::{CHART_DAYS, OFF};
use crate::devices::Kind;
use crate::gfx::{rect, theme_for, Align, Canvas, Rect, Style};
use crate::i18n;

pub const WIDTH: f32 = 340.0;
const HEADER: f32 = 52.0;
const ROW: f32 = 70.0;
const PAD: f32 = 12.0;
const CHART: f32 = 102.0;
/// Hauteur de la ligne des durées, au-dessus de la courbe.
const RANGES: f32 = 22.0;
const EXTRA: f32 = 16.0;
const GAP: f32 = 8.0;
/// Début des textes d'une carte, après la jauge.
const TEXT: f32 = PAD + 68.0;

pub struct Row {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub percent: u8,
    pub estimated: bool,
    pub offline: bool,
    pub charging: bool,
    pub line: String,
    /// Troisième ligne facultative (DPI et fréquence), vide sinon.
    pub extra: String,
    /// Couleur d'état (barre et pastille), 0xAARRGGBB.
    pub status: u32,
}

pub struct Chart {
    /// Niveaux de la période choisie ; l'axe va de `start` à `end`.
    pub samples: Vec<Sample>,
    pub start: u64,
    pub end: u64,
    /// Rang de la durée choisie dans `history::CHART_DAYS`.
    pub range: u8,
    /// Heure locale (en secondes) d'un instant donné.
    pub local: fn(u64) -> u64,
}

pub struct Model {
    pub rows: Vec<Row>,
    pub light: bool,
    /// Fond imposé (couleur de la barre des tâches).
    pub back: Option<u32>,
    pub style: Style,
    pub expanded: Option<(String, Chart)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Gear,
    Row(usize),
    /// Durée du graphique.
    Range(u8),
    /// Mesure survolée sur la courbe (carte, rang de la mesure).
    Point(usize, usize),
    /// Coupure survolée (carte, rang de la première mesure après la coupure).
    Gap(usize, usize),
}

fn expanded_index(m: &Model) -> Option<usize> {
    let (id, _) = m.expanded.as_ref()?;
    m.rows.iter().position(|r| &r.id == id)
}

fn row_height(row: &Row) -> f32 {
    ROW + if row.extra.is_empty() { 0.0 } else { EXTRA }
}

pub fn height(m: &Model) -> f32 {
    let rows = if m.rows.is_empty() { ROW } else { m.rows.iter().map(row_height).sum() };
    HEADER + rows + PAD + if expanded_index(m).is_some() { CHART } else { 0.0 }
}

fn gear() -> Rect {
    rect(WIDTH - PAD - 32.0, 10.0, 32.0, 32.0)
}

fn card(m: &Model, i: usize) -> Rect {
    let open = expanded_index(m);
    let shift = if open.is_some_and(|e| i > e) { CHART } else { 0.0 };
    let chart = if open == Some(i) { CHART } else { 0.0 };
    let above: f32 = m.rows[..i].iter().map(row_height).sum();
    rect(PAD, HEADER + above + shift, WIDTH - 2.0 * PAD, row_height(&m.rows[i]) - GAP + chart)
}

pub fn hit(m: &Model, x: f32, y: f32) -> Option<Hit> {
    if gear().contains(x, y) {
        return Some(Hit::Gear);
    }
    if let Some(open) = expanded_index(m) {
        if let Some(i) = (0..CHART_DAYS.len()).find(|&i| range_button(m, open, i).contains(x, y)) {
            return Some(Hit::Range(i as u8));
        }
    }
    if let (Some(open), Some((_, chart))) = (expanded_index(m), &m.expanded) {
        let area = plot(m, open);
        if area.contains(x, y) {
            let wanted = (x - area.x) / area.w;
            let distance = |s: &Sample| (position(chart, s.t) - wanted).abs();
            let nearest = (0..chart.samples.len()).min_by(|&a, &b| distance(&chart.samples[a]).total_cmp(&distance(&chart.samples[b])));
            if let Some(i) = nearest {
                // tout près d'une mesure : elle ; sinon, dans une coupure, aucune valeur à montrer
                if distance(&chart.samples[i]) * area.w <= SNAP {
                    return Some(Hit::Point(open, i));
                }
                let after = chart.samples.iter().position(|s| position(chart, s.t) > wanted);
                match after {
                    Some(a) if a > 0 && chart.samples[a].t - chart.samples[a - 1].t > OFF => return Some(Hit::Gap(open, a)),
                    Some(a) if a > 0 => return Some(Hit::Point(open, i)),
                    // avant la première mesure ou après la dernière
                    _ => {}
                }
            }
        }
    }
    (0..m.rows.len()).find(|&i| card(m, i).contains(x, y)).map(Hit::Row)
}

/// Distance (en points d'écran) à laquelle la souris accroche une mesure.
const SNAP: f32 = 3.0;

/// Rectangle de la courbe dans la carte dépliée.
fn plot(m: &Model, open: usize) -> Rect {
    let top = card(m, open).y + row_height(&m.rows[open]) - 4.0 + RANGES;
    rect(PAD + 14.0, top, WIDTH - 2.0 * (PAD + 14.0), CHART - 30.0 - RANGES + 2.0)
}

/// Place d'un instant sur l'axe, de 0 à 1.
fn position(chart: &Chart, t: u64) -> f32 {
    t.saturating_sub(chart.start) as f32 / chart.end.saturating_sub(chart.start).max(1) as f32
}

/// « 14:35 » à partir de secondes locales.
fn hour(local: u64) -> String {
    format!("{:02}:{:02}", local % 86_400 / 3_600, local % 3_600 / 60)
}

/// « 01/12 » à partir de secondes locales (calendrier grégorien).
fn date(local: u64) -> String {
    let z = (local / 86_400) as i64 + 719_468;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{day:02}/{month:02}")
}

/// Repères de l'axe : toutes les 6 h sur un jour, chaque jour sur une semaine, tous les 5 jours sur un mois.
fn ticks(chart: &Chart) -> Vec<(f32, String)> {
    let step = [6 * 3_600, 86_400, 5 * 86_400][usize::from(chart.range).min(2)];
    let offset = (chart.local)(chart.end) as i64 - chart.end as i64;
    let mut at = (chart.start as i64 + offset) as u64;
    at = at.div_ceil(step) * step;
    let mut out = Vec::new();
    while at as i64 - offset <= chart.end as i64 {
        // minuit, sur un jour : la date plutôt que « 00:00 »
        let label = if chart.range == 0 && at % 86_400 != 0 { hour(at) } else { date(at) };
        out.push((position(chart, (at as i64 - offset) as u64), label));
        at += step;
    }
    out
}

/// Tronçons de mesures continues (début, fin exclue) : la ligne est coupée quand rien n'était lu.
fn segments(samples: &[Sample]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut first = 0;
    for i in 1..=samples.len() {
        if i == samples.len() || samples[i].t.saturating_sub(samples[i - 1].t) > OFF {
            out.push((first, i));
            first = i;
        }
    }
    out
}

/// Bouton « 1 j », « 7 j » ou « 30 j » de la carte dépliée.
fn range_button(m: &Model, open: usize, i: usize) -> Rect {
    let top = card(m, open).y + row_height(&m.rows[open]) - 8.0;
    rect(WIDTH - PAD - 14.0 - (CHART_DAYS.len() - i) as f32 * 42.0, top, 38.0, 18.0)
}

fn pictogram(c: &Canvas, kind: Kind, tile: Rect, color: u32) {
    let (cx, cy) = (tile.x + tile.w / 2.0, tile.y + tile.h / 2.0);
    match kind {
        Kind::Mouse => {
            c.stroke(rect(cx - 7.0, cy - 11.0, 14.0, 22.0), 7.0, color, 1.6);
            c.line((cx, cy - 7.0), (cx, cy - 2.0), color, 1.8);
        }
        Kind::Headset => {
            c.arc(rect(cx - 11.0, cy - 11.0, 22.0, 22.0), 180.0, 180.0, color, 1.8);
            c.fill(rect(cx - 12.0, cy - 1.0, 6.0, 11.0), 2.5, color);
            c.fill(rect(cx + 6.0, cy - 1.0, 6.0, 11.0), 2.5, color);
        }
        Kind::Keyboard => {
            c.stroke(rect(cx - 13.0, cy - 7.0, 26.0, 15.0), 3.0, color, 1.5);
            for k in 0..4 {
                c.fill(rect(cx - 9.5 + k as f32 * 5.5, cy - 3.0, 2.5, 2.5), 0.5, color);
            }
            c.line((cx - 6.0, cy + 4.0), (cx + 6.0, cy + 4.0), color, 1.6);
        }
        Kind::Gamepad => {
            c.stroke(rect(cx - 13.0, cy - 7.0, 26.0, 15.0), 7.0, color, 1.6);
            c.line((cx - 9.0, cy), (cx - 3.0, cy), color, 1.6);
            c.line((cx - 6.0, cy - 3.0), (cx - 6.0, cy + 3.0), color, 1.6);
            c.fill(rect(cx + 4.0, cy - 3.0, 3.0, 3.0), 1.5, color);
            c.fill(rect(cx + 7.0, cy + 1.0, 3.0, 3.0), 1.5, color);
        }
        Kind::Microphone => {
            c.fill(rect(cx - 4.0, cy - 12.0, 8.0, 15.0), 4.0, color);
            c.arc(rect(cx - 8.0, cy - 8.0, 16.0, 15.0), 0.0, 180.0, color, 1.6);
            c.line((cx, cy + 7.0), (cx, cy + 12.0), color, 1.6);
        }
        Kind::Other => {
            c.stroke(rect(cx - 7.0, cy - 11.0, 14.0, 22.0), 3.0, color, 1.6);
        }
    }
}

/// Fond du panneau selon le thème.
fn background(c: &Canvas, m: &Model) {
    let t = theme_for(m.style, m.light, m.back);
    let h = height(m);
    if m.style == Style::Clear {
        c.over_transparency(true);
        c.fill(rect(0.0, 0.0, WIDTH, h), 14.0, t.back);
    } else {
        c.fill(rect(-2.0, -2.0, WIDTH + 4.0, h + 4.0), 0.0, t.back);
    }
}

fn alpha(color: u32, amount: u32) -> u32 {
    (color & 0x00FF_FFFF) | (amount << 24)
}

pub fn draw(c: &Canvas, m: &Model, hover: Option<Hit>) {
    let t = theme_for(m.style, m.light, m.back);
    background(c, m);
    c.strong(rect(PAD + 6.0, 13.0, 250.0, 26.0), i18n::t("app.title"), 16.5, t.text, Align::Left);
    c.fill(gear(), 10.0, if hover == Some(Hit::Gear) { t.hover } else { t.card });
    c.symbol(gear(), '\u{E713}', 14.0, t.sub);

    if m.rows.is_empty() {
        c.text(rect(PAD + 6.0, HEADER + 10.0, WIDTH - 2.0 * PAD, 24.0), i18n::t("flyout.empty"), 11.5, t.sub, Align::Left);
        return;
    }

    let open = expanded_index(m);
    for (i, row) in m.rows.iter().enumerate() {
        let area = card(m, i);
        let y = area.y;
        let fg = if row.offline { t.dim } else { t.text };
        let plugged = row.charging && !row.offline;

        let hovered = matches!(hover, Some(Hit::Row(h) | Hit::Point(h, _) | Hit::Gap(h, _)) if h == i);
        c.fill(area, 14.0, if hovered { t.hover } else { t.card });
        c.stroke(area, 14.0, t.border, 1.0);

        // jauge ronde autour du pictogramme, centrée sur la partie fermée de la carte
        let closed = row_height(row) - GAP;
        let ring = rect(PAD + 12.0, y + (closed - 46.0) / 2.0, 46.0, 46.0);
        c.gauge(ring, 0.0, 360.0, alpha(t.sub, 0x30), 4.0);
        if row.percent > 0 {
            c.gauge(ring, -90.0, 3.6 * f32::from(row.percent.min(100)), row.status, 4.0);
        }
        pictogram(c, row.kind, rect(ring.x + 5.0, ring.y + 5.0, 36.0, 36.0), fg);
        if plugged {
            let badge = rect(ring.x + 30.0, ring.y + 30.0, 18.0, 18.0);
            c.fill(badge, 9.0, row.status);
            c.symbol(badge, '\u{E945}', 10.0, if m.light { 0xFFFFFFFF } else { 0xFF08130C });
        }

        let side = 72.0;
        c.strong(rect(TEXT, y + 9.0, WIDTH - PAD - TEXT - side - 12.0, 20.0), &row.name, 13.0, fg, Align::Left);
        let line_color = if plugged { row.status } else if row.offline { t.dim } else { t.sub };
        c.text(rect(TEXT, y + 32.0, WIDTH - PAD - TEXT - 8.0, 17.0), &row.line, 11.0, line_color, Align::Left);
        if !row.extra.is_empty() {
            c.text(rect(TEXT, y + 49.0, WIDTH - PAD - TEXT - 8.0, 16.0), &row.extra, 11.0, t.dim, Align::Left);
        }

        let percent = format!("{}{} %", if row.estimated { "~" } else { "" }, row.percent);
        let color = if row.offline { t.dim } else if plugged || row.percent < 40 { row.status } else { t.text };
        c.strong(rect(WIDTH - PAD - side - 12.0, y + 5.0, side, 28.0), &percent, 19.0, color, Align::Right);

        if open == Some(i) {
            if let Some((_, chart)) = &m.expanded {
                for (n, days) in CHART_DAYS.iter().enumerate() {
                    let b = range_button(m, i, n);
                    let chosen = n == usize::from(chart.range);
                    let fill = if chosen { alpha(row.status, 0x38) } else if hover == Some(Hit::Range(n as u8)) { t.hover } else { alpha(t.sub, 0x18) };
                    c.fill(b, 9.0, fill);
                    c.text(b, &format!("{days} {}", i18n::t("unit.d")), 10.0, if chosen { t.text } else { t.sub }, Align::Center);
                }
                let pointed = match hover {
                    Some(Hit::Point(h, s)) if h == i => Some(s),
                    _ => None,
                };
                draw_chart(c, chart, i, m, pointed);
                if let Some(Hit::Gap(h, after)) = hover {
                    if h == i {
                        draw_gap(c, chart, i, m, after);
                    }
                }
            }
        }
    }
}

/// Échelle adaptée : bornes à la dizaine, 20 points d'écart au minimum.
pub fn range(samples: &[Sample]) -> (u8, u8) {
    let Some(min) = samples.iter().map(|s| s.p).min() else { return (0, 100) };
    let max = samples.iter().map(|s| s.p).max().unwrap_or(min);
    let mut low = (i32::from(min) - 3).div_euclid(10).max(0) * 10;
    let mut high = ((i32::from(max) + 3 + 9) / 10 * 10).min(100);
    while high - low < 20 {
        if high < 100 {
            high += 10;
        } else {
            low -= 10;
        }
    }
    (low as u8, high as u8)
}

fn draw_chart(c: &Canvas, chart: &Chart, open: usize, m: &Model, pointed: Option<usize>) {
    let t = theme_for(m.style, m.light, m.back);
    let row = &m.rows[open];
    let area = plot(m, open);
    let grid = alpha(t.sub, 0x24);
    for k in 0..3 {
        let y = area.y + area.h * k as f32 / 2.0;
        c.line((area.x, y), (area.x + area.w, y), grid, 1.0);
    }
    let below = area.y + area.h + 2.0;
    for (at, label) in ticks(chart) {
        let x = area.x + at * area.w;
        c.line((x, area.y), (x, area.y + area.h), grid, 1.0);
        let left = (x - 20.0).clamp(area.x - 6.0, area.x + area.w - 34.0);
        c.text(rect(left, below, 40.0, 14.0), &label, 9.5, t.sub, Align::Center);
    }
    let samples = &chart.samples;
    if samples.len() < 2 {
        c.text(area, i18n::t("chart.none"), 10.5, t.sub, Align::Center);
        return;
    }
    let (low, high) = range(samples);
    c.text(rect(area.x + area.w - 44.0, area.y, 42.0, 12.0), &format!("{high} %"), 9.5, t.sub, Align::Right);
    c.text(rect(area.x + area.w - 44.0, area.y + area.h - 13.0, 42.0, 12.0), &format!("{low} %"), 9.5, t.sub, Align::Right);

    let point = |s: &Sample| {
        let ratio = f32::from(s.p.clamp(low, high) - low) / f32::from(high - low);
        (area.x + position(chart, s.t) * area.w, area.y + area.h - ratio * area.h)
    };
    // 30 jours font des milliers de mesures : quelques centaines suffisent à l'écran
    let step = samples.len().div_ceil(300);
    for (first, end) in segments(samples) {
        let mut points: Vec<(f32, f32)> = samples[first..end].iter().step_by(step).map(point).collect();
        points.push(point(&samples[end - 1]));
        c.area(&points, area.y + area.h, alpha(row.status, 0x2A));
        for pair in points.windows(2) {
            c.line(pair[0], pair[1], row.status, 2.2);
        }
        // une mesure isolée reste visible
        if end - first == 1 {
            c.fill(rect(points[0].0 - 1.5, points[0].1 - 1.5, 3.0, 3.0), 1.5, row.status);
        }
    }
    let dot = |(x, y): (f32, f32), r: f32| c.fill(rect(x - r, y - r, 2.0 * r, 2.0 * r), r, row.status);
    match pointed.and_then(|i| samples.get(i)) {
        Some(s) => {
            let at = point(s);
            c.line((at.0, area.y), (at.0, area.y + area.h), alpha(t.sub, 0x90), 1.0);
            dot(at, 4.0);
            let local = (chart.local)(s.t);
            let when = if chart.range == 0 { hour(local) } else { format!("{} {}", date(local), hour(local)) };
            let width = if chart.range == 0 { 82.0 } else { 116.0 };
            let left = (at.0 - width / 2.0).clamp(area.x, area.x + area.w - width);
            // l'étiquette se place à l'opposé du point, pour ne pas le cacher
            let top = if at.1 > area.y + area.h / 2.0 { area.y } else { area.y + area.h - 17.0 };
            let tip = rect(left, top, width, 17.0);
            c.fill(tip, 6.0, if m.light { 0xF5FFFFFF } else { 0xF0101216 });
            c.stroke(tip, 6.0, t.border, 1.0);
            c.text(tip, &format!("{} % · {when}", s.p), 10.0, t.text, Align::Center);
        }
        None => {
            if let Some(s) = samples.last() {
                dot(point(s), 3.5);
            }
        }
    }
}

/// Coupure survolée : la zone est teintée et l'étiquette dit de quand à quand rien n'a été lu.
fn draw_gap(c: &Canvas, chart: &Chart, open: usize, m: &Model, after: usize) {
    let Some([from, to]) = after.checked_sub(1).and_then(|a| chart.samples.get(a..=after)).and_then(|s| <[Sample; 2]>::try_from(s).ok()) else { return };
    let t = theme_for(m.style, m.light, m.back);
    let area = plot(m, open);
    let (left, right) = (area.x + position(chart, from.t) * area.w, area.x + position(chart, to.t) * area.w);
    c.fill(rect(left, area.y, right - left, area.h), 0.0, alpha(t.sub, 0x20));
    let label = format!("{} · {}", i18n::t("chart.off"), span_label(chart, from.t, to.t));
    let width = (label.chars().count() as f32 * 5.6 + 18.0).min(area.w);
    let tip = rect(((left + right - width) / 2.0).clamp(area.x, area.x + area.w - width), area.y + (area.h - 17.0) / 2.0, width, 17.0);
    c.fill(tip, 6.0, if m.light { 0xF5FFFFFF } else { 0xF0101216 });
    c.stroke(tip, 6.0, t.border, 1.0);
    c.text(tip, &label, 10.0, t.text, Align::Center);
}

/// « 03:46 → 09:33 », avec les dates sur plusieurs jours.
fn span_label(chart: &Chart, from: u64, to: u64) -> String {
    let (a, b) = ((chart.local)(from), (chart.local)(to));
    if chart.range == 0 {
        format!("{} → {}", hour(a), hour(b))
    } else if date(a) == date(b) {
        format!("{} {} → {}", date(a), hour(a), hour(b))
    } else {
        format!("{} {} → {} {}", date(a), hour(a), date(b), hour(b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_range() {
        let s = |p| Sample { t: 0, p };
        assert_eq!(range(&[s(72), s(80)]), (60, 90));
        assert_eq!(range(&[s(100)]), (80, 100));
        assert_eq!(range(&[s(0)]), (0, 20));
    }

    #[test]
    fn clicks() {
        let row = |id: &str| Row {
            id: id.into(), name: id.into(), kind: Kind::Mouse, percent: 50, estimated: false, offline: false,
            charging: false, line: String::new(), extra: String::new(), status: 0,
        };
        let mut m = Model { rows: vec![row("a"), row("b")], light: false, back: None, style: Style::Solid, expanded: None };
        assert_eq!(hit(&m, WIDTH - 28.0, 26.0), Some(Hit::Gear));
        assert_eq!(hit(&m, 50.0, HEADER + 10.0), Some(Hit::Row(0)));
        let before = height(&m);
        m.expanded = Some(("a".into(), Chart { samples: vec![], start: 0, end: 0, range: 0, local: |t| t }));
        assert_eq!(height(&m), before + CHART);
        let b = range_button(&m, 0, 2);
        assert_eq!(hit(&m, b.x + 4.0, b.y + 4.0), Some(Hit::Range(2)));
        assert_eq!(hit(&m, 50.0, HEADER + ROW + 10.0), Some(Hit::Row(0)));
        assert_eq!(hit(&m, 50.0, HEADER + ROW + CHART + 10.0), Some(Hit::Row(1)));
        m.rows[0].extra = "800 DPI".into();
        assert_eq!(height(&m), before + CHART + EXTRA);
        assert_eq!(hit(&m, 50.0, HEADER + ROW + CHART + 5.0), Some(Hit::Row(0)));
    }

    #[test]
    fn axis_holes_and_hover() {
        // 1er décembre 2026, 00:00
        let midnight = 1_796_083_200u64;
        assert_eq!((date(midnight), date(midnight - 1), hour(midnight + 52_500)), ("01/12".into(), "30/11".into(), "14:35".into()));
        let chart = Chart { samples: vec![], start: midnight - 43_200, end: midnight + 43_200, range: 0, local: |t| t };
        let labels: Vec<String> = ticks(&chart).into_iter().map(|t| t.1).collect();
        assert_eq!(labels, ["12:00", "18:00", "01/12", "06:00", "12:00"]);
        let s = |t, p| Sample { t, p };
        assert_eq!(segments(&[s(0, 50), s(600, 50), s(5_000, 49), s(5_600, 49), s(20_000, 48)]), [(0, 2), (2, 4), (4, 5)]);
        let row = Row {
            id: "a".into(), name: "a".into(), kind: Kind::Mouse, percent: 50, estimated: false, offline: false,
            charging: false, line: String::new(), extra: String::new(), status: 0,
        };
        let chart = Chart { samples: vec![s(0, 60), s(500, 55), s(1_000, 50)], start: 0, end: 1_000, range: 0, local: |t| t };
        let m = Model { rows: vec![row], light: false, back: None, style: Style::Solid, expanded: Some(("a".into(), chart)) };
        let area = plot(&m, 0);
        assert_eq!(hit(&m, area.x + area.w * 0.55, area.y + 5.0), Some(Hit::Point(0, 1)));
        assert_eq!(hit(&m, area.x + area.w - 1.0, area.y + 5.0), Some(Hit::Point(0, 2)));
    }

    #[test]
    fn hovering_a_hole_shows_no_value() {
        let s = |t, p| Sample { t, p };
        let row = Row {
            id: "a".into(), name: "a".into(), kind: Kind::Mouse, percent: 40, estimated: false, offline: false,
            charging: false, line: String::new(), extra: String::new(), status: 0,
        };
        // mesures au début, coupure de plusieurs heures, puis une mesure à la fin
        let samples = vec![s(10_000, 60), s(10_600, 59), s(11_200, 58), s(80_000, 42)];
        let chart = Chart { samples, start: 0, end: 86_400, range: 0, local: |t| t };
        assert_eq!(span_label(&chart, 3 * 3_600 + 2_760, 9 * 3_600 + 1_980), "03:46 → 09:33");
        let m = Model { rows: vec![row], light: false, back: None, style: Style::Solid, expanded: Some(("a".into(), chart)) };
        let area = plot(&m, 0);
        let at = |t: f32| hit(&m, area.x + area.w * t / 86_400.0, area.y + 5.0);
        assert_eq!(at(45_000.0), Some(Hit::Gap(0, 3)));
        assert_eq!(at(80_000.0), Some(Hit::Point(0, 3)));
        assert_eq!(at(10_600.0), Some(Hit::Point(0, 1)));
        // avant la première mesure : pas d'étiquette
        assert_eq!(at(2_000.0), Some(Hit::Row(0)));
    }
}
