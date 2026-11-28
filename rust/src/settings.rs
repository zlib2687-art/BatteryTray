//! Réglages de l'utilisateur, un par ligne dans %AppData%\BatteryTrayRust\reglages.tsv.

pub const POLL_CHOICES: [u32; 4] = [1, 2, 5, 10];
pub const SCALE_CHOICES: [u32; 4] = [85, 100, 125, 150];
/// Thèmes du panneau : clé du texte de chacun.
/// « automatique » suit la couleur de la barre des tâches.
pub const THEMES: [&str; 4] = ["ui.auto", "theme.dark", "theme.light", "theme.clear"];
/// Couleurs au choix par appareil (0xRRGGBB, pour fond sombre) ; le réglage 0 = automatique.
pub const COLORS: [u32; 8] = [0x00B8FC, 0x44D62C, 0xFF4D4D, 0xFF9500, 0xFFD60A, 0xB57BFF, 0xFF6FB5, 0x2ED9C3];

/// Couleur choisie, assombrie sur fond clair ; `None` = automatique.
pub fn color_of(choice: u8, light: bool) -> Option<u32> {
    let rgb = *COLORS.get(usize::from(choice).checked_sub(1)?)?;
    let shade = |shift: u32| (((rgb >> shift) & 0xFF) * if light { 62 } else { 100 } / 100) << shift;
    Some(shade(16) | shade(8) | shade(0))
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pref {
    pub id: String,
    pub hidden: bool,
    /// Vide = nom d'origine.
    pub name: String,
    /// 0 = seuil par défaut.
    pub low: u8,
    /// 0 = autonomie connue ou mesurée.
    pub rated: u32,
    /// 0 = automatique, sinon rang dans `COLORS` à partir de 1.
    pub color: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Code de langue ; vide = langue de Windows.
    pub language: String,
    pub poll_minutes: u32,
    pub scale: u32,
    pub brand_colors: bool,
    pub orange_below: u8,
    pub red_below: u8,
    pub notify_low: bool,
    pub notify_full: bool,
    pub low_threshold: u8,
    /// Temps restant à la place du pourcentage sur l'icône.
    pub icon_time: bool,
    pub icon_ring: bool,
    /// Thème du panneau, rang dans `THEMES`.
    pub theme: u8,
    /// Dans l'ordre d'affichage.
    pub devices: Vec<Pref>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: String::new(),
            poll_minutes: 2,
            scale: 100,
            brand_colors: true,
            orange_below: 40,
            red_below: 15,
            notify_low: true,
            notify_full: true,
            low_threshold: 20,
            icon_time: false,
            icon_ring: true,
            theme: 0,
            devices: Vec::new(),
        }
    }
}

impl Settings {
    pub fn pref(&self, id: &str) -> Pref {
        self.devices.iter().find(|d| d.id == id).cloned().unwrap_or_else(|| Pref { id: id.into(), ..Default::default() })
    }

    /// Ajoute les appareils nouveaux à la fin de l'ordre. Vrai si la liste a changé.
    pub fn remember<'a>(&mut self, ids: impl Iterator<Item = &'a str>) -> bool {
        let mut changed = false;
        for id in ids {
            if !self.devices.iter().any(|d| d.id == id) {
                self.devices.push(Pref { id: id.into(), ..Default::default() });
                changed = true;
            }
        }
        changed
    }

    /// Ramène toute valeur absurde dans ses bornes.
    pub fn normalize(&mut self) {
        if !crate::strings::LANGUAGES.iter().any(|l| l.0 == self.language) {
            self.language.clear();
        }
        self.theme = self.theme.min(THEMES.len() as u8 - 1);
        self.poll_minutes = self.poll_minutes.clamp(1, 60);
        self.scale = self.scale.clamp(70, 200);
        self.orange_below = self.orange_below.clamp(2, 100);
        self.red_below = self.red_below.clamp(1, self.orange_below - 1);
        self.low_threshold = self.low_threshold.clamp(1, 99);
        for d in &mut self.devices {
            d.low = d.low.min(99);
            d.rated = d.rated.min(9999);
            d.color = d.color.min(COLORS.len() as u8);
            d.name = d.name.chars().filter(|c| !c.is_control()).take(40).collect();
        }
    }

    pub fn serialize(&self) -> String {
        let mut text = format!(
            "poll\t{}\nscale\t{}\nbrand\t{}\norange\t{}\nred\t{}\nnotify_low\t{}\nnotify_full\t{}\nlow\t{}\n",
            self.poll_minutes,
            self.scale,
            self.brand_colors as u8,
            self.orange_below,
            self.red_below,
            self.notify_low as u8,
            self.notify_full as u8,
            self.low_threshold
        );
        text += &format!("lang\t{}\n", self.language);
        text += &format!("icon_time\t{}\nring\t{}\npanel_theme\t{}\n", self.icon_time as u8, self.icon_ring as u8, self.theme);
        for d in &self.devices {
            let name: String = d.name.chars().filter(|c| !c.is_control()).collect();
            text += &format!("device\t{}\t{}\t{}\t{}\t{}\t{}\n", d.id, d.hidden as u8, name, d.low, d.rated, d.color);
        }
        text
    }

    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if (f.len() == 6 || f.len() == 7) && f[0] == "device" {
                s.devices.push(Pref {
                    id: f[1].into(),
                    hidden: f[2] == "1",
                    name: f[3].into(),
                    low: f[4].parse().unwrap_or(0),
                    rated: f[5].parse().unwrap_or(0),
                    color: f.get(6).and_then(|v| v.parse().ok()).unwrap_or(0),
                });
                continue;
            }
            let Some((key, value)) = line.split_once('\t') else { continue };
            if key == "lang" {
                s.language = value.into();
                continue;
            }
            let Ok(n) = value.parse::<u32>() else { continue };
            let small = n.min(255) as u8;
            match key {
                "poll" => s.poll_minutes = n,
                "scale" => s.scale = n,
                "brand" => s.brand_colors = n == 1,
                "orange" => s.orange_below = small,
                "red" => s.red_below = small,
                "notify_low" => s.notify_low = n == 1,
                "notify_full" => s.notify_full = n == 1,
                "low" => s.low_threshold = small,
                "icon_time" => s.icon_time = n == 1,
                "ring" => s.icon_ring = n == 1,
                "panel_theme" => s.theme = small,
                // versions 0.20 et 0.21 : sombre et clair gardés, transparent renuméroté, le reste redevient automatique
                "theme" => s.theme = match n { 1 | 2 => small, 6 => 3, _ => 0 },
                _ => {}
            }
        }
        s.normalize();
        s
    }
}

pub fn write_atomic(file: &str, text: &str) {
    let dir = crate::state::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let temp = dir.join(format!("{file}.tmp"));
    if std::fs::write(&temp, text).is_ok() {
        let _ = std::fs::rename(temp, dir.join(file));
    }
}

pub fn read(file: &str) -> String {
    std::fs::read_to_string(crate::state::data_dir().join(file)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut s = Settings { scale: 125, brand_colors: false, language: "ar-TN".into(), icon_ring: true, theme: 3, ..Default::default() };
        s.devices.push(Pref { id: "a".into(), hidden: true, name: "Ma souris".into(), low: 30, rated: 80, color: 3 });
        assert_eq!(Settings::parse(&s.serialize()), s);
        let old = |n: u32| Settings::parse(&format!("theme\t{n}")).theme;
        assert_eq!([old(1), old(2), old(3), old(4), old(5), old(6)], [1, 2, 0, 0, 0, 3]);
        assert_eq!(Settings::parse("panel_theme\t200").theme, 3);
        // réglage absent : anneau actif ; refus enregistré : respecté
        assert!(Settings::parse("").icon_ring && !Settings::parse("ring\t0").icon_ring);
        // réglages d'une version précédente, sans couleur
        assert_eq!(Settings::parse("device\ta\t0\t\t0\t0").devices[0].color, 0);
        assert_eq!((color_of(0, false), color_of(1, false), color_of(9, false)), (None, Some(0x00B8FC), None));
    }

    #[test]
    fn absurd_values_are_repaired() {
        let s = Settings::parse("poll\t100000\norange\t0\nred\t90\nlow\t0\nn'importe quoi");
        assert_eq!((s.poll_minutes, s.orange_below, s.red_below, s.low_threshold), (60, 2, 1, 1));
    }
}
