//! Fenêtre de paramètres à quatre pages. Rien n'est appliqué avant « OK ».

use crate::devices::{chosen_kind, Kind, KINDS};
use crate::gfx::{rect, theme, Align, Canvas, Rect, Theme};
use crate::i18n::{t, tf};
use crate::strings::LANGUAGES;
use crate::settings::{color_of, Settings, COLORS, POLL_CHOICES, SCALE_CHOICES, THEMES};

pub const WIDTH: f32 = 720.0;
pub const HEIGHT: f32 = 640.0;
const NAV: f32 = 196.0;
const LEFT: f32 = NAV + 20.0;
const CARD: f32 = WIDTH - LEFT - 20.0;
/// Liste des langues : « Windows » puis les langues traduites.
const CHOICES: usize = LANGUAGES.len() + 1;
const VISIBLE: usize = 10;
/// Appareils par page.
const PER_PAGE: usize = 4;
const ITEM: f32 = 28.0;
const PAGES: [(char, &str); 4] = [('\u{E713}', "set.general"), ('\u{E7F4}', "set.display"), ('\u{EA8F}', "set.notifs"), ('\u{E772}', "set.devices")];

pub struct Known {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub usb: Option<(u16, u16)>,
}

/// Copie de travail des réglages, tant que la fenêtre est ouverte.
pub struct Draft {
    pub settings: Settings,
    pub startup: bool,
    pub known: Vec<Known>,
    pub page: usize,
    pub selected: usize,
    pub editing: bool,
    /// Liste des langues ouverte : rang du premier choix affiché.
    pub list: Option<usize>,
    /// Liste des thèmes ouverte.
    pub themes: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field {
    Poll,
    Scale,
    Orange,
    Red,
    Low,
    DeviceLow,
    Rated,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Toggle {
    Startup,
    Brand,
    NotifyLow,
    NotifyFull,
    Shown,
    IconTime,
    IconRing,
    IconWhite,
    Tooltip,
    G435,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Page(usize),
    OpenLanguages,
    OpenThemes,
    Theme(u8),
    /// `None` = langue de Windows.
    Language(Option<usize>),
    Flip(Toggle),
    Step(Field, i32),
    Select(usize),
    /// Couleur de l\'appareil choisi (0 = automatique).
    Color(u8),
    /// Pictogramme de l'appareil choisi (0 = automatique).
    Icon(u8),
    /// Couleur d'un appareil en charge (0 = vert).
    ChargeColor(u8),
    EditName,
    Move(i32),
    /// Ne plus interroger l'appareil choisi, ou l'interroger à nouveau.
    Skip,
    Ok,
    Cancel,
}

impl Draft {
    /// Index dans `settings.devices` des appareils connus, dans l'ordre choisi.
    fn listed(&self) -> Vec<usize> {
        (0..self.settings.devices.len()).filter(|&i| self.known.iter().any(|k| k.id == self.settings.devices[i].id)).collect()
    }

    fn current(&self) -> Option<usize> {
        self.listed().get(self.selected).copied()
    }

    /// Rang de la langue choisie dans la liste (0 = Windows).
    fn language_slot(&self) -> usize {
        LANGUAGES.iter().position(|l| l.0 == self.settings.language).map_or(0, |i| i + 1)
    }

    /// Molette sur la liste ouverte ; vrai si l'affichage change.
    pub fn scroll(&mut self, by: i32) -> bool {
        let Some(first) = self.list else { return false };
        let next = (first as i32 + by).clamp(0, (CHOICES - VISIBLE) as i32) as usize;
        self.list = Some(next);
        next != first
    }

    /// Applique un clic. `Some(true)` : valider et fermer ; `Some(false)` : annuler.
    pub fn act(&mut self, action: Action) -> Option<bool> {
        if action != Action::EditName {
            self.editing = false;
        }
        if action != Action::OpenLanguages {
            self.list = None;
        }
        if action != Action::OpenThemes {
            self.themes = false;
        }
        match action {
            Action::Ok => return Some(true),
            Action::Cancel => return Some(false),
            Action::Page(p) => self.page = p,
            Action::OpenLanguages => {
                // ouverte sur la langue en cours
                let first = self.language_slot().saturating_sub(VISIBLE / 2).min(CHOICES - VISIBLE);
                self.list = self.list.is_none().then_some(first);
            }
            Action::OpenThemes => self.themes = !self.themes,
            Action::Theme(choice) => self.settings.theme = choice,
            Action::Language(i) => self.settings.language = i.map_or_else(String::new, |i| LANGUAGES[i].0.into()),
            Action::Select(i) => self.selected = i,
            Action::Color(choice) => {
                if let Some(i) = self.current() {
                    self.settings.devices[i].color = choice;
                }
            }
            Action::ChargeColor(choice) => self.settings.charge_color = choice,
            Action::Icon(choice) => {
                if let Some(i) = self.current() {
                    self.settings.devices[i].icon = choice;
                }
            }
            Action::EditName => self.editing = true,
            Action::Skip => {
                if let Some(i) = self.current() {
                    let id = &self.settings.devices[i].id;
                    let usb = self.known.iter().find(|k| &k.id == id).and_then(|k| k.usb);
                    let skip = &mut self.settings.devices[i].skip;
                    *skip = if skip.is_some() { None } else { usb };
                }
            }
            Action::Move(by) => {
                let listed = self.listed();
                let to = self.selected as i32 + by;
                if to >= 0 && (to as usize) < listed.len() {
                    self.settings.devices.swap(listed[self.selected], listed[to as usize]);
                    self.selected = to as usize;
                }
            }
            Action::Flip(t) => match t {
                Toggle::Startup => self.startup = !self.startup,
                Toggle::Brand => self.settings.brand_colors = !self.settings.brand_colors,
                Toggle::NotifyLow => self.settings.notify_low = !self.settings.notify_low,
                Toggle::NotifyFull => self.settings.notify_full = !self.settings.notify_full,
                Toggle::IconTime => self.settings.icon_time = !self.settings.icon_time,
                Toggle::IconRing => self.settings.icon_ring = !self.settings.icon_ring,
                Toggle::IconWhite => self.settings.icon_white = !self.settings.icon_white,
                Toggle::Tooltip => self.settings.tooltip = !self.settings.tooltip,
                Toggle::G435 => self.settings.g435_acb = !self.settings.g435_acb,
                Toggle::Shown => {
                    if let Some(i) = self.current() {
                        self.settings.devices[i].hidden = !self.settings.devices[i].hidden;
                    }
                }
            },
            Action::Step(field, by) => self.step(field, by),
        }
        None
    }

    fn step(&mut self, field: Field, by: i32) {
        let device = self.current();
        let s = &mut self.settings;
        let add = |v: u32, by: i32, min: u32, max: u32| (v as i64 + i64::from(by)).clamp(i64::from(min), i64::from(max)) as u32;
        let next = |choices: &[u32], value: u32| {
            let i = choices.iter().position(|&c| c >= value).unwrap_or(choices.len() - 1) as i32;
            choices[(i + by).clamp(0, choices.len() as i32 - 1) as usize]
        };
        match field {
            Field::Poll => s.poll_minutes = next(&POLL_CHOICES, s.poll_minutes),
            Field::Scale => s.scale = next(&SCALE_CHOICES, s.scale),
            Field::Orange => s.orange_below = add(s.orange_below.into(), by * 5, u32::from(s.red_below) + 1, 100) as u8,
            Field::Red => s.red_below = add(s.red_below.into(), by * 5, 1, u32::from(s.orange_below) - 1) as u8,
            Field::Low => s.low_threshold = add(s.low_threshold.into(), by * 5, 5, 95) as u8,
            Field::DeviceLow => {
                if let Some(i) = device {
                    s.devices[i].low = add(s.devices[i].low.into(), by * 5, 0, 95) as u8;
                }
            }
            Field::Rated => {
                if let Some(i) = device {
                    s.devices[i].rated = add(s.devices[i].rated, by * 5, 0, 500);
                }
            }
        }
    }

    /// Saisie du nom : `\u{8}` efface.
    pub fn type_char(&mut self, c: char) {
        if !self.editing {
            return;
        }
        let Some(i) = self.current() else { return };
        let name = &mut self.settings.devices[i].name;
        if c == '\u{8}' {
            name.pop();
        } else if !c.is_control() && name.chars().count() < 40 {
            name.push(c);
        }
    }
}

type Zones = Vec<(Rect, Action)>;

fn tint(color: u32, amount: u32) -> u32 {
    (color & 0x00FF_FFFF) | (amount << 24)
}

fn button(c: &Canvas, t: &Theme, zones: &mut Zones, r: Rect, label: &str, primary: bool, action: Action) {
    c.fill(r, 9.0, if primary { t.accent } else { t.card });
    if !primary {
        c.stroke(r, 9.0, t.border, 1.0);
    }
    c.strong(r, label, 12.5, if primary { t.on_accent } else { t.text }, Align::Center);
    zones.push((r, action));
}

/// Carte d'un réglage ; renvoie son rectangle.
fn row(c: &Canvas, t: &Theme, y: f32, label: &str) -> Rect {
    let r = rect(LEFT, y, CARD, 44.0);
    c.fill(r, 11.0, t.card);
    c.stroke(r, 11.0, t.border, 1.0);
    c.text(rect(r.x + 16.0, r.y, 270.0, r.h), label, 13.0, t.text, Align::Left);
    r
}

/// Interrupteur : la position et la couleur disent l'état.
fn toggle(c: &Canvas, t: &Theme, zones: &mut Zones, y: f32, label: &str, on: bool, which: Toggle) {
    let r = row(c, t, y, label);
    let track = rect(r.x + r.w - 60.0, r.y + 10.0, 44.0, 24.0);
    c.fill(track, 12.0, if on { t.accent } else { tint(t.sub, 0x50) });
    let knob = if on { track.x + 23.0 } else { track.x + 3.0 };
    c.fill(rect(knob, track.y + 3.0, 18.0, 18.0), 9.0, 0xFFFFFFFF);
    zones.push((r, Action::Flip(which)));
}

fn stepper(c: &Canvas, t: &Theme, zones: &mut Zones, y: f32, label: &str, value: &str, field: Field) {
    let r = row(c, t, y, label);
    let pill = rect(r.x + r.w - 190.0, r.y + 7.0, 178.0, 30.0);
    c.fill(pill, 9.0, tint(t.sub, 0x1C));
    for (x, symbol, by) in [(pill.x, "−", -1), (pill.x + pill.w - 32.0, "+", 1)] {
        let b = rect(x, pill.y, 32.0, 30.0);
        c.text(b, symbol, 17.0, t.accent, Align::Center);
        zones.push((b, Action::Step(field, by)));
    }
    c.strong(rect(pill.x + 32.0, pill.y, pill.w - 64.0, pill.h), value, 12.5, t.text, Align::Center);
}

/// Dessine la fenêtre et renvoie les zones cliquables.
pub fn draw(c: &Canvas, d: &Draft, light: bool) -> Zones {
    let colors = theme(light);
    let mut zones = Zones::new();
    c.fill(rect(-2.0, -2.0, WIDTH + 4.0, HEIGHT + 4.0), 0.0, colors.back);
    c.fill(rect(-2.0, -2.0, NAV + 2.0, HEIGHT + 4.0), 0.0, colors.nav);
    let logo = rect(16.0, 18.0, 34.0, 34.0);
    c.fill(logo, 10.0, colors.accent);
    c.symbol(logo, '\u{E83F}', 17.0, colors.on_accent);
    c.strong(rect(60.0, 16.0, NAV - 68.0, 22.0), "BatteryTray", 14.0, colors.text, Align::Left);
    c.text(rect(60.0, 36.0, NAV - 68.0, 18.0), concat!("v", env!("CARGO_PKG_VERSION")), 11.0, colors.dim, Align::Left);

    for (i, (symbol, label)) in PAGES.iter().enumerate() {
        let r = rect(10.0, 72.0 + i as f32 * 44.0, NAV - 20.0, 38.0);
        let selected = i == d.page;
        if selected {
            c.fill(r, 10.0, tint(colors.accent, 0x26));
        }
        c.symbol(rect(r.x + 12.0, r.y, 22.0, r.h), *symbol, 15.0, if selected { colors.accent } else { colors.sub });
        let area = rect(r.x + 42.0, r.y, r.w - 44.0, r.h);
        if selected {
            c.strong(area, crate::i18n::t(label), 13.0, colors.text, Align::Left);
        } else {
            c.text(area, crate::i18n::t(label), 13.0, colors.sub, Align::Left);
        }
        zones.push((r, Action::Page(i)));
    }
    c.strong(rect(LEFT, 12.0, CARD, 36.0), crate::i18n::t(PAGES[d.page.min(3)].1), 21.0, colors.text, Align::Left);
    let t = colors;

    let s = &d.settings;
    let at = |i: usize| 58.0 + i as f32 * 50.0;
    match d.page {
        0 => {
            stepper(c, &t, &mut zones, at(0), crate::i18n::t("set.poll"), &tf("set.pollOpt", &[&s.poll_minutes.to_string()]), Field::Poll);
            toggle(c, &t, &mut zones, at(1), crate::i18n::t("set.startup"), d.startup, Toggle::Startup);
            toggle(c, &t, &mut zones, at(3), crate::i18n::t("set.g435"), s.g435_acb, Toggle::G435);
            c.text(rect(LEFT + 2.0, at(4) - 4.0, CARD, 22.0), crate::i18n::t("set.g435Note"), 11.5, t.sub, Align::Left);
        }
        1 => {
            stepper(c, &t, &mut zones, at(0), crate::i18n::t("set.size"), &format!("{} %", s.scale), Field::Scale);
            toggle(c, &t, &mut zones, at(1), crate::i18n::t("set.brandColors"), s.brand_colors, Toggle::Brand);
            stepper(c, &t, &mut zones, at(2), crate::i18n::t("set.orange"), &format!("{} %", s.orange_below), Field::Orange);
            stepper(c, &t, &mut zones, at(3), crate::i18n::t("set.red"), &format!("{} %", s.red_below), Field::Red);
            toggle(c, &t, &mut zones, at(4), crate::i18n::t("set.iconTime"), s.icon_time, Toggle::IconTime);
            toggle(c, &t, &mut zones, at(5), crate::i18n::t("set.iconRing"), s.icon_ring, Toggle::IconRing);
            toggle(c, &t, &mut zones, at(6), crate::i18n::t("set.iconWhite"), s.icon_white, Toggle::IconWhite);
            toggle(c, &t, &mut zones, at(7), crate::i18n::t("set.tooltip"), s.tooltip, Toggle::Tooltip);
            draw_colors(c, &t, &mut zones, at(8), crate::i18n::t("set.chargeColor"), s.charge_color, Action::ChargeColor);
        }
        2 => {
            toggle(c, &t, &mut zones, at(0), crate::i18n::t("menu.notifyLow"), s.notify_low, Toggle::NotifyLow);
            toggle(c, &t, &mut zones, at(1), crate::i18n::t("menu.notifyFull"), s.notify_full, Toggle::NotifyFull);
            stepper(c, &t, &mut zones, at(2), crate::i18n::t("set.lowThreshold"), &format!("{} %", s.low_threshold), Field::Low);
        }
        _ => draw_devices(c, &t, &mut zones, d),
    }

    let y = HEIGHT - 48.0;
    button(c, &t, &mut zones, rect(WIDTH - 130.0, y, 110.0, 32.0), crate::i18n::t("set.ok"), true, Action::Ok);
    button(c, &t, &mut zones, rect(WIDTH - 250.0, y, 110.0, 32.0), crate::i18n::t("set.cancel"), false, Action::Cancel);
    // en dernier : la liste ouverte passe au-dessus du reste, à l'écran comme au clic
    if d.page == 0 {
        draw_languages(c, &t, &mut zones, d, at(2));
    }
    if d.page == 1 {
        draw_themes(c, &t, &mut zones, d, at(9));
    }
    zones
}

/// Champ d'une liste déroulante ; renvoie son rectangle.
fn combo(c: &Canvas, theme: &Theme, zones: &mut Zones, y: f32, label: &str, value: &str, open: bool, action: Action) -> Rect {
    let r = row(c, theme, y, label);
    let field = rect(r.x + r.w - 232.0, r.y + 7.0, 220.0, 30.0);
    c.fill(field, 9.0, tint(theme.sub, 0x1C));
    if open {
        c.stroke(field, 9.0, theme.accent, 1.6);
    }
    c.text(rect(field.x + 10.0, field.y, field.w - 38.0, field.h), value, 12.5, theme.text, Align::Left);
    c.symbol(rect(field.x + field.w - 28.0, field.y, 22.0, field.h), if open { '\u{E70E}' } else { '\u{E70D}' }, 10.0, theme.sub);
    zones.push((field, action));
    field
}

/// Un choix de liste déroulante.
fn choice(c: &Canvas, theme: &Theme, zones: &mut Zones, item: Rect, label: &str, selected: bool, action: Action) {
    if selected {
        c.fill(item, 7.0, theme.hover);
        c.fill(rect(item.x, item.y + 7.0, 3.0, ITEM - 14.0), 1.5, theme.accent);
    }
    c.text(rect(item.x + 10.0, item.y, item.w - 12.0, item.h), label, 12.5, theme.text, Align::Left);
    zones.push((item, action));
}

/// Choix du thème du panneau ; la liste s'ouvre vers le haut, la ligne étant près du bas de la fenêtre.
fn draw_themes(c: &Canvas, theme: &Theme, zones: &mut Zones, d: &Draft, y: f32) {
    let chosen = usize::from(d.settings.theme).min(THEMES.len() - 1);
    let field = combo(c, theme, zones, y, t("set.theme"), t(THEMES[chosen]), d.themes, Action::OpenThemes);
    if !d.themes {
        return;
    }
    let height = THEMES.len() as f32 * ITEM + 8.0;
    let list = rect(field.x, field.y - height - 2.0, field.w, height);
    c.fill(list, 10.0, theme.back);
    c.fill(list, 10.0, theme.card);
    c.stroke(list, 10.0, theme.border, 1.0);
    for (i, key) in THEMES.into_iter().enumerate() {
        let item = rect(list.x + 4.0, list.y + 4.0 + i as f32 * ITEM, list.w - 8.0, ITEM);
        choice(c, theme, zones, item, t(key), i == chosen, Action::Theme(i as u8));
    }
}

fn language_name(slot: usize) -> &'static str {
    slot.checked_sub(1).map_or("Windows", |i| LANGUAGES[i].1)
}

/// Choix de la langue : une liste déroulante.
fn draw_languages(c: &Canvas, theme: &Theme, zones: &mut Zones, d: &Draft, y: f32) {
    let field = combo(c, theme, zones, y, t("set.language"), language_name(d.language_slot()), d.list.is_some(), Action::OpenLanguages);

    let Some(first) = d.list else { return };
    let list = rect(field.x, field.y + field.h + 2.0, field.w, VISIBLE as f32 * ITEM + 8.0);
    c.fill(list, 10.0, theme.back);
    c.fill(list, 10.0, theme.card);
    c.stroke(list, 10.0, theme.border, 1.0);
    for line in 0..VISIBLE {
        let slot = first + line;
        let item = rect(list.x + 4.0, list.y + 4.0 + line as f32 * ITEM, list.w - 16.0, ITEM);
        choice(c, theme, zones, item, language_name(slot), slot == d.language_slot(), Action::Language(slot.checked_sub(1)));
    }
    let track = list.h - 8.0;
    let thumb = track * VISIBLE as f32 / CHOICES as f32;
    let top = list.y + 4.0 + (track - thumb) * first as f32 / (CHOICES - VISIBLE) as f32;
    c.fill(rect(list.x + list.w - 8.0, top, 3.0, thumb), 1.5, theme.sub);
}

/// Pastilles de couleur : « automatique » (cercle vide) puis les couleurs proposées.
fn draw_colors(c: &Canvas, theme: &Theme, zones: &mut Zones, y: f32, label: &str, chosen: u8, action: fn(u8) -> Action) {
    let r = row(c, theme, y, label);
    let light = crate::gfx::is_light(theme.back);
    let start = r.x + r.w - 14.0 - (COLORS.len() + 1) as f32 * 28.0;
    for choice in 0..=COLORS.len() as u8 {
        let dot = rect(start + f32::from(choice) * 28.0 + 3.0, r.y + 11.0, 22.0, 22.0);
        match color_of(choice, light) {
            Some(rgb) => c.fill(dot, 11.0, 0xFF00_0000 | rgb),
            None => {
                c.stroke(dot, 11.0, theme.sub, 1.4);
                c.text(dot, "A", 11.0, theme.sub, Align::Center);
            }
        }
        if choice == chosen {
            c.stroke(rect(dot.x - 3.0, dot.y - 3.0, 28.0, 28.0), 14.0, theme.text, 1.6);
        }
        zones.push((dot, action(choice)));
    }
}

/// Choix du pictogramme : « automatique » puis les types d'appareil.
fn draw_icons(c: &Canvas, theme: &Theme, zones: &mut Zones, y: f32, chosen: u8) {
    let r = row(c, theme, y, t("set.col.icon"));
    let start = r.x + r.w - 14.0 - (KINDS.len() + 1) as f32 * 34.0;
    for choice in 0..=KINDS.len() as u8 {
        let b = rect(start + f32::from(choice) * 34.0 + 2.0, r.y + 7.0, 30.0, 30.0);
        let selected = choice == chosen;
        c.fill(b, 9.0, tint(if selected { theme.accent } else { theme.sub }, if selected { 0x30 } else { 0x1C }));
        if selected {
            c.stroke(b, 9.0, theme.accent, 1.6);
        }
        match usize::from(choice).checked_sub(1) {
            Some(i) => c.symbol(b, symbol(KINDS[i]), 14.0, theme.text),
            None => c.text(b, "A", 12.0, theme.sub, Align::Center),
        }
        zones.push((b, Action::Icon(choice)));
    }
}

/// Icône de la police système pour un type d'appareil.
fn symbol(kind: Kind) -> char {
    match kind {
        Kind::Mouse => '\u{E962}',
        Kind::Headset => '\u{E7F6}',
        Kind::Keyboard => '\u{E765}',
        Kind::Gamepad => '\u{E7FC}',
        Kind::Microphone => '\u{E720}',
        Kind::Other => '\u{E83F}',
    }
}

fn draw_devices(c: &Canvas, theme: &Theme, zones: &mut Zones, d: &Draft) {
    let listed = d.listed();
    if listed.is_empty() {
        c.text(rect(LEFT, 58.0, CARD, 30.0), t("flyout.empty"), 13.0, theme.sub, Align::Left);
        return;
    }
    // quatre appareils par page : la page est celle de l'appareil choisi
    let first = d.selected / PER_PAGE * PER_PAGE;
    if listed.len() > PER_PAGE {
        let label = format!("{} / {}", first / PER_PAGE + 1, listed.len().div_ceil(PER_PAGE));
        c.text(rect(LEFT + CARD - 150.0, 16.0, 70.0, 28.0), &label, 12.0, theme.sub, Align::Right);
        button(c, theme, zones, rect(LEFT + CARD - 70.0, 16.0, 32.0, 28.0), "‹", false, Action::Select(first.saturating_sub(PER_PAGE)));
        let next = if first + PER_PAGE < listed.len() { first + PER_PAGE } else { d.selected };
        button(c, theme, zones, rect(LEFT + CARD - 32.0, 16.0, 32.0, 28.0), "›", false, Action::Select(next));
    }
    let mut y = 56.0;
    for (position, &i) in listed.iter().enumerate().skip(first).take(PER_PAGE) {
        let pref = &d.settings.devices[i];
        let Some(known) = d.known.iter().find(|k| k.id == pref.id) else { continue };
        let r = rect(LEFT, y, CARD, 30.0);
        let selected = position == d.selected;
        c.fill(r, 9.0, theme.card);
        if selected {
            c.fill(r, 9.0, tint(theme.accent, 0x26));
        }
        c.stroke(r, 9.0, if selected { theme.accent } else { theme.border }, 1.0);
        c.symbol(rect(r.x + 8.0, r.y, 24.0, r.h), symbol(chosen_kind(pref.icon, known.kind)), 14.0, theme.text);
        let name = if pref.name.trim().is_empty() { &known.name } else { &pref.name };
        c.text(rect(r.x + 36.0, r.y, 330.0, r.h), name, 13.0, if pref.hidden || pref.skip.is_some() { theme.dim } else { theme.text }, Align::Left);
        if pref.hidden || pref.skip.is_some() {
            c.text(rect(r.x + r.w - 100.0, r.y, 88.0, r.h), t("ui.hidden"), 11.5, theme.dim, Align::Right);
        }
        zones.push((r, Action::Select(position)));
        y += 34.0;
    }

    let Some(i) = d.current() else { return };
    let pref = &d.settings.devices[i];
    let original = d.known.iter().find(|k| k.id == pref.id).map_or("", |k| k.name.as_str());
    let readable = d.known.iter().any(|k| k.id == pref.id && k.usb.is_some());
    let mut y = 200.0;
    toggle(c, theme, zones, y, t("set.col.show"), !pref.hidden, Toggle::Shown);
    y += 48.0;

    let r = row(c, theme, y, t("set.col.name"));
    let field = rect(r.x + r.w - 294.0, r.y + 7.0, 280.0, 30.0);
    c.fill(field, 9.0, theme.back);
    c.stroke(field, 9.0, if d.editing { theme.accent } else { theme.border }, if d.editing { 1.6 } else { 1.0 });
    let text = if d.editing { format!("{}|", pref.name) } else if pref.name.is_empty() { original.to_string() } else { pref.name.clone() };
    let color = if pref.name.is_empty() && !d.editing { theme.dim } else { theme.text };
    c.text(rect(field.x + 8.0, field.y, field.w - 12.0, field.h), &text, 12.5, color, Align::Left);
    zones.push((field, Action::EditName));
    y += 48.0;

    let low = if pref.low == 0 { t("ui.default").to_string() } else { format!("{} %", pref.low) };
    stepper(c, theme, zones, y, t("set.col.low"), &low, Field::DeviceLow);
    y += 48.0;
    let rated = if pref.rated == 0 { t("ui.auto").to_string() } else { format!("{} h", pref.rated) };
    stepper(c, theme, zones, y, t("set.col.rated"), &rated, Field::Rated);
    y += 48.0;
    draw_colors(c, theme, zones, y, t("set.col.color"), pref.color, Action::Color);
    y += 48.0;
    draw_icons(c, theme, zones, y, pref.icon);
    y += 48.0;
    button(c, theme, zones, rect(LEFT, y, 110.0, 30.0), t("set.up"), false, Action::Move(-1));
    button(c, theme, zones, rect(LEFT + 120.0, y, 110.0, 30.0), t("set.down"), false, Action::Move(1));
    if pref.skip.is_some() || readable {
        let label = t(if pref.skip.is_some() { "set.unskip" } else { "set.skip" });
        button(c, theme, zones, rect(LEFT + CARD - 230.0, y, 230.0, 30.0), label, false, Action::Skip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Pref;

    fn draft() -> Draft {
        let mut settings = Settings::default();
        settings.devices = ["a", "b"].map(|id| Pref { id: id.into(), ..Default::default() }).to_vec();
        let known = ["a", "b"].map(|id| Known { id: id.into(), name: id.into(), kind: Kind::Mouse, usb: Some((1, 2)) }).into();
        Draft { settings, startup: true, known, page: 3, selected: 0, editing: false, list: None, themes: false }
    }

    #[test]
    fn device_color_and_new_switches() {
        let mut d = draft();
        d.act(Action::Color(4));
        d.act(Action::Flip(Toggle::IconRing));
        d.act(Action::Flip(Toggle::IconTime));
        d.act(Action::OpenThemes);
        assert!(d.themes);
        d.act(Action::Theme(3));
        assert!(!d.themes);
        assert_eq!(d.settings.devices[0].color, 4);
        // l'anneau est actif par défaut : le basculer le coupe
        assert!(!d.settings.icon_ring && d.settings.icon_time);
        assert_eq!(d.settings.theme, 3);
    }

    #[test]
    fn stop_and_resume_polling() {
        let mut d = draft();
        d.act(Action::Skip);
        assert_eq!(d.settings.blocked(), [(1, 2)]);
        // même sans lecture récente (identifiant USB inconnu), on peut réactiver
        d.known[0].usb = None;
        d.act(Action::Skip);
        assert!(d.settings.blocked().is_empty());
        d.act(Action::Skip);
        assert!(d.settings.blocked().is_empty());
    }

    #[test]
    fn icons_white_tooltip_and_g435() {
        let mut d = draft();
        d.act(Action::Icon(2));
        for toggle in [Toggle::IconWhite, Toggle::Tooltip, Toggle::G435] {
            d.act(Action::Flip(toggle));
        }
        assert_eq!(chosen_kind(d.settings.devices[0].icon, Kind::Mouse), Kind::Headset);
        assert_eq!(chosen_kind(0, Kind::Keyboard), Kind::Keyboard);
        assert!(d.settings.icon_white && !d.settings.tooltip && d.settings.g435_acb);
    }

    #[test]
    fn language_list() {
        let mut d = draft();
        d.page = 0;
        assert!(!d.scroll(3));
        d.act(Action::OpenLanguages);
        assert_eq!(d.list, Some(0));
        assert!(d.scroll(100) && !d.scroll(1));
        assert_eq!(d.list, Some(CHOICES - VISIBLE));
        d.act(Action::Language(Some(LANGUAGES.len() - 1)));
        assert_eq!((d.list, d.settings.language.as_str()), (None, LANGUAGES[LANGUAGES.len() - 1].0));
        d.act(Action::OpenLanguages);
        assert_eq!(d.list, Some(CHOICES - VISIBLE));
        d.act(Action::OpenLanguages);
        assert_eq!(d.list, None);
    }

    #[test]
    fn choices_stop_at_their_ends() {
        let mut d = draft();
        for _ in 0..9 {
            d.act(Action::Step(Field::Poll, 1));
            d.act(Action::Step(Field::Scale, -1));
            d.act(Action::Step(Field::Red, 1));
        }
        assert_eq!((d.settings.poll_minutes, d.settings.scale, d.settings.red_below), (10, 85, 39));
    }

    #[test]
    fn order_name_and_validation() {
        let mut d = draft();
        d.act(Action::Move(1));
        assert_eq!(d.settings.devices[1].id, "a");
        d.act(Action::EditName);
        for c in "Ab\t".chars() {
            d.type_char(c);
        }
        d.type_char('\u{8}');
        assert_eq!(d.settings.devices[1].name, "A");
        assert_eq!(d.act(Action::Ok), Some(true));
        assert_eq!(d.act(Action::Cancel), Some(false));
    }
}
