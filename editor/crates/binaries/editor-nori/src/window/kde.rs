use crate::app::Event;
use nori_ui::theme::{Colors, PlatformPalette, Style};
use notify::Watcher as _;
use panko::Color;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::{Path, PathBuf},
};
use winit::event_loop::EventLoopProxy;

pub(crate) struct KdeTheme {
    pub palette: PlatformPalette,
    pub dark: Option<bool>,
    pub accent: Color<u8>,
    pub watch_paths: Vec<PathBuf>,
}

pub(crate) struct Watcher {
    watcher: notify::RecommendedWatcher,
    watched: BTreeSet<PathBuf>,
}

impl Watcher {
    pub fn new(proxy: EventLoopProxy<Event>) -> Option<Self> {
        let callback = move |event: notify::Result<notify::Event>| match event {
            Ok(event) if matches!(event.kind, notify::EventKind::Access(_)) => {}
            Ok(_) | Err(_) => {
                let _ = proxy.send_event(Event::WindowPreferences);
            }
        };
        let watcher = notify::recommended_watcher(callback)
            .inspect_err(|error| tracing::warn!(%error, "KDE color scheme watcher unavailable"))
            .ok()?;
        let mut watcher = Self {
            watcher,
            watched: BTreeSet::new(),
        };
        watcher.update(&default_watch_paths());
        Some(watcher)
    }

    pub fn update(&mut self, paths: &[PathBuf]) {
        let desired: BTreeSet<PathBuf> =
            paths.iter().map(|path| existing_directory(path)).collect();
        let new: Vec<PathBuf> = desired.difference(&self.watched).cloned().collect();
        let mut failed = BTreeSet::new();
        for directory in new {
            match self
                .watcher
                .watch(&directory, notify::RecursiveMode::NonRecursive)
            {
                Ok(()) => {
                    self.watched.insert(directory);
                }
                Err(error) => {
                    failed.insert(directory.clone());
                    tracing::warn!(path = %directory.display(), %error, "could not watch KDE colors");
                }
            }
        }
        let stale: Vec<PathBuf> = self
            .watched
            .difference(&desired)
            .filter(|watched| {
                !failed
                    .iter()
                    .any(|path| path.starts_with(watched.as_path()))
            })
            .cloned()
            .collect();
        for directory in stale {
            match self.watcher.unwatch(&directory) {
                Ok(()) => {
                    self.watched.remove(&directory);
                }
                Err(error) => {
                    tracing::warn!(path = %directory.display(), %error, "could not unwatch KDE colors");
                }
            }
        }
    }
}

fn existing_directory(path: &Path) -> PathBuf {
    let mut directory = path.to_path_buf();
    loop {
        if directory.is_dir() {
            return directory;
        }
        if !directory.pop() {
            return path.to_path_buf();
        }
    }
}

pub(crate) fn load(
    portal_dark: Option<bool>,
    portal_accent: Option<Color<u8>>,
) -> Option<KdeTheme> {
    if !is_kde() {
        return None;
    }
    let config_home = config_home()?;
    let globals_path = config_home.join("kdeglobals");
    let globals = Ini::read(&globals_path).unwrap_or_default();
    let candidates = globals
        .get(&["General"], &["ColorScheme"])
        .map(|name| scheme_candidates(name, &config_home))
        .unwrap_or_default();
    let scheme_path = candidates.iter().find(|path| path.is_file()).cloned();
    let scheme = scheme_path.as_ref().and_then(|path| Ini::read(path));
    let mut config = globals;
    if let Some(scheme) = scheme {
        config.merge(scheme);
    }

    let window_background = config.color(&["Colors:Window", "Window"], &["BackgroundNormal"]);
    let dark = window_background.map(is_dark).or(portal_dark);
    let palette_dark = dark.unwrap_or(false);
    let accent = config
        .color(&["General"], &["AccentColor"])
        .or_else(|| config.color(&["Colors:Selection", "Selection"], &["BackgroundNormal"]))
        .or(portal_accent)
        .unwrap_or_else(|| Color::from_rgb_u32(0x3daee9));
    let mut palette = Style::Breeze.tokens(palette_dark, Some(accent)).palette?;

    set_color(&mut palette.window_bg, window_background);
    set_color(
        &mut palette.window_fg,
        config.color(&["Colors:Window", "Window"], &["ForegroundNormal"]),
    );
    set_color(
        &mut palette.view_bg,
        config.color(&["Colors:View", "View"], &["BackgroundNormal"]),
    );
    set_color(
        &mut palette.view_fg,
        config.color(&["Colors:View", "View"], &["ForegroundNormal"]),
    );
    set_color(
        &mut palette.alternate_bg,
        config.color(&["Colors:Window", "Window"], &["BackgroundAlternate"]),
    );
    set_color(
        &mut palette.button_bg,
        config.color(&["Colors:Button", "Button"], &["BackgroundNormal"]),
    );
    set_color(
        &mut palette.button_fg,
        config.color(&["Colors:Button", "Button"], &["ForegroundNormal"]),
    );
    set_color(
        &mut palette.border,
        config.color(
            &["Colors:Window", "Window"],
            &["ForegroundInactive", "DecorationInactive"],
        ),
    );
    palette.accent_bg = Color::from(accent);
    palette.accent_fg = Color::from(
        config
            .color(&["Colors:Selection", "Selection"], &["ForegroundNormal"])
            .unwrap_or_else(|| contrast_foreground(accent)),
    );

    let mut roles = Colors::new(palette_dark).with_platform_palette(palette);
    set_color(
        &mut roles.headerbar_bg,
        config.color(&["Colors:Header", "Header"], &["BackgroundNormal"]),
    );
    set_color(
        &mut roles.headerbar_fg,
        config.color(&["Colors:Header", "Header"], &["ForegroundNormal"]),
    );
    set_color(
        &mut roles.sidebar_bg,
        config.color(&["Colors:Sidebar", "Sidebar"], &["BackgroundNormal"]),
    );
    set_color(
        &mut roles.sidebar_fg,
        config.color(&["Colors:Sidebar", "Sidebar"], &["ForegroundNormal"]),
    );
    set_color(
        &mut roles.dialog_bg,
        config.color(&["Colors:Dialog", "Dialog"], &["BackgroundNormal"]),
    );
    set_color(
        &mut roles.dialog_fg,
        config.color(&["Colors:Dialog", "Dialog"], &["ForegroundNormal"]),
    );
    set_color(
        &mut roles.popover_bg,
        config.color(
            &["Colors:ToolTip", "Colors:Tooltip", "Tooltip"],
            &["BackgroundNormal"],
        ),
    );
    set_color(
        &mut roles.popover_fg,
        config.color(
            &["Colors:ToolTip", "Colors:Tooltip", "Tooltip"],
            &["ForegroundNormal"],
        ),
    );
    set_color(
        &mut roles.destructive_bg,
        config.color(&["Colors:NegativeBackground"], &["BackgroundNormal"]),
    );
    set_color(
        &mut roles.destructive_fg,
        config.color(&["Colors:NegativeText"], &["ForegroundNormal"]),
    );
    set_color(
        &mut roles.warning,
        config.color(&["Colors:NeutralText"], &["ForegroundNormal"]),
    );
    set_color(
        &mut roles.error,
        config.color(&["Colors:NegativeText"], &["ForegroundNormal"]),
    );
    palette.roles = Some(roles);

    let mut watch_paths = default_watch_paths();
    watch_paths.extend(
        candidates
            .iter()
            .filter_map(|path| path.parent().map(Path::to_path_buf)),
    );
    Some(KdeTheme {
        palette,
        dark,
        accent,
        watch_paths,
    })
}

fn set_color(target: &mut Color, value: Option<Color<u8>>) {
    if let Some(value) = value {
        *target = Color::from(value);
    }
}

fn is_dark(color: Color<u8>) -> bool {
    let luma = 0.2126 * color.r as f32 + 0.7152 * color.g as f32 + 0.0722 * color.b as f32;
    luma < 127.5
}

fn contrast_foreground(color: Color<u8>) -> Color<u8> {
    let luma = 0.2126 * color.r as f32 + 0.7152 * color.g as f32 + 0.0722 * color.b as f32;
    if luma > 140.0 {
        Color::from_rgb_u32(0x232629)
    } else {
        Color::from_rgb_u32(0xfcfcfc)
    }
}

fn is_kde() -> bool {
    env::var_os("KDE_FULL_SESSION").is_some()
        || [
            "XDG_CURRENT_DESKTOP",
            "XDG_SESSION_DESKTOP",
            "DESKTOP_SESSION",
        ]
        .into_iter()
        .filter_map(|key| env::var(key).ok())
        .any(|desktop| {
            desktop.split(':').any(|part| {
                part.eq_ignore_ascii_case("KDE") || part.to_ascii_lowercase().contains("plasma")
            })
        })
}

fn home() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}

fn config_home() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home().map(|home| home.join(".config")))
}

fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(data_home) = env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        dirs.push(data_home);
    } else if let Some(home) = home() {
        dirs.push(home.join(".local/share"));
    }
    if let Some(paths) = env::var_os("XDG_DATA_DIRS") {
        dirs.extend(env::split_paths(&paths));
    } else {
        dirs.push(PathBuf::from("/usr/local/share"));
        dirs.push(PathBuf::from("/usr/share"));
    }
    dirs
}

fn default_watch_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(config) = config_home() {
        paths.push(config);
    }
    paths.extend(data_dirs().into_iter().map(|dir| dir.join("color-schemes")));
    paths
}

fn scheme_candidates(name: &str, config_home: &Path) -> Vec<PathBuf> {
    let name = name.trim();
    if name.is_empty() {
        return Vec::new();
    }
    let path = Path::new(name);
    let mut candidates = Vec::new();
    if path.is_absolute() {
        candidates.push(path.to_path_buf());
    } else {
        candidates.push(config_home.join(path));
        candidates.extend(
            data_dirs()
                .into_iter()
                .map(|dir| dir.join("color-schemes").join(path)),
        );
    }
    if path.extension().is_none() {
        let extended: Vec<PathBuf> = candidates
            .iter()
            .map(|candidate| candidate.with_extension("colors"))
            .collect();
        candidates.extend(extended);
    }
    candidates
}

#[derive(Default)]
struct Ini {
    groups: BTreeMap<String, BTreeMap<String, String>>,
}

impl Ini {
    fn read(path: &Path) -> Option<Self> {
        std::fs::read_to_string(path)
            .ok()
            .map(|content| Self::parse(&content))
    }

    fn parse(content: &str) -> Self {
        let mut ini = Self::default();
        let mut group = String::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                group = line[1..line.len() - 1].trim().to_owned();
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                ini.groups
                    .entry(group.clone())
                    .or_default()
                    .insert(key.trim().to_owned(), value.trim().to_owned());
            }
        }
        ini
    }

    fn merge(&mut self, other: Self) {
        for (group, values) in other.groups {
            self.groups.entry(group).or_default().extend(values);
        }
    }

    fn get(&self, groups: &[&str], keys: &[&str]) -> Option<&str> {
        groups.iter().find_map(|group| {
            let values = self.groups.get(*group)?;
            keys.iter().find_map(|key| {
                values.get(*key).map(String::as_str).or_else(|| {
                    values
                        .iter()
                        .find(|(candidate, _)| candidate.eq_ignore_ascii_case(key))
                        .map(|(_, value)| value.as_str())
                })
            })
        })
    }

    fn color(&self, groups: &[&str], keys: &[&str]) -> Option<Color<u8>> {
        self.get(groups, keys).and_then(parse_color)
    }
}

fn parse_color(value: &str) -> Option<Color<u8>> {
    let value = value.trim();
    if value.starts_with('#') {
        return panko::parse_css_color(value);
    }
    let mut parts = value.split(',');
    let red = parts.next()?.trim().parse().ok()?;
    let green = parts.next()?.trim().parse().ok()?;
    let blue = parts.next()?.trim().parse().ok()?;
    let alpha = parts
        .next()
        .map(|alpha| alpha.trim().parse())
        .transpose()
        .ok()?
        .unwrap_or(255);
    if parts.next().is_some() {
        return None;
    }
    Some(Color::from_rgba(red, green, blue, alpha))
}
