//! How colours are laid over each other.

use super::image::Rgba;

/// How a layer is laid over the ones under it. The rules are those that the W3C wrote down for
/// every program, in *Compositing and Blending*.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Blend {
    /// It hides what is under it.
    #[default]
    Normal,
    /// Darker, as two slides on top of each other are.
    Multiply,
    /// Lighter, as two projectors on one wall are.
    Screen,
    /// Darker where it was dark, and lighter where it was light.
    Overlay,
    /// The darker of the two.
    Darken,
    /// The lighter of the two.
    Lighten,
    /// So much lighter that a bright colour glows.
    Dodge,
    /// So much darker that a dark colour burns in.
    Burn,
    /// As *Overlay*, but the layer decides which it is.
    HardLight,
    /// The same, much softer.
    SoftLight,
    /// How far they are apart.
    Difference,
    /// As *Difference*, with less contrast.
    Exclusion,
    /// Both added up.
    Add,
    /// One taken from the other.
    Subtract,
    /// The hue of the layer on what is under it.
    Hue,
    /// How colourful the layer is.
    Saturation,
    /// Its hue and how colourful it is.
    Color,
    /// How light it is.
    Luminosity,
}

impl Blend {
    /// Every one, in the order they are listed.
    pub const ALL: [Blend; 18] = [
        Blend::Normal,
        Blend::Multiply,
        Blend::Screen,
        Blend::Overlay,
        Blend::Darken,
        Blend::Lighten,
        Blend::Dodge,
        Blend::Burn,
        Blend::HardLight,
        Blend::SoftLight,
        Blend::Difference,
        Blend::Exclusion,
        Blend::Add,
        Blend::Subtract,
        Blend::Hue,
        Blend::Saturation,
        Blend::Color,
        Blend::Luminosity,
    ];

    /// What it is called, for somebody to read.
    pub fn title(self) -> &'static str {
        match self {
            Blend::Normal => "Normal",
            Blend::Multiply => "Multiply",
            Blend::Screen => "Screen",
            Blend::Overlay => "Overlay",
            Blend::Darken => "Darken",
            Blend::Lighten => "Lighten",
            Blend::Dodge => "Color Dodge",
            Blend::Burn => "Color Burn",
            Blend::HardLight => "Hard Light",
            Blend::SoftLight => "Soft Light",
            Blend::Difference => "Difference",
            Blend::Exclusion => "Exclusion",
            Blend::Add => "Add",
            Blend::Subtract => "Subtract",
            Blend::Hue => "Hue",
            Blend::Saturation => "Saturation",
            Blend::Color => "Color",
            Blend::Luminosity => "Luminosity",
        }
    }

    /// What it is called in a file.
    pub fn name(self) -> &'static str {
        match self {
            Blend::Normal => "normal",
            Blend::Multiply => "multiply",
            Blend::Screen => "screen",
            Blend::Overlay => "overlay",
            Blend::Darken => "darken",
            Blend::Lighten => "lighten",
            Blend::Dodge => "color-dodge",
            Blend::Burn => "color-burn",
            Blend::HardLight => "hard-light",
            Blend::SoftLight => "soft-light",
            Blend::Difference => "difference",
            Blend::Exclusion => "exclusion",
            Blend::Add => "add",
            Blend::Subtract => "subtract",
            Blend::Hue => "hue",
            Blend::Saturation => "saturation",
            Blend::Color => "color",
            Blend::Luminosity => "luminosity",
        }
    }

    /// The one with that name in a file.
    pub fn of(name: &str) -> Option<Blend> {
        Blend::ALL.into_iter().find(|it| it.name() == name)
    }

    /// The colour of the layer once it knows what is under it. All of it is from 0 to 1.
    fn mix(self, under: [f32; 3], over: [f32; 3]) -> [f32; 3] {
        let each = |mix: fn(f32, f32) -> f32| std::array::from_fn(|at| mix(under[at], over[at]));
        match self {
            Blend::Normal => over,
            Blend::Multiply => each(|b, s| b * s),
            Blend::Screen => each(|b, s| b + s - b * s),
            Blend::Overlay => each(|b, s| hard(s, b)),
            Blend::Darken => each(f32::min),
            Blend::Lighten => each(f32::max),
            Blend::Dodge => each(|b, s| match (b, s) {
                (0.0, _) => 0.0,
                (_, 1.0..) => 1.0,
                _ => (b / (1.0 - s)).min(1.0),
            }),
            Blend::Burn => each(|b, s| match (b, s) {
                (1.0.., _) => 1.0,
                (_, ..=0.0) => 0.0,
                _ => 1.0 - ((1.0 - b) / s).min(1.0),
            }),
            Blend::HardLight => each(hard),
            Blend::SoftLight => each(|b, s| {
                if s <= 0.5 {
                    return b - (1.0 - 2.0 * s) * b * (1.0 - b);
                }
                let light = if b <= 0.25 { ((16.0 * b - 12.0) * b + 4.0) * b } else { b.sqrt() };
                b + (2.0 * s - 1.0) * (light - b)
            }),
            Blend::Difference => each(|b, s| (b - s).abs()),
            Blend::Exclusion => each(|b, s| b + s - 2.0 * b * s),
            Blend::Add => each(|b, s| (b + s).min(1.0)),
            Blend::Subtract => each(|b, s| (b - s).max(0.0)),
            Blend::Hue => as_light(as_colorful(over, colorful(under)), light(under)),
            Blend::Saturation => as_light(as_colorful(under, colorful(over)), light(under)),
            Blend::Color => as_light(over, light(under)),
            Blend::Luminosity => as_light(under, light(over)),
        }
    }

    /// Lays a pixel over another.
    pub fn over(self, under: Rgba, over: Rgba, opacity: u8) -> Rgba {
        let alpha = times(over[3], opacity);
        if alpha == 0 {
            return under;
        }
        if under[3] == 0 || (self == Blend::Normal && alpha == 255) {
            return [over[0], over[1], over[2], alpha];
        }
        if self == Blend::Normal {
            return lay(under, [over[0], over[1], over[2], alpha]);
        }
        let part = |it: Rgba| [it[0], it[1], it[2]].map(|it| f32::from(it) / 255.0);
        let mixed = self.mix(part(under), part(over));
        let seen = f32::from(under[3]) / 255.0;
        // Where nothing is under it, it is as it was drawn.
        let color: [u8; 3] = std::array::from_fn(|at| {
            let was = f32::from(over[at]) / 255.0;
            ((was * (1.0 - seen) + mixed[at] * seen) * 255.0).round() as u8
        });
        lay(under, [color[0], color[1], color[2], alpha])
    }
}

/// So much of a part, both from 0 to 255.
pub fn times(one: u8, other: u8) -> u8 {
    let it = u32::from(one) * u32::from(other) + 127;
    (it / 255) as u8
}

/// Lays a pixel over another as paint, by how much can be seen through it.
fn lay(under: Rgba, over: Rgba) -> Rgba {
    let (behind, front) = (u32::from(under[3]), u32::from(over[3]));
    let all = front * 255 + behind * (255 - front);
    if all == 0 {
        return super::image::CLEAR;
    }
    let color = |at: usize| {
        let sum = u32::from(over[at]) * front * 255 + u32::from(under[at]) * behind * (255 - front);
        ((sum + all / 2) / all) as u8
    };
    [color(0), color(1), color(2), ((all + 127) / 255) as u8]
}

fn hard(b: f32, s: f32) -> f32 {
    if s <= 0.5 { b * 2.0 * s } else { b + (2.0 * s - 1.0) - b * (2.0 * s - 1.0) }
}

fn light([r, g, b]: [f32; 3]) -> f32 {
    0.3 * r + 0.59 * g + 0.11 * b
}

fn colorful(color: [f32; 3]) -> f32 {
    let (least, most) = ends(color);
    most - least
}

fn ends(color: [f32; 3]) -> (f32, f32) {
    let fold = |with: fn(f32, f32) -> f32| color.into_iter().reduce(with).unwrap_or(0.0);
    (fold(f32::min), fold(f32::max))
}

/// A colour that is as light as it is told to be.
fn as_light(color: [f32; 3], to: f32) -> [f32; 3] {
    let by = to - light(color);
    let color = color.map(|it| it + by);
    let (least, most) = ends(color);
    color.map(|it| {
        if least < 0.0 {
            to + (it - to) * to / (to - least)
        } else if most > 1.0 {
            to + (it - to) * (1.0 - to) / (most - to)
        } else {
            it
        }
    })
}

/// A colour that is as colourful as it is told to be.
fn as_colorful(color: [f32; 3], to: f32) -> [f32; 3] {
    let (least, most) = ends(color);
    color.map(|it| if most > least { (it - least) * to / (most - least) } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREY: Rgba = [128, 128, 128, 255];
    const RED: Rgba = [255, 0, 0, 255];

    #[test]
    fn paint_is_laid_over_paint() {
        let normal = |under, over, opacity| Blend::Normal.over(under, over, opacity);
        assert_eq!(normal(GREY, RED, 255), RED);
        assert_eq!(normal(GREY, RED, 0), GREY);
        assert_eq!(normal([0, 0, 0, 255], [255, 255, 255, 255], 128), [128, 128, 128, 255]);
        assert_eq!(normal([9, 9, 9, 0], RED, 100), [255, 0, 0, 100]);
        // Half over half is three quarters, with twice as much of the upper one.
        assert_eq!(normal([0, 0, 255, 128], [255, 0, 0, 128], 255), [170, 0, 85, 192]);
    }

    #[test]
    fn every_way_does_what_it_says() {
        let on = |blend: Blend, under, over| {
            let [r, g, b, a] = blend.over(under, over, 255);
            assert_eq!(a, 255);
            [r, g, b]
        };
        let (light, dark) = ([200, 200, 200, 255], [50, 50, 50, 255]);
        assert_eq!(on(Blend::Multiply, GREY, light), [100; 3]);
        assert_eq!(on(Blend::Screen, GREY, dark), [153; 3]);
        assert_eq!(on(Blend::Darken, light, dark), [50; 3]);
        assert_eq!(on(Blend::Lighten, light, dark), [200; 3]);
        assert_eq!(on(Blend::Difference, light, dark), [150; 3]);
        assert_eq!(on(Blend::Add, light, light), [255; 3]);
        assert_eq!(on(Blend::Subtract, dark, light), [0; 3]);
        // What only takes the hue leaves a grey as it is.
        assert_eq!(on(Blend::Hue, GREY, RED), [128; 3]);
        assert_eq!(on(Blend::Luminosity, GREY, light), [200; 3]);
        let [r, g, b] = on(Blend::Color, GREY, RED);
        assert!(r > g && g == b);
        for blend in Blend::ALL {
            assert_eq!(Blend::of(blend.name()), Some(blend));
            assert_eq!(blend.over([1, 2, 3, 0], RED, 255), RED, "{blend:?} on nothing");
            assert_eq!(blend.over(GREY, [1, 2, 3, 0], 255), GREY, "nothing with {blend:?}");
        }
    }
}
