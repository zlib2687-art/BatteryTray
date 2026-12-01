//! Autonomie et temps de charge estimés. Portage de AutonomyEstimator, LevelTrend et AutonomyRatchet (C#).

use crate::devices::Reading;
use crate::i18n::{t, tf};

const MAX_GAP_MINUTES: f64 = 12.0;
/// Autonomie connue : une mesure n'est retenue qu'après tant de points perdus et d'heures lues…
const LONG_POINTS: f64 = 20.0;
const LONG_HOURS: f64 = 8.0;
/// … et la durée ne descend jamais sous l'autonomie connue divisée par ceci.
const FASTEST: f64 = 1.5;
/// Plus de points perdus entre deux lectures : le micrologiciel se recale, ce n'est pas de la consommation.
const JUMP: u8 = 30;
/// Un changement de niveau ne retire à la durée affichée que sa part, et au plus 15 % de plus.
const STEEPEST: f64 = 0.85;
pub const MAX_LOWER_BOUND_HOURS: f64 = 24.0;
const NOISE: u8 = 2;
/// En décharge, une remontée plus petite est une oscillation de la mesure (tension, capteur), pas une recharge.
const RECHARGE: u8 = 8;
/// Le niveau retenu est le plus haut des dernières lectures : une baisse doit se confirmer.
const CONFIRM: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub t: u64,
    pub p: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Estimate {
    #[default]
    None,
    Pending,
    /// Heures restantes, mesurées.
    Left(f64),
    /// « plus de … »
    AtLeast(f64),
    /// D'après l'autonomie annoncée.
    Rated(f64),
    /// Heures avant charge complète.
    Full(f64),
}

#[derive(Default)]
struct Track {
    id: String,
    discharge: Vec<Sample>,
    charge: Vec<Sample>,
    /// Dernières lectures brutes en décharge (non enregistrées).
    recent: Vec<Sample>,
    rate: Option<f64>,
    charge_rate: Option<f64>,
    /// Dernière durée affichée (niveau, heures, instant) : elle ne remonte jamais en décharge.
    shown: Option<(u8, f64, u64)>,
}

#[derive(Default)]
pub struct Estimator {
    tracks: Vec<Track>,
}

/// Autonomie de référence des modèles connus, tant qu'aucune mesure n'existe.
pub fn rated_hours(name: &str) -> Option<f64> {
    let upper = name.to_uppercase();
    [("PRO X 2", 50.0), ("G502 LIGHTSPEED", 25.0), ("DEATHADDER V4 PRO", 150.0), ("DEATHADDER V3 PRO", 90.0), ("VIPER V3 PRO", 95.0), ("BLACKSHARK V2 PRO", 70.0)]
        .iter()
        .find(|(fragment, _)| upper.contains(fragment))
        .map(|&(_, hours)| hours)
}

fn hours_between(a: u64, b: u64) -> f64 {
    (b as f64 - a as f64) / 3600.0
}

/// Instants où le niveau a changé (placés au milieu entre deux lectures rapprochées) : (heure en s, niveau).
fn crossings(samples: &[Sample], falling: bool) -> Vec<(u64, f64)> {
    let mut out = Vec::new();
    for w in samples.windows(2) {
        let (a, b) = (w[0], w[1]);
        let minutes = hours_between(a.t, b.t) * 60.0;
        if minutes <= 0.0 || minutes > MAX_GAP_MINUTES {
            continue;
        }
        let t = a.t + (b.t - a.t) / 2;
        let steps = if falling { a.p.saturating_sub(b.p) } else { b.p.saturating_sub(a.p) };
        for step in 1..=steps {
            let level = if falling { a.p - step } else { a.p + step };
            out.push((t, f64::from(level)));
        }
    }
    out
}

/// Consommation observée : (points perdus, heures lues, nombre de baisses). Le temps sans lecture (appareil éteint,
/// PC en veille) ne compte pas, ni ce qui a été perdu pendant ce temps.
fn usage(samples: &[Sample]) -> (f64, f64, usize) {
    let (mut points, mut hours, mut drops) = (0.0, 0.0, 0);
    for w in samples.windows(2) {
        let (a, b) = (w[0], w[1]);
        let span = hours_between(a.t, b.t);
        let lost = a.p.saturating_sub(b.p);
        if span <= 0.0 || span * 60.0 > MAX_GAP_MINUTES || lost > JUMP {
            continue;
        }
        points += f64::from(lost);
        hours += span;
        drops += usize::from(lost > 0);
    }
    (points, hours, drops)
}

/// Pente (points par heure) de la droite passant au mieux par les changements.
fn rate(points: &[(u64, f64)], min_points: usize, min_span: f64) -> Option<f64> {
    if points.len() < min_points.max(2) {
        return None;
    }
    let (first, last) = (points[0], points[points.len() - 1]);
    let span = hours_between(first.0, last.0);
    if span < min_span || span <= 0.0 || first.1 == last.1 {
        return None;
    }
    let n = points.len() as f64;
    let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
    for &(t, y) in points {
        let x = hours_between(first.0, t);
        sx += x;
        sy += y;
        sxx += x * x;
        sxy += x * y;
    }
    let denominator = n * sxx - sx * sx;
    if denominator.abs() < 1e-12 {
        return None;
    }
    let slope = (n * sxy - sx * sy) / denominator;
    ((slope < 0.0) == (last.1 < first.1) && slope != 0.0).then_some(slope.abs())
}

fn level_now(last: (u64, f64), per_hour: f64, now: u64, falling: bool) -> f64 {
    let moved = per_hour * hours_between(last.0, now).max(0.0);
    let level = if falling { last.1 + 0.5 - moved } else { last.1 - 0.5 + moved };
    level.clamp(last.1 - 0.5, last.1 + 0.5)
}

fn observed_hours(samples: &[Sample]) -> f64 {
    samples
        .windows(2)
        .map(|w| hours_between(w[0].t, w[1].t))
        .filter(|&h| h > 0.0 && h * 60.0 <= MAX_GAP_MINUTES)
        .sum()
}

fn push(list: &mut Vec<Sample>, sample: Sample, keep_hours: f64) {
    list.retain(|s| s.t <= sample.t); // horloge reculée
    if list.last().is_none_or(|l| sample.t.saturating_sub(l.t) >= 45) {
        list.push(sample);
    }
    list.retain(|s| hours_between(s.t, sample.t) <= keep_hours);
}

fn learn(slot: &mut Option<f64>, solid: f64) {
    *slot = Some(slot.map_or(solid, |old| 0.7 * old + 0.3 * solid));
}

impl Estimator {
    fn track(&mut self, id: &str) -> &mut Track {
        let index = match self.tracks.iter().position(|t| t.id == id) {
            Some(i) => i,
            None => {
                self.tracks.push(Track { id: id.to_string(), ..Default::default() });
                self.tracks.len() - 1
            }
        };
        &mut self.tracks[index]
    }

    /// Mesures pour le graphique : la charge en cours (la courbe monte), sinon la décharge.
    pub fn samples(&self, id: &str) -> Vec<Sample> {
        // la liste de charge est vidée à chaque lecture hors charge
        self.tracks.iter().find(|t| t.id == id).map_or_else(Vec::new, |t| if t.charge.is_empty() { t.discharge.clone() } else { t.charge.clone() })
    }

    /// `rating` : autonomie annoncée (saisie ou connue) pour ce modèle.
    pub fn apply(&mut self, r: &Reading, rating: Option<f64>, now: u64) -> Estimate {
        let track = self.track(&r.id);
        let mut p = r.percent.min(100);
        let plugged = r.charging;
        if plugged {
            track.recent.clear();
        } else {
            track.recent.retain(|s| s.t <= now && hours_between(s.t, now) * 60.0 <= MAX_GAP_MINUTES * CONFIRM as f64);
            if track.recent.last().is_some_and(|s| hours_between(s.t, now) * 60.0 > MAX_GAP_MINUTES) {
                track.recent.clear();
            }
            track.recent.push(Sample { t: now, p });
            if track.recent.len() > CONFIRM {
                track.recent.remove(0);
            }
            p = track.recent.iter().map(|s| s.p).max().unwrap_or(p);
        }
        if let Some(last) = track.discharge.last() {
            if !plugged && p > last.p && p - last.p <= RECHARGE {
                p = last.p;
            }
        }
        if plugged || track.discharge.last().is_some_and(|l| p > l.p) {
            track.discharge.clear();
        }
        push(&mut track.discharge, Sample { t: now, p }, 48.0);

        if plugged {
            track.shown = None;
            return Self::charge(track, p, now);
        }
        track.charge.clear();

        let (lost, hours, drops) = usage(&track.discharge);
        let n = track.discharge.len();
        // vitesse apprise : seulement sur une longue mesure
        if n >= 2 && track.discharge[n - 1].p < track.discharge[n - 2].p && lost >= LONG_POINTS && hours >= LONG_HOURS {
            learn(&mut track.rate, lost / hours);
        }
        let per_hour = match rating {
            // autonomie connue : quelques heures de mesure ne la remplacent pas, et ce qui a été appris sur la durée
            // reste entre « pas plus long qu'annoncé » et « au plus une fois et demie plus court »
            Some(full) => track.rate.map(|v| v.clamp(100.0 / full, FASTEST * 100.0 / full)),
            // inconnue : il faut au moins deux baisses, cinq points et deux heures de lecture
            None => (drops >= 2 && lost >= 5.0 && hours >= 2.0).then(|| lost / hours).or(track.rate),
        };

        let estimate = if let Some(per_hour) = per_hour {
            Estimate::Left(f64::from(p) / per_hour)
        } else if let Some(full) = rating {
            // pas encore de mesure : autonomie annoncée
            Estimate::Rated(f64::from(p) / 100.0 * full)
        } else {
            let read = observed_hours(&track.discharge);
            if drops == 0 && read >= 0.25 {
                Estimate::AtLeast((f64::from(p) * read).min(MAX_LOWER_BOUND_HOURS))
            } else {
                Estimate::Pending
            }
        };
        Self::ratchet(track, estimate, p, now)
    }

    fn charge(track: &mut Track, mut p: u8, now: u64) -> Estimate {
        if let Some(last) = track.charge.last() {
            if hours_between(last.t, now) * 60.0 > MAX_GAP_MINUTES {
                // coupure (PC éteint, appareil débranché sans être lu) : les anciennes mesures fausseraient la pente
                track.charge.clear();
            } else if p < last.p && last.p - p <= NOISE {
                p = last.p; // oscillation : la courbe de charge est gardée
            } else if p < last.p {
                track.charge.clear();
            }
        }
        push(&mut track.charge, Sample { t: now, p }, 12.0);
        if p >= 100 {
            return Estimate::None;
        }
        let points = crossings(&track.charge, false);
        // la charge est rapide : six minutes de montée suffisent pour un premier temps
        let measured = rate(&points, 3, 0.1);
        let n = track.charge.len();
        if n >= 2 && track.charge[n - 1].p > track.charge[n - 2].p {
            if let Some(solid) = rate(&points, 5, 0.5) {
                learn(&mut track.charge_rate, solid);
            }
        }
        match measured.or(track.charge_rate) {
            Some(per_hour) => {
                let level = points.last().map_or(f64::from(p), |&c| level_now(c, per_hour, now, false));
                Estimate::Full(((100.0 - level) / per_hour).max(0.0))
            }
            None => Estimate::Pending,
        }
    }

    /// La durée affichée ne remonte jamais tant que le niveau ne remonte pas.
    /// Le temps qui passe ne la fait baisser que de la valeur d'un point : un appareil au repos, dont le niveau
    /// ne bouge pas, ne doit pas descendre jusqu'à « 1 min ». Quand le niveau baisse, elle ne perd jamais
    /// beaucoup plus que la part des points perdus : pas de « 21 h » suivi de « 2 h » un point plus bas.
    fn ratchet(track: &mut Track, estimate: Estimate, mut p: u8, now: u64) -> Estimate {
        let hours = match estimate {
            Estimate::Left(h) | Estimate::Rated(h) => h,
            other => return other,
        };
        let mut shown = hours;
        let floor = hours * f64::from(p.saturating_sub(1)) / f64::from(p.max(1));
        if let Some((before, previous, at)) = track.shown {
            let gap = hours_between(at, now);
            if p > before.saturating_add(RECHARGE) || !(0.0..=72.0).contains(&gap) {
                // recharge ou très longue absence : on repart de la nouvelle estimation
            } else if p < before {
                let share = previous * f64::from(p) / f64::from(before);
                shown = hours.min(previous).max(share * STEEPEST);
            } else {
                shown = if gap > 1.0 { previous } else { (previous - gap).max(floor).min(previous) };
                p = before;
            }
        }
        track.shown = Some((p, shown, now));
        match estimate {
            Estimate::Rated(_) => Estimate::Rated(shown),
            _ => Estimate::Left(shown),
        }
    }

    pub fn serialize(&self) -> String {
        let mut text = String::new();
        for t in &self.tracks {
            for (kind, list) in [("d", &t.discharge), ("c", &t.charge)] {
                for s in list {
                    text += &format!("{}\t{kind}\t{}\t{}\n", t.id, s.t, s.p);
                }
            }
            for (kind, value) in [("r3", t.rate), ("cr", t.charge_rate)] {
                if let Some(v) = value {
                    text += &format!("{}\t{kind}\t{v}\n", t.id);
                }
            }
            if let Some((p, h, at)) = t.shown {
                text += &format!("{}\ta4\t{p}\t{h}\t{at}\n", t.id);
            }
        }
        text
    }

    /// Les lignes abîmées sont ignorées.
    pub fn parse(text: &str) -> Estimator {
        let mut e = Estimator::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 3 {
                continue;
            }
            let valid = |v: &str| v.parse::<f64>().ok().filter(|x| x.is_finite() && *x >= 0.0);
            let level = |v: &str| v.parse::<u8>().ok().filter(|&p| p <= 100);
            match (f[1], f.len()) {
                ("d" | "c", 4) => {
                    if let (Ok(t), Some(p)) = (f[2].parse(), level(f[3])) {
                        let track = e.track(f[0]);
                        let list = if f[1] == "d" { &mut track.discharge } else { &mut track.charge };
                        list.push(Sample { t, p });
                    }
                }
                ("r3", 3) => e.track(f[0]).rate = valid(f[2]).filter(|&v| v > 0.0 && v <= 1000.0),
                ("cr", 3) => e.track(f[0]).charge_rate = valid(f[2]).filter(|&v| v > 0.0 && v <= 1000.0),
                ("a4", 5) => {
                    if let (Some(p), Some(h), Ok(at)) = (level(f[2]), valid(f[3]), f[4].parse()) {
                        e.track(f[0]).shown = Some((p, h, at));
                    }
                }
                _ => {}
            }
        }
        e
    }
}

/// « 5 h 31 min », « 2 j 5 h », « 40 min ».
pub fn duration(hours: f64) -> String {
    let hours = if hours.is_nan() { 0.0 } else { hours.clamp(0.0, 24.0 * 999.0) };
    let total = ((hours * 60.0).round() as u64).max(1);
    let (d, h, m) = (total / 1440, total % 1440 / 60, total % 60);
    let unit = |value: u64, key| format!("{value} {}", t(key));
    match (d, h, m) {
        (0, 0, m) => unit(m, "unit.min"),
        (0, h, 0) => unit(h, "unit.h"),
        (0, h, m) => format!("{} {}", unit(h, "unit.h"), unit(m, "unit.min")),
        (d, 0, _) => unit(d, "unit.d"),
        (d, h, _) => format!("{} {}", unit(d, "unit.d"), unit(h, "unit.h")),
    }
}

pub fn describe(estimate: Estimate) -> Option<String> {
    Some(match estimate {
        Estimate::None => return None,
        Estimate::Pending => t("autonomy.calculating").into(),
        Estimate::Left(h) if h > 720.0 => tf("autonomy.atLeast", &[&duration(720.0)]),
        Estimate::Left(h) => tf("autonomy.fmt", &[&duration(h)]),
        Estimate::AtLeast(h) => tf("autonomy.atLeast", &[&duration(h)]),
        Estimate::Rated(h) => format!("{} {}", tf("autonomy.fmt", &[&duration(h)]), t("autonomy.rated")),
        Estimate::Full(h) => tf("charge.eta", &[&duration(h)]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::Kind;

    fn reading(percent: u8, charging: bool) -> Reading {
        Reading { id: "a".into(), name: "A".into(), kind: Kind::Mouse, percent, charging, estimated: false, pointer: Default::default(), usb: None }
    }

    #[test]
    fn steady_discharge_is_measured_and_never_rises() {
        let mut e = Estimator::default();
        let mut previous = f64::MAX;
        let mut measured = false;
        for step in 0..120u64 {
            // un point toutes les 20 min : 3 points par heure
            let level = 80 - (step / 10) as u8;
            if let Estimate::Left(h) = e.apply(&reading(level, false), None, step * 120) {
                measured = true;
                assert!(h <= previous + 1e-9, "la durée remonte : {previous} -> {h}");
                previous = h;
            }
        }
        assert!(measured);
        assert!((previous - 23.0).abs() < 2.0, "{previous}");
    }

    #[test]
    fn rating_used_before_any_measure() {
        let mut e = Estimator::default();
        assert_eq!(e.apply(&reading(50, false), Some(50.0), 0), Estimate::Rated(25.0));
        assert_eq!(rated_hours("Razer DeathAdder V4 Pro"), Some(150.0));
    }

    #[test]
    fn idle_device_does_not_count_down_to_zero() {
        // appareil allumé mais au repos : le niveau reste à 49 % pendant 60 h
        let mut e = Estimator::default();
        let mut last = Estimate::None;
        let mut previous = f64::MAX;
        for step in 0..1800u64 {
            last = e.apply(&reading(49, false), Some(50.0), step * 120);
            let Estimate::Rated(h) = last else { panic!("{last:?}") };
            assert!(h <= previous + 1e-9, "la durée remonte : {previous} -> {h}");
            previous = h;
        }
        assert!(matches!(last, Estimate::Rated(h) if h >= 23.9 && h <= 24.5), "{last:?}");
    }

    #[test]
    fn stuck_value_from_old_versions_is_forgotten() {
        let mut e = Estimator::parse("a\ta\t49\t0\t1000\n");
        assert_eq!(e.apply(&reading(49, false), Some(50.0), 1120), Estimate::Rated(24.5));
    }

    #[test]
    fn never_longer_than_rated() {
        // 1 point toutes les 5 h pour un appareil annoncé 50 h (2 points par heure)
        let mut e = Estimator::default();
        for step in 0..900u64 {
            let level = 60 - (step / 150) as u8;
            let estimate = e.apply(&reading(level, false), Some(50.0), step * 120);
            let (Estimate::Left(h) | Estimate::Rated(h)) = estimate else { panic!("{estimate:?}") };
            assert!(h <= f64::from(level) * 0.5 + 0.5, "{level} % : {h} h");
        }
    }

    #[test]
    fn time_switched_off_is_not_counted() {
        // 3 points par heure, mais éteint 8 h après chaque heure d'usage
        let mut e = Estimator::default();
        let (mut now, mut last) = (0u64, Estimate::None);
        for session in 0..6u64 {
            // une baisse est confirmée en quelques minutes : l'appareil reste lu après la dernière
            for step in 0..=33u64 {
                last = e.apply(&reading(80 - (session * 3 + step / 10) as u8, false), None, now + step * 120);
            }
            now += 3600 + 8 * 3600;
        }
        assert!(matches!(last, Estimate::Left(h) if h < 28.0), "{last:?}");
    }

    fn hours_of(estimate: Estimate) -> f64 {
        match estimate {
            Estimate::Left(h) | Estimate::Rated(h) => h,
            other => panic!("{other:?}"),
        }
    }

    /// Lectures toutes les 2 min : chaque palier (niveau, minutes) à la suite. Rend la durée après chaque lecture.
    fn play(rating: Option<f64>, steps: &[(u8, u64)]) -> Vec<(u8, Estimate)> {
        let (mut e, mut now, mut out) = (Estimator::default(), 0, Vec::new());
        for &(level, minutes) in steps {
            for _ in 0..minutes / 2 {
                out.push((level, e.apply(&reading(level, false), rating, now)));
                now += 120;
            }
        }
        out
    }

    #[test]
    fn a_quick_drop_does_not_collapse_the_duration() {
        // casque annoncé 50 h : le niveau perd quelques points d'un coup, puis 1 point
        let out = play(Some(50.0), &[(46, 10), (43, 20), (40, 20), (39, 10)]);
        let at = |level| hours_of(out.iter().rev().find(|o| o.0 == level).unwrap().1);
        assert!(at(40) > 10.0, "{}", at(40));
        assert!(at(39) >= at(40) * 0.8, "40 % : {} h, 39 % : {} h", at(40), at(39));
    }

    #[test]
    fn one_reading_never_cuts_the_duration_sharply() {
        // longue période calme puis chute brutale, avec et sans autonomie annoncée
        for rating in [Some(50.0), None] {
            let out = play(rating, &[(60, 60), (59, 60), (58, 60), (57, 60), (56, 4), (50, 4), (49, 4), (48, 4)]);
            let shown: Vec<(u8, f64)> = out.iter().filter_map(|&(p, e)| matches!(e, Estimate::Left(_) | Estimate::Rated(_)).then(|| (p, hours_of(e)))).collect();
            for w in shown.windows(2) {
                let proportional = w[0].1 * f64::from(w[1].0) / f64::from(w[0].0);
                assert!(w[1].1 >= proportional * 0.84 - 0.05, "{rating:?} : {w:?}");
            }
        }
    }

    #[test]
    fn a_short_measure_never_replaces_the_rating() {
        // cas constaté : casque annoncé 50 h à 38 %, beaucoup de points perdus en deux heures ; G HUB disait 19 h
        let steps: Vec<(u8, u64)> = (38..=68).rev().map(|p| (p, 4)).collect();
        let h = hours_of(play(Some(50.0), &steps).last().unwrap().1);
        assert!(h > 17.0 && h <= 19.5, "{h}");
    }

    #[test]
    fn a_long_measure_shortens_by_a_third_at_most() {
        // 6 points par heure pendant 10 h pour un appareil annoncé 50 h (2 par heure)
        let steps: Vec<(u8, u64)> = (30..=90).rev().map(|p| (p, 10)).collect();
        let h = hours_of(play(Some(50.0), &steps).last().unwrap().1);
        assert!((9.5..13.0).contains(&h), "{h}");
    }

    #[test]
    fn an_unknown_device_is_still_measured() {
        // 10 points par heure pendant 5 h, aucune autonomie connue
        let steps: Vec<(u8, u64)> = (30..=80).rev().map(|p| (p, 6)).collect();
        let h = hours_of(play(None, &steps).last().unwrap().1);
        assert!((2.5..3.8).contains(&h), "{h}");
    }

    #[test]
    fn coarse_levels_are_still_measured() {
        // manette ou casque qui ne donne que 100, 75, 50 %
        let out = play(None, &[(100, 180), (75, 180), (50, 180)]);
        let h = hours_of(out.last().unwrap().1);
        assert!((4.0..11.0).contains(&h), "{h}");
    }

    /// Pourcentage qui oscille de `noise` points autour d'une baisse régulière : durée affichée / durée vraie.
    fn noisy(rating: Option<f64>, per_hour: f64, noise: u64, seed: u64) -> f64 {
        let (mut e, mut random, mut level, mut ratio) = (Estimator::default(), seed * 2_654_435_761, 90.0f64, 0.0);
        for i in 0..480u64 {
            level -= per_hour / 30.0;
            if level < 10.0 {
                break;
            }
            random = random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            let p = (level.round() as i64 + ((random >> 33) % (2 * noise + 1)) as i64 - noise as i64).clamp(0, 100) as u8;
            if let Estimate::Left(h) | Estimate::Rated(h) = e.apply(&reading(p, false), rating, i * 120) {
                ratio = h / (level / per_hour);
            }
        }
        ratio
    }

    #[test]
    fn jittery_levels_are_not_taken_for_recharges() {
        for seed in 1..=5 {
            for (rating, per_hour, noise) in [(None, 2.0, 2), (None, 3.0, 4), (Some(25.0), 4.0, 4), (Some(50.0), 2.0, 2)] {
                let ratio = noisy(rating, per_hour, noise, seed);
                assert!((0.6..1.6).contains(&ratio), "{rating:?} bruit {noise} essai {seed} : {ratio}");
            }
        }
    }

    #[test]
    fn charge_time() {
        let mut e = Estimator::default();
        let mut last = Estimate::None;
        for step in 0..40u64 {
            last = e.apply(&reading(50 + (step / 4) as u8, true), None, step * 120);
        }
        assert!(matches!(last, Estimate::Full(h) if h > 4.0 && h < 7.0), "{last:?}");
    }

    #[test]
    fn charge_time_shows_within_ten_minutes() {
        // 1 point toutes les 2 min : 50 % restants prennent 100 min
        let mut e = Estimator::default();
        let mut last = Estimate::None;
        for step in 0..=10u64 {
            last = e.apply(&reading(45 + (step / 2) as u8, true), None, step * 60);
        }
        assert!(matches!(last, Estimate::Full(h) if h > 1.4 && h < 2.0), "{last:?}");
    }

    #[test]
    fn graph_rises_while_charging() {
        let mut e = Estimator::default();
        e.apply(&reading(40, false), None, 0);
        for (i, level) in [40u8, 45, 44, 52, 60].into_iter().enumerate() {
            e.apply(&reading(level, true), None, 120 * (i as u64 + 1));
        }
        let levels: Vec<u8> = e.samples("a").iter().map(|s| s.p).collect();
        assert_eq!(levels, [40, 45, 45, 52, 60]);
        // débranché : le graphique revient à la décharge
        e.apply(&reading(60, false), None, 720);
        e.apply(&reading(59, false), None, 840);
        assert!(e.samples("a").windows(2).all(|w| w[1].p <= w[0].p));
    }

    #[test]
    fn charge_after_a_break_is_measured_afresh() {
        let mut e = Estimator::default();
        // dix minutes de charge, PC éteint huit heures, puis la charge reprend plus haut
        for step in 0..=5u64 {
            e.apply(&reading(20 + step as u8, true), None, step * 120);
        }
        let mut last = Estimate::None;
        for step in 0..=10u64 {
            last = e.apply(&reading(40 + (step / 2) as u8, true), None, 30_000 + step * 60);
        }
        // 1 point toutes les 2 min : 55 % restants en moins de 2 h 15, pas en une dizaine d'heures
        assert!(matches!(last, Estimate::Full(h) if h < 2.25), "{last:?}");
    }

    #[test]
    fn clock_set_back_does_not_freeze_the_measures() {
        let mut e = Estimator::default();
        e.apply(&reading(80, false), None, 10_000_000);
        e.apply(&reading(79, false), None, 1_000);
        e.apply(&reading(78, false), None, 1_200);
        // la mesure « du futur » est oubliée ; la baisse à 78 n'est pas encore confirmée
        assert_eq!(e.samples("a").iter().map(|s| s.p).collect::<Vec<_>>(), [79, 79]);
    }

    #[test]
    fn saved_and_reloaded() {
        let mut e = Estimator::default();
        e.apply(&reading(50, false), Some(50.0), 100);
        let back = Estimator::parse(&e.serialize());
        assert_eq!(back.samples("a"), e.samples("a"));
        assert_eq!(back.serialize(), e.serialize());
        assert_eq!(Estimator::parse("abîmé\na\td\tx\ty\na\tr3\tNaN").samples("a"), vec![]);
    }

    #[test]
    fn durations() {
        assert_eq!(duration(5.0 + 31.0 / 60.0), "5 h 31 min");
        assert_eq!(duration(53.0), "2 j 5 h");
        assert_eq!(duration(f64::NAN), "1 min");
    }
}
