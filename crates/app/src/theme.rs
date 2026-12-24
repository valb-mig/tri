use std::borrow::Cow;
use std::cell::Cell;

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::*;

pub const TEXT: &str = "Schibsted Grotesk";
pub const CODE: &str = "JetBrains Mono";

const BODY: f32 = 16.;
const MONO: f32 = 13.;
const HAZE: f32 = 0.93;
const SHADE: u32 = 0x00000099;
const WHITE: u32 = 0xFFFFFF;

pub const CLOSING: u32 = 0xC42B1C;
pub const CLOSED: u32 = WHITE;

pub struct Palette {
    mode: ThemeMode,
    pub paper: u32,
    pub desk: u32,
    pub rim: u32,
    pub brush: u32,
    pub hover: u32,
    pub hover_soft: u32,
    pub raised: u32,
    pub line: u32,
    pub ink: u32,
    pub graphite: u32,
    pub faded: u32,
    pub outline: u32,
    pub pencil: u32,
    pub pencil_soft: u32,
    pub fill: u32,
    pub pressed: u32,
    pub key_edge: u32,
    pub here: u32,
    pub here_soft: u32,
    pub safe: u32,
    pub safe_soft: u32,
    pub loss: u32,
    pub loss_soft: u32,
    pub loss_fill: u32,
}

const LIGHT: Palette = Palette {
    mode: ThemeMode::Light,
    paper: 0xFFFFFF,
    desk: 0xEFF1F3,
    rim: 0x14202B1F,
    brush: 0x14202B12,
    hover: 0xE1E5E9,
    hover_soft: 0xF8F9FA,
    raised: 0xFFFFFFCC,
    line: 0xD9DEE3,
    ink: 0x14202B,
    graphite: 0x3D4A56,
    faded: 0x596671,
    outline: 0x87929D,
    pencil: 0x2450C4,
    pencil_soft: 0xC9D7FA,
    fill: 0x2450C4,
    pressed: 0x14202B,
    key_edge: 0xC2CAD2,
    here: 0x8A5200,
    here_soft: 0xFBF0DA,
    safe: 0x3B6E22,
    safe_soft: 0xE8F1E2,
    loss: 0xC42B1C,
    loss_soft: 0xFBE9E7,
    loss_fill: 0xC42B1C,
};

const DARK: Palette = Palette {
    mode: ThemeMode::Dark,
    paper: 0x181818,
    desk: 0x0E0E0E,
    rim: 0xFFFFFF1A,
    brush: 0xFFFFFF12,
    hover: 0x262626,
    hover_soft: 0x1F1F1F,
    raised: 0xFFFFFF1F,
    line: 0x303030,
    ink: 0xEDEDEB,
    graphite: 0xC4C4C0,
    faded: 0x969691,
    outline: 0x7A7A75,
    pencil: 0x7C9FF7,
    pencil_soft: 0x2C3F75,
    fill: 0x3561D8,
    pressed: 0x2450C4,
    key_edge: 0x4A4A47,
    here: 0xD9A54A,
    here_soft: 0x38331F,
    safe: 0x86B86A,
    safe_soft: 0x233020,
    loss: 0xF08A7E,
    loss_soft: 0x3D2320,
    loss_fill: 0xC42B1C,
};

thread_local! {
    static WORN: Cell<&'static Palette> = const { Cell::new(&LIGHT) };
}

const FONTS: [&[u8]; 5] = [
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-Regular.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-Medium.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/SchibstedGrotesk-Bold.ttf"),
];

pub fn palette() -> &'static Palette {
    WORN.get()
}

pub fn install(cx: &mut App) {
    if let Err(error) = cx
        .text_system()
        .add_fonts(FONTS.map(Cow::Borrowed).to_vec())
    {
        eprintln!("tri: {error}");
    }
    dress(cx);
}

pub fn dress(cx: &mut App) {
    let mode: ThemeMode = cx.window_appearance().into();
    WORN.set(match mode {
        ThemeMode::Light => &LIGHT,
        ThemeMode::Dark => &DARK,
    });
    Theme::change(palette().mode, None, cx);
    Theme::update(cx, |theme| paint(theme, palette()));
}

pub fn pane() -> Rgba {
    rgb(palette().desk).alpha(HAZE)
}

pub const fn size(side: f32) -> Rems {
    rems(side / BODY)
}

pub fn pixels(side: f32, cx: &App) -> Pixels {
    size(side).to_pixels(cx.theme().font_size)
}

pub fn font(family: &'static str, weight: FontWeight) -> Font {
    Font {
        family: family.into(),
        weight,
        ..Default::default()
    }
}

fn paint(theme: &mut Theme, palette: &Palette) {
    theme.font_family = TEXT.into();
    theme.mono_font_family = CODE.into();
    theme.font_size = px(BODY);
    theme.mono_font_size = px(MONO);
    theme.radius = px(6.);
    theme.radius_lg = px(10.);
    theme.window_radius = px(10.);
    theme.title_bar = rgb(palette.paper).into();
    theme.title_bar_border = rgb(palette.paper).into();
    theme.background = rgb(palette.paper).into();
    theme.foreground = rgb(palette.ink).into();
    theme.muted = rgb(palette.desk).into();
    theme.muted_foreground = rgb(palette.faded).into();
    theme.border = rgb(palette.line).into();
    theme.accent = rgb(palette.hover).into();
    theme.accent_foreground = rgb(palette.ink).into();
    theme.selection = rgb(palette.pencil_soft).into();
    theme.ring = rgb(palette.pencil).into();
    theme.primary = rgb(palette.fill).into();
    theme.primary_hover = rgb(palette.pressed).into();
    theme.primary_active = rgb(palette.pressed).into();
    theme.primary_foreground = rgb(WHITE).into();
    theme.button_primary = rgb(palette.fill).into();
    theme.button_primary_hover = rgb(palette.pressed).into();
    theme.button_primary_active = rgb(palette.pressed).into();
    theme.button_primary_foreground = rgb(WHITE).into();
    theme.success = rgb(palette.safe).into();
    theme.danger = rgb(palette.loss_fill).into();
    theme.danger_foreground = rgb(WHITE).into();
    theme.button_danger = rgb(palette.loss_fill).into();
    theme.button_danger_hover = rgb(palette.loss_fill).alpha(0.85).into();
    theme.button_danger_active = rgb(palette.loss_fill).alpha(0.85).into();
    theme.button_danger_foreground = rgb(WHITE).into();
    theme.input = rgb(palette.key_edge).into();
    if theme.is_dark() {
        theme.popover = rgb(palette.paper).into();
        theme.popover_foreground = rgb(palette.ink).into();
        theme.overlay = rgba(SHADE).into();
    }
}
