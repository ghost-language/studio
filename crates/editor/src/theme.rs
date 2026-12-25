//! The one look of the app: the colours, letters and measurements of Lumen's error window.
//!
//! Everything that is drawn takes its colours from here, and so do the widgets of Rune's
//! kit, which read them from `Look::kit`.

use std::cell::RefCell;
use std::rc::Rc;

use rune::text::measure;
use rune::{Color, Pixels, Shadow, TextStyle};
use rune_kit::syntax::{Syntax, SyntaxTheme};
use rune_kit::{
    ButtonMetrics, BySize, DialogMetrics, FieldMetrics, FocusRingMetrics, IconButtonMetrics, Kit,
    MenuMetrics, Palette, PopoverMetrics, PopupRowMetrics, Radius, StateColors, Type,
};

/// The fonts, which are in the program.
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../../../resources/fonts/inter.ttf"),
    include_bytes!("../../../resources/fonts/mono.ttf"),
];
/// What the fonts are called: the one for text, and the one for code.
pub const FAMILIES: (&str, &str) = ("Inter", "JetBrains Mono");

pub const BRAND: TextStyle = TextStyle::new(14.0, 500.0).lh(18.0);
pub const TITLE: TextStyle = TextStyle::new(13.0, 500.0).lh(20.0);
pub const BODY: TextStyle = TextStyle::new(13.0, 400.0).lh(20.0);
pub const BUTTON: TextStyle = TextStyle::new(12.5, 500.0).lh(18.0);
pub const SMALL: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);
pub const HEADING: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
/// What a page of the settings is called, and a part of one.
pub const PAGE: TextStyle = TextStyle::new(15.0, 600.0).lh(20.0);
pub const PART: TextStyle = TextStyle::new(13.0, 600.0).lh(20.0);
/// The name of the app, under its picture.
pub const HERO: TextStyle = TextStyle::new(20.0, 600.0).lh(26.0);
/// What sort of failure it is.
pub const BADGE: TextStyle = TextStyle::new(10.5, 600.0).lh(16.0);
pub const KEY: TextStyle = TextStyle::new(11.0, 400.0).lh(18.0);
pub const CODE: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(20.0);

/// How tall the band with the tabs is.
pub const HEAD: f32 = 35.0;
/// How round the corners of the tab are that is seen.
pub const ROUND: f32 = 6.0;

/// How round things are, by what they are.
pub const CARD: f32 = 10.0;
pub const BLOCK: f32 = 9.0;
pub const CONTROL: f32 = 7.0;

/// A colour for what is written, and the one behind it.
#[derive(Clone, Copy)]
pub struct Tint {
    pub ink: Color,
    pub back: Color,
}

/// The two colours of a tile, from its top to its bottom. They are the same in the dark.
pub type Solid = [u32; 2];
pub const GREY: Solid = [0x9a9aa2, 0x74747c];
pub const ORANGE: Solid = [0xffb04a, 0xf08a1c];
pub const GREEN: Solid = [0x5fd183, 0x2fa75a];
pub const BLUE: Solid = [0x5aa9ff, 0x2379ea];
pub const RED: Solid = [0xff7d73, 0xe5483d];
pub const TEAL: Solid = [0x4fcfd6, 0x1f9aa8];
pub const PURPLE: Solid = [0xb98bf7, 0x8a55dd];

/// Every colour there is, dark or light.
pub struct Look {
    pub is_dark: bool,
    /// What is behind everything.
    pub shell: Color,
    /// What is on a page or a panel.
    pub page: Color,
    /// What stands out from a page, such as a button.
    pub raised: Color,
    /// What holds code or a picture.
    pub block: Color,
    pub ink: Color,
    /// What is read for longer: a little quieter than a title.
    pub prose: Color,
    pub soft: Color,
    pub muted: Color,
    pub faint: Color,
    pub line: Color,
    /// A line that is to be seen more.
    pub edge: Color,
    pub hover: Color,
    pub select: Color,
    pub red: Tint,
    pub amber: Tint,
    pub green: Tint,
    pub blue: Tint,
    pub purple: Tint,
    pub cyan: Tint,
    /// The colours of code, which are those of the error window. It gives names none, and here
    /// what is called is blue and a class green.
    pub syntax: SyntaxTheme,
    /// What is behind a picture, so that what is see-through is seen to be, and neither a
    /// light picture nor a dark one is lost on it. It is repeated.
    pub checks: Pixels,
    /// The letters of code, and of what a game prints.
    pub code: TextStyle,
    pub output: TextStyle,
    /// The same for the widgets of Rune's kit.
    pub kit: Kit,
}

/// Four squares in two greys.
fn checks(is_dark: bool) -> Pixels {
    let [one, other] = if is_dark { [0x3a, 0x44] } else { [0xc4, 0xcf] };
    let pixels = [one, other, other, one].into_iter().flat_map(|grey| [grey, grey, grey, 255]);
    Pixels::from_rgba(2, 2, pixels.collect())
}

thread_local! {
    static LOOKS: RefCell<[Rc<Look>; 2]> =
        RefCell::new([false, true].map(|is_dark| Rc::new(Look::new(is_dark))));
}

impl Look {
    /// The look in the dark or in the light, with the letters that it had last.
    pub fn of(is_dark: bool) -> Rc<Look> {
        LOOKS.with_borrow(|looks| Rc::clone(&looks[usize::from(is_dark)]))
    }

    /// The same with these letters. It is made only when they have changed.
    pub fn with(is_dark: bool, code: TextStyle, output: TextStyle) -> Rc<Look> {
        LOOKS.with_borrow_mut(|looks| {
            let look = &mut looks[usize::from(is_dark)];
            if (look.code, look.output) != (code, output) {
                *look = Rc::new(Look { code, output, ..Look::new(is_dark) });
            }
            Rc::clone(look)
        })
    }

    /// How wide a letter is of what a game prints. They all are as wide.
    pub fn letter(&self) -> f32 {
        measure("0000000000", &[], self.output, None).0 / 10.0
    }

    /// The same for code.
    pub fn letter_of_code(&self) -> f32 {
        measure("0000000000", &[], self.code, None).0 / 10.0
    }

    fn new(is_dark: bool) -> Look {
        let rgb = Color::srgb;
        let plain = |dark, light| rgb(if is_dark { dark } else { light });
        let on =
            |alpha| if is_dark { Color::WHITE.alpha(alpha) } else { Color::BLACK.alpha(alpha) };
        let either = |dark: f32, light: f32| if is_dark { dark } else { light };
        let tint = |dark: [u32; 2], light: [u32; 2]| {
            let [ink, back] = if is_dark { dark } else { light };
            Tint { ink: rgb(ink), back: rgb(back) }
        };
        let mut look = Look {
            is_dark,
            shell: plain(0x0e0e10, 0xf8f8f8),
            page: plain(0x141416, 0xffffff),
            raised: plain(0x1b1b1e, 0xffffff),
            block: plain(0x222225, 0xf7f7f7),
            ink: on(either(0.9, 0.88)),
            prose: on(either(0.76, 0.76)),
            soft: on(either(0.62, 0.61)),
            muted: on(0.45),
            faint: on(either(0.28, 0.27)),
            line: on(either(0.08, 0.06)),
            edge: on(either(0.18, 0.16)),
            hover: on(either(0.045, 0.03)),
            select: on(either(0.08, 0.055)),
            red: tint([0xff8a7a, 0x421f1f], [0xcf3012, 0xfde9e5]),
            amber: tint([0xf4bf75, 0x3a2f22], [0x9a5b00, 0xfdf1dc]),
            green: tint([0x7dcf9f, 0x25332d], [0x1e7a47, 0xe4f1ea]),
            blue: tint([0x7cc3fe, 0x212d39], [0x0a6fc2, 0xe0f2ff]),
            purple: tint([0xc59cf6, 0x2f273b], [0x7f42c4, 0xf4ebfc]),
            cyan: tint([0x76d1ec, 0x203138], [0x0e7490, 0xe1f4fa]),
            syntax: SyntaxTheme::neutral(is_dark),
            checks: checks(is_dark),
            code: CODE,
            output: CODE,
            kit: Kit::neutral(is_dark),
        };
        look.kit = look.make_kit();
        look.syntax = look.make_syntax();
        look
    }

    /// The shadow and the thin line of what stands out from a page.
    pub fn lift(&self) -> Vec<Shadow> {
        let (shadow, ring) = if self.is_dark {
            (Color::BLACK.alpha(0.4), Color::WHITE.alpha(0.1))
        } else {
            (Color::BLACK.alpha(0.05), Color::BLACK.alpha(0.09))
        };
        vec![
            Shadow { y: 1.0, blur: 2.0, color: shadow, ..Shadow::default() },
            Shadow { spread: 0.5, color: ring, ..Shadow::default() },
        ]
    }

    /// The same for what lies over everything, such as a menu.
    pub fn float(&self) -> Vec<Shadow> {
        let shadow = Color::BLACK.alpha(if self.is_dark { 0.45 } else { 0.12 });
        let mut shadows = vec![Shadow { y: 8.0, blur: 24.0, color: shadow, ..Shadow::default() }];
        shadows.extend(self.lift());
        shadows
    }

    fn make_syntax(&self) -> SyntaxTheme {
        use Syntax::*;
        let mut theme = self.syntax;
        for (kind, color) in [
            (Keyword, self.purple.ink),
            (Operator, self.purple.ink),
            (String, self.amber.ink),
            (Regex, self.amber.ink),
            (Attribute, self.amber.ink),
            (Number, self.cyan.ink),
            (Function, self.blue.ink),
            (Property, self.blue.ink),
            (Link, self.blue.ink),
            (Type, self.green.ink),
            (Inserted, self.green.ink),
            (Deleted, self.red.ink),
            (Comment, self.muted),
            (Punctuation, self.muted),
            (Variable, self.ink),
            (Parameter, self.ink),
            (Heading, self.green.ink),
        ] {
            theme = theme.with(kind, color);
        }
        theme
    }

    fn make_kit(&self) -> Kit {
        let base = Kit::neutral(self.is_dark);
        let state = |tint: Tint| StateColors {
            bg: tint.back,
            fg: tint.ink,
            border: tint.ink.alpha(0.4),
            icon: tint.ink,
        };
        // What is chosen is black on white in the dark, and the other way around in the light.
        let (primary, on_primary) = if self.is_dark {
            (Color::srgb(0xf0f0f2), Color::srgb(0x121214))
        } else {
            (Color::srgb(0x141416), Color::WHITE)
        };
        let c = Palette {
            page: self.page,
            bg_base: self.page,
            bg_deep: self.shell,
            layer_01: self.raised,
            layer_02: self.block,
            layer_03: self.select,
            bg_inverse: primary,
            bg_contrast: primary,
            // What a switch is on that is off.
            layer_04: self.edge,
            bg_button_neutral: self.raised,
            bg_icon_button_contrast: primary,
            bg_accent: self.blue.ink,
            text_base: self.ink,
            text_muted: self.muted,
            text_faint: self.faint,
            text_inverse: on_primary,
            text_contrast: on_primary,
            text_accent: self.blue.ink,
            icon_base: self.ink,
            icon_muted: self.muted,
            icon_faint: self.faint,
            icon_inverse: on_primary,
            icon_contrast: on_primary,
            icon_accent: self.blue.ink,
            border_muted: self.line,
            border_base: self.line,
            border_focus: self.blue.ink,
            hover: self.hover,
            pressed: self.select,
            contrast_hover: on_primary.alpha(0.12),
            contrast_pressed: on_primary.alpha(0.2),
            scrim: Color::BLACK.alpha(if self.is_dark { 0.5 } else { 0.2 }),
            success: state(self.green),
            warning: state(self.amber),
            danger: state(self.red),
            info: state(self.blue),
            surface_raised: self.raised,
            surface_raised_base: self.raised,
            surface_raised_hover: self.hover,
            text_strong: self.ink,
            text_weak: self.muted,
            text_invert_strong: on_primary,
            std_icon: self.muted,
            std_icon_strong: self.ink,
            std_text: self.ink,
            ..base.c
        };
        // Neither these nor the measurements can be made whole, as they have parts of their own.
        let mut elevation = base.elevation.clone();
        elevation.raised = self.lift();
        elevation.floating = self.float();
        elevation.overlay = self.float();
        elevation.button_neutral = self.lift();
        elevation.button_contrast = self.lift()[..1].to_vec();
        let ty = Type {
            ui: BODY,
            ui_medium: BUTTON,
            ui_compact: BODY,
            small: SMALL,
            small_medium: HEADING,
            mono: CODE,
            ..base.ty
        };
        let button =
            |height, padding_x, icon| ButtonMetrics { height, padding_x, radius: CONTROL, icon };
        let only_icon = |size, icon| IconButtonMetrics { size, radius: 7.0, icon };
        let mut metrics = base.metrics;
        metrics.button = Some(BySize {
            mini: button(20.0, 7.0, 12.0),
            small: button(24.0, 9.0, 13.0),
            regular: button(28.0, 11.0, 14.0),
            large: button(32.0, 13.0, 15.0),
            extra_large: button(36.0, 15.0, 16.0),
        });
        metrics.icon_button = Some(BySize {
            mini: only_icon(20.0, 12.0),
            small: only_icon(24.0, 14.0),
            regular: only_icon(28.0, 16.0),
            large: only_icon(32.0, 18.0),
            extra_large: only_icon(36.0, 20.0),
        });
        metrics.field = Some(FieldMetrics {
            height: 30.0,
            padding_x: 8.0,
            radius: CONTROL,
            focus_width: 1.5,
            focus_offset: 0.0,
            ..FieldMetrics::kit(&base)
        });
        // The title is as tall as the button beside it, so that both are on one line.
        metrics.dialog = Some(DialogMetrics {
            radius: CARD,
            title: Some(TextStyle { size: 14.0, ..TITLE }.lh(28.0)),
            ..DialogMetrics::kit(&base)
        });
        metrics.focus_ring = Some(FocusRingMetrics { width: 1.5, offset: 0.5 });
        metrics.menu =
            Some(MenuMetrics { padding: 4.0, fill: Some(self.raised), ..MenuMetrics::kit(&base) });
        metrics.popover = Some(PopoverMetrics {
            min_width: 0.0,
            border_color: Some(self.edge),
            ..PopoverMetrics::kit(&base)
        });
        metrics.popup_row =
            Some(PopupRowMetrics { height: 28.0, radius: 6.0, ..PopupRowMetrics::kit(&base) });
        let radius = Radius { xs: 4.0, sm: 6.0, md: CONTROL, lg: CARD, xl: CARD };
        Kit { c, elevation, ty, radius, metrics, ..base }
    }
}
