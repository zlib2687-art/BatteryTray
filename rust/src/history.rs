//! Historique des niveaux sur 30 jours, pour le graphique (charge et décharge).

use crate::autonomy::Sample;

/// Durées proposées pour le graphique, en jours.
pub const CHART_DAYS: [u32; 3] = [1, 7, 30];
const DAY: u64 = 86_400;
const KEEP: u64 = 30 * DAY;
/// Sans changement de niveau, un point toutes les 10 minutes suffit.
const EVERY: u64 = 600;
/// Plus de 15 minutes sans lecture : le PC ou l'appareil était éteint (l'intervalle le plus long est de 10 minutes).
pub const OFF: u64 = 900;

#[derive(Default)]
pub struct History {
    devices: Vec<(String, Vec<Sample>)>,
}

impl History {
    fn list(&mut self, id: &str) -> &mut Vec<Sample> {
        let index = self.devices.iter().position(|d| d.0 == id).unwrap_or_else(|| {
            self.devices.push((id.to_string(), Vec::new()));
            self.devices.len() - 1
        });
        &mut self.devices[index].1
    }

    /// Reprend les mesures déjà connues d'un appareil sans historique (première version qui en garde un).
    pub fn seed(&mut self, id: &str, samples: Vec<Sample>) {
        let list = self.list(id);
        if list.is_empty() {
            *list = samples;
        }
    }

    pub fn record(&mut self, id: &str, p: u8, now: u64) {
        let p = p.min(100);
        let list = self.list(id);
        list.retain(|s| s.t <= now); // horloge reculée
        match list.len().checked_sub(1) {
            None => list.push(Sample { t: now, p }),
            Some(end) => {
                let last = list[end];
                if p == last.p && now - last.t <= OFF && end > 0 && list[end - 1].p == p && now - list[end - 1].t <= EVERY {
                    // niveau inchangé : le dernier point avance jusqu'à maintenant
                    list[end].t = now;
                } else if p != last.p && now - last.t < 60 {
                    // deux changements en moins d'une minute : le suivant sera pris
                } else if now > last.t {
                    list.push(Sample { t: now, p });
                }
            }
        }
        list.retain(|s| s.t + KEEP >= now);
    }

    /// Mesures des `days` derniers jours ; `current` (appareil en ligne) les termine à l'instant présent.
    pub fn window(&self, id: &str, days: u32, now: u64, current: Option<u8>) -> Vec<Sample> {
        let start = now.saturating_sub(u64::from(days) * DAY);
        let Some((_, list)) = self.devices.iter().find(|d| d.0 == id) else { return Vec::new() };
        let mut out: Vec<Sample> = list.iter().copied().filter(|s| s.t >= start && s.t <= now).collect();
        if let Some(p) = current {
            if out.last().is_some_and(|l| l.t < now) {
                out.push(Sample { t: now, p: p.min(100) });
            }
        }
        out
    }

    pub fn serialize(&self, now: u64) -> String {
        let mut text = String::new();
        for (id, list) in &self.devices {
            for s in list.iter().filter(|s| s.t + KEEP >= now) {
                text += &format!("{id}\t{}\t{}\n", s.t, s.p);
            }
        }
        text
    }

    /// Les lignes abîmées sont ignorées.
    pub fn parse(text: &str) -> History {
        let mut h = History::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if let [id, t, p] = f[..] {
                if let (Ok(t), Some(p)) = (t.parse(), p.parse::<u8>().ok().filter(|&p| p <= 100)) {
                    h.list(id).push(Sample { t, p });
                }
            }
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_days_kept_and_windows_cut() {
        let mut h = History::default();
        let now = 100 * DAY;
        // un relevé toutes les 2 min pendant 40 jours, niveau fixe
        for i in 0..40 * 720u64 {
            h.record("a", 50, now - 40 * DAY + i * 120);
        }
        let count = |days| h.window("a", days, now, Some(50)).len();
        // niveau fixe : un point toutes les 10 à 12 minutes
        assert!((120..=150).contains(&count(1)), "{}", count(1));
        assert!((840..=1_020).contains(&count(7)), "{}", count(7));
        assert!((3_600..=4_340).contains(&count(30)), "{}", count(30));
        let all = h.window("a", 30, now, Some(50));
        assert!(all.windows(2).all(|w| w[1].t - w[0].t <= OFF), "trou alors que tout était allumé");
        let back = History::parse(&h.serialize(now));
        assert_eq!(back.window("a", 30, now, Some(50)), all);
        assert!(History::parse("abîmé\na\tx\t1\na\t5\t200").window("a", 30, 10, None).is_empty());
    }

    #[test]
    fn clock_set_back_does_not_freeze_the_history() {
        let mut h = History::default();
        h.record("a", 80, 10_000_000);
        h.record("a", 79, 1_000);
        assert_eq!(h.window("a", 1, 1_000, None), [Sample { t: 1_000, p: 79 }]);
    }

    #[test]
    fn switched_off_time_leaves_a_hole() {
        let mut h = History::default();
        // une heure allumé, deux heures éteint, puis de nouveau allumé, niveau inchangé
        for t in (0..=3_600).step_by(120).chain((10_800..=11_400).step_by(120)) {
            h.record("a", 60, 1_000_000 + t);
        }
        let list = h.window("a", 1, 1_011_400, None);
        let holes: Vec<(u64, u64)> = list.windows(2).filter(|w| w[1].t - w[0].t > OFF).map(|w| (w[0].t - 1_000_000, w[1].t - 1_000_000)).collect();
        assert_eq!(holes, [(3_600, 10_800)]);
    }

    #[test]
    fn changes_recorded_and_seed_only_once() {
        let mut h = History::default();
        h.seed("a", vec![Sample { t: 100, p: 80 }]);
        h.seed("a", vec![Sample { t: 5, p: 5 }]);
        h.record("a", 79, 161);
        h.record("a", 79, 220);
        h.record("a", 79, 340);
        assert_eq!(h.window("a", 1, 400, Some(78)), [Sample { t: 100, p: 80 }, Sample { t: 161, p: 79 }, Sample { t: 340, p: 79 }, Sample { t: 400, p: 78 }]);
        // hors ligne : rien n'est ajouté à la fin
        assert_eq!(h.window("a", 1, 400, None).last(), Some(&Sample { t: 340, p: 79 }));
    }
}
