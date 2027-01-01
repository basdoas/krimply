use panko::Color;
use shrimply_cross_ui_theme::PlatformPalette;
use std::cell::RefCell;

struct PaletteHex {
    window_bg: &'static str,
    window_fg: &'static str,
    view_bg: &'static str,
    view_fg: &'static str,
    headerbar_bg: &'static str,
    headerbar_fg: &'static str,
    sidebar_bg: &'static str,
    sidebar_fg: &'static str,
    card_bg: &'static str,
    card_fg: &'static str,
    button_bg: &'static str,
    button_hover: &'static str,
    border: &'static str,
    subtle_border: &'static str,
    destructive_bg: &'static str,
    destructive_fg: &'static str,
}

const LIGHT: PaletteHex = PaletteHex {
    window_bg: "#eff0f1",
    window_fg: "#232629",
    view_bg: "#fcfcfc",
    view_fg: "#232629",
    headerbar_bg: "#dee0e2",
    headerbar_fg: "#232629",
    sidebar_bg: "#f7f7f7",
    sidebar_fg: "#232629",
    card_bg: "#fcfcfc",
    card_fg: "#232629",
    button_bg: "#fcfcfc",
    button_hover: "#e3e5e7",
    border: "#bcbebf",
    subtle_border: "#d5d7d8",
    destructive_bg: "#da4453",
    destructive_fg: "#fcfcfc",
};

const DARK: PaletteHex = PaletteHex {
    window_bg: "#2a2e32",
    window_fg: "#fcfcfc",
    view_bg: "#1b1e20",
    view_fg: "#fcfcfc",
    headerbar_bg: "#31363b",
    headerbar_fg: "#fcfcfc",
    sidebar_bg: "#232629",
    sidebar_fg: "#fcfcfc",
    card_bg: "#31363b",
    card_fg: "#fcfcfc",
    button_bg: "#31363b",
    button_hover: "#3b4045",
    border: "#4d5257",
    subtle_border: "#3b4045",
    destructive_bg: "#da4453",
    destructive_fg: "#fcfcfc",
};

pub fn install() {
    let Some(display) = gtk::gdk::Display::default() else {
        return;
    };

    if let Some(settings) = gtk::Settings::for_display(&display).into() {
        let current_layout = settings
            .gtk_decoration_layout()
            .map(|value| value.to_string());
        if current_layout
            .as_deref()
            .is_none_or(|layout| layout == ":close")
        {
            settings.set_gtk_decoration_layout(Some(":minimize,maximize,close"));
        }
    }

    let provider = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
    );

    let style = adw::StyleManager::for_display(&display);
    let apply = {
        let provider = provider.clone();
        move |style: &adw::StyleManager| {
            let dark = style.is_dark();
            let accent = resolve_accent(style);
            let accent_fg = contrast_foreground(accent);
            apply_css(&provider, dark, accent, accent_fg);
            sync_cross_ui_theme_colors(dark, accent, accent_fg);
        }
    };

    apply(&style);

    thread_local! {
        static HANDLERS: RefCell<Vec<(adw::StyleManager, adw::glib::SignalHandlerId, adw::glib::SignalHandlerId)>> = const { RefCell::new(Vec::new()) };
    }
    let dark_id = style.connect_dark_notify({
        let apply = apply.clone();
        move |style| apply(style)
    });
    let accent_id = style.connect_accent_color_notify(move |style| apply(style));
    HANDLERS.with(|handlers| {
        handlers.borrow_mut().push((style, dark_id, accent_id));
    });
}

pub fn sync_cross_ui_theme(style: &adw::StyleManager) {
    let dark = style.is_dark();
    let accent = resolve_accent(style);
    let accent_fg = contrast_foreground(accent);
    sync_cross_ui_theme_colors(dark, accent, accent_fg);
}

fn sync_cross_ui_theme_colors(dark: bool, accent: Color, accent_fg: Color) {
    let color =
        |light: u32, dim: u32| Color::from(Color::from_rgb_u32(if dark { dim } else { light }));
    let fg = color(0x232629, 0xfcfcfc);
    shrimply_cross_ui_theme::set_dark(dark);
    shrimply_cross_ui_theme::set_platform_palette(Some(PlatformPalette {
        window_bg: color(0xeff0f1, 0x2a2e32),
        window_fg: fg,
        view_bg: color(0xfcfcfc, 0x1b1e20),
        view_fg: fg,
        alternate_bg: color(0xf7f7f7, 0x232629),
        button_bg: color(0xfcfcfc, 0x31363b),
        button_fg: fg,
        border: color(0xbcbebf, 0x4d5257),
        accent_bg: accent,
        accent_fg,
        roles: None,
    }));
    shrimply_cross_ui_theme::set_accent(Some((accent, accent_fg)));
}

fn resolve_accent(style: &adw::StyleManager) -> Color {
    if let Some(kde_accent) = read_kde_accent() {
        return kde_accent;
    }
    if style.is_system_supports_accent_colors() {
        return style.accent_color_rgba().into();
    }
    Color::from(Color::from_rgb_u32(0x3daee9))
}

fn read_kde_accent() -> Option<Color> {
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    let content = std::fs::read_to_string(config_home.join("kdeglobals")).ok()?;
    let mut in_general = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_general = trimmed.eq_ignore_ascii_case("[General]");
            continue;
        }
        if !in_general {
            continue;
        }
        if let Some(value) = trimmed.strip_prefix("AccentColor=") {
            let mut parts = value.split(',').filter_map(|p| p.trim().parse::<u8>().ok());
            if let (Some(r), Some(g), Some(b)) = (parts.next(), parts.next(), parts.next()) {
                return Some(Color::from(panko::Color::<u8>::from_rgb(r, g, b)));
            }
        }
    }
    None
}

fn contrast_foreground(accent: Color) -> Color {
    let luma = 0.2126 * accent.r + 0.7152 * accent.g + 0.0722 * accent.b;
    if luma > 0.55 {
        Color::from(Color::from_rgb_u32(0x232629))
    } else {
        Color::from(Color::from_rgb_u32(0xfcfcfc))
    }
}

fn format_hex(color: Color) -> String {
    let r = (color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (color.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn apply_css(provider: &gtk::CssProvider, dark: bool, accent: Color, accent_fg: Color) {
    let p = if dark { &DARK } else { &LIGHT };
    let accent_hex = format_hex(accent);
    let accent_fg_hex = format_hex(accent_fg);
    let css = format!(
        r#"
:root {{
    --window-bg-color: {window_bg};
    --window-fg-color: {window_fg};
    --view-bg-color: {view_bg};
    --view-fg-color: {view_fg};
    --headerbar-bg-color: {headerbar_bg};
    --headerbar-fg-color: {headerbar_fg};
    --headerbar-border-color: {border};
    --headerbar-backdrop-color: {window_bg};
    --sidebar-bg-color: {sidebar_bg};
    --sidebar-fg-color: {sidebar_fg};
    --sidebar-backdrop-color: {window_bg};
    --sidebar-border-color: {border};
    --card-bg-color: {card_bg};
    --card-fg-color: {card_fg};
    --dialog-bg-color: {window_bg};
    --dialog-fg-color: {window_fg};
    --popover-bg-color: {card_bg};
    --popover-fg-color: {card_fg};
    --accent-bg-color: {accent_hex};
    --accent-fg-color: {accent_fg_hex};
    --accent-color: {accent_hex};
    --destructive-bg-color: {destructive_bg};
    --destructive-fg-color: {destructive_fg};
    --border-color: {border};
    --shade-color: {subtle_border};
}}

@define-color window_bg_color {window_bg};
@define-color window_fg_color {window_fg};
@define-color view_bg_color {view_bg};
@define-color view_fg_color {view_fg};
@define-color headerbar_bg_color {headerbar_bg};
@define-color headerbar_fg_color {headerbar_fg};
@define-color headerbar_border_color {border};
@define-color sidebar_bg_color {sidebar_bg};
@define-color sidebar_fg_color {sidebar_fg};
@define-color card_bg_color {card_bg};
@define-color card_fg_color {card_fg};
@define-color dialog_bg_color {window_bg};
@define-color dialog_fg_color {window_fg};
@define-color popover_bg_color {card_bg};
@define-color popover_fg_color {card_fg};
@define-color accent_bg_color {accent_hex};
@define-color accent_fg_color {accent_fg_hex};
@define-color accent_color {accent_hex};

window,
window.background {{
    background-color: {window_bg};
    color: {window_fg};
    font-family: "Noto Sans", system-ui, sans-serif;
}}

window.csd {{
    border-radius: 5px;
    box-shadow: 0 0 0 1px {border}, 0 6px 20px rgba(0, 0, 0, 0.28);
}}

headerbar {{
    background-color: {headerbar_bg};
    color: {headerbar_fg};
    border-bottom: 1px solid {border};
    box-shadow: none;
    min-height: 38px;
    padding: 0 6px;
}}

headerbar:backdrop {{
    background-color: {window_bg};
}}

windowcontrols > button {{
    min-width: 24px;
    min-height: 24px;
    padding: 0;
    margin: 0 2px;
    border-radius: 9999px;
    border: none;
    background: transparent;
}}

windowcontrols > button:hover {{
    background-color: alpha({window_fg}, 0.12);
}}

windowcontrols > button.close:hover {{
    background-color: {destructive_bg};
    color: {destructive_fg};
}}

button {{
    border-radius: 4px;
    border: 1px solid {border};
    background-color: {button_bg};
    color: {window_fg};
    box-shadow: none;
}}

button:hover {{
    background-color: {button_hover};
    border-color: {accent_hex};
}}

button:checked,
button.toggle:checked {{
    background-color: alpha({accent_hex}, 0.22);
    border-color: {accent_hex};
}}

button.flat,
headerbar button.flat {{
    background-color: transparent;
    border-color: transparent;
}}

button.flat:hover,
headerbar button.flat:hover {{
    background-color: alpha({accent_hex}, 0.14);
    border-color: alpha({accent_hex}, 0.55);
}}

button.suggested-action {{
    background-color: {accent_hex};
    color: {accent_fg_hex};
    border-color: {accent_hex};
}}

button.suggested-action:hover {{
    filter: brightness(1.06);
}}

button.destructive-action {{
    background-color: {destructive_bg};
    color: {destructive_fg};
    border-color: {destructive_bg};
}}

entry,
searchentry,
spinbutton,
dropdown > button {{
    border-radius: 4px;
    border: 1px solid {border};
    background-color: {view_bg};
    color: {view_fg};
    box-shadow: none;
}}

entry:focus-within,
searchentry:focus-within,
spinbutton:focus-within,
dropdown > button:focus {{
    border-color: {accent_hex};
    outline: none;
}}

.card,
frame,
popover > contents {{
    border-radius: 5px;
    border: 1px solid {border};
    background-color: {card_bg};
    color: {card_fg};
    box-shadow: none;
}}

popover > contents {{
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.22);
}}

list.boxed-list,
list.boxed-list-separate > row {{
    border-radius: 5px;
    border: 1px solid {border};
    background-color: {card_bg};
}}

.navigation-sidebar {{
    background-color: {sidebar_bg};
    color: {sidebar_fg};
}}

.navigation-sidebar > row {{
    border-radius: 4px;
    margin: 2px 6px;
}}

.navigation-sidebar > row:selected {{
    background-color: alpha({accent_hex}, 0.22);
    border: 1px solid alpha({accent_hex}, 0.5);
}}

switch {{
    border-radius: 9999px;
    border: 1px solid {border};
    background-color: {window_bg};
}}

switch:checked {{
    background-color: {accent_hex};
    border-color: {accent_hex};
}}

switch > slider {{
    border-radius: 9999px;
    border: 1px solid {border};
    background-color: {view_bg};
}}

scrollbar slider {{
    min-width: 6px;
    min-height: 6px;
    border-radius: 9999px;
    background-color: alpha({window_fg}, 0.28);
}}

scrollbar slider:hover {{
    background-color: {accent_hex};
}}

separator,
paned > separator {{
    background-color: {border};
    min-width: 1px;
    min-height: 1px;
}}
"#,
        window_bg = p.window_bg,
        window_fg = p.window_fg,
        view_bg = p.view_bg,
        view_fg = p.view_fg,
        headerbar_bg = p.headerbar_bg,
        headerbar_fg = p.headerbar_fg,
        sidebar_bg = p.sidebar_bg,
        sidebar_fg = p.sidebar_fg,
        card_bg = p.card_bg,
        card_fg = p.card_fg,
        button_bg = p.button_bg,
        button_hover = p.button_hover,
        border = p.border,
        subtle_border = p.subtle_border,
        destructive_bg = p.destructive_bg,
        destructive_fg = p.destructive_fg,
        accent_hex = accent_hex,
        accent_fg_hex = accent_fg_hex,
    );
    provider.load_from_string(&css);
}
