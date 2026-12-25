//! The tools, and how somebody has set them.

use super::draw::{Brush, Flood};
use super::image::{Join, Rgba};
use super::stroke::{Again, Ink};

/// What the pointer does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tool {
    /// Draws freely.
    #[default]
    Pencil,
    /// Sprays around where it is held, for as long as it is.
    Spray,
    /// Takes away what is there.
    Eraser,
    /// Takes a colour from the sprite.
    Picker,
    /// Pours a colour on what touches.
    Fill,
    /// Goes from one colour to the other.
    Gradient,
    /// Draws a straight line.
    Line,
    /// Draws a line that is then bent twice.
    Curve,
    /// Draws a rectangle.
    Rectangle,
    /// Draws an ellipse.
    Ellipse,
    /// Draws freely, and fills what it went around.
    Contour,
    /// Draws from corner to corner, and fills that.
    Polygon,
    /// Mixes a pixel with those around it.
    Blur,
    /// Puts pixels somewhere near.
    Jumble,
    /// Chooses a rectangle.
    Select,
    /// Chooses an ellipse.
    SelectEllipse,
    /// Chooses what it went around.
    Lasso,
    /// The same, from corner to corner.
    SelectPolygon,
    /// Chooses what has the same colour.
    Wand,
    /// Moves what is on a layer, or what is chosen.
    Move,
    /// Marks a part of the sprite, which gets a name.
    Slice,
    /// Writes where it is clicked.
    Text,
    /// Moves the sheet of paper, and nothing on it.
    Hand,
    /// Looks closer, or from further away.
    Zoom,
}

impl Tool {
    /// Whether it chooses pixels.
    pub fn selects(self) -> bool {
        use Tool::*;
        matches!(self, Select | SelectEllipse | Lasso | SelectPolygon | Wand)
    }

    /// Whether it leaves what its brush looks like.
    pub fn has_brush(self) -> bool {
        use Tool::*;
        matches!(
            self,
            Pencil
                | Spray
                | Eraser
                | Line
                | Curve
                | Rectangle
                | Ellipse
                | Contour
                | Polygon
                | Blur
                | Jumble
        )
    }

    /// Whether it draws with a colour.
    pub fn has_ink(self) -> bool {
        use Tool::*;
        (self.has_brush() && !matches!(self, Eraser | Blur | Jumble))
            || matches!(self, Fill | Gradient)
    }

    /// Whether it makes a shape that can be filled.
    pub fn is_shape(self) -> bool {
        use Tool::*;
        matches!(self, Rectangle | Ellipse | Contour | Polygon)
    }

    /// What undoing it is called.
    pub fn done(self) -> &'static str {
        use Tool::*;
        match self {
            Pencil => "Pencil",
            Spray => "Spray",
            Eraser => "Eraser",
            Fill => "Fill",
            Gradient => "Gradient",
            Line => "Line",
            Curve => "Curve",
            Rectangle => "Rectangle",
            Ellipse => "Ellipse",
            Contour => "Contour",
            Polygon => "Polygon",
            Blur => "Blur",
            Jumble => "Jumble",
            Select | SelectEllipse | Lasso | SelectPolygon | Wand => "Selection",
            Slice => "Slice",
            Text => "Text",
            Picker | Move | Hand | Zoom => "Move",
        }
    }
}

/// Everything that can be set about them. It belongs to the app and not to a sprite.
#[derive(Clone, Debug, PartialEq)]
pub struct Tools {
    /// The one that is used.
    pub tool: Tool,
    /// What is drawn with.
    pub brush: Brush,
    /// What is erased with, which most people want larger.
    pub eraser: Brush,
    /// What is done with the colour.
    pub ink: Ink,
    /// How much of the paint is seen, up to 255.
    pub opacity: u8,
    /// The colour of the left button.
    pub front: Rgba,
    /// The colour of the right one.
    pub back: Rgba,
    /// The colours that shading goes through.
    pub shades: Vec<Rgba>,
    /// Whether a thin line has no corners.
    pub is_perfect: bool,
    /// How far the brush stays behind the pointer, in pixels, so that a line gets calm.
    pub calm: f32,
    /// Whether a pen makes the brush larger the harder it is pressed.
    pub is_pressed: bool,
    /// Whether a rectangle or an ellipse is filled.
    pub is_filled: bool,
    /// Whether a contour or a polygon is filled once it is closed.
    pub is_solid: bool,
    /// How round the corners of a rectangle are.
    pub round: i32,
    /// How paint is poured, and what the wand chooses.
    pub flood: Flood,
    /// Whether pouring, choosing and picking look at every layer.
    pub is_all_layers: bool,
    /// Whether a gradient goes outwards from where it begins.
    pub is_radial: bool,
    /// How large the pattern is that a gradient is made of: 2, 4 or 8, or 0 for a smooth one.
    pub pattern: i32,
    /// How far the spray goes, and how much comes out.
    pub spray: [i32; 2],
    /// What a new choice does with the one before.
    pub join: Join,
    /// Where strokes are repeated.
    pub again: Again,
    /// Whether what is drawn stays in the tile where it began, in a sheet of tiles.
    pub is_in_tile: bool,
    /// Whether whole tiles are chosen and moved there.
    pub is_by_tile: bool,
    /// Whether slanted edges stay whole when something is turned.
    pub is_smooth: bool,
    /// Whether the layer that is clicked on is moved.
    pub is_auto: bool,
}

impl Default for Tools {
    fn default() -> Tools {
        Tools {
            tool: Tool::Pencil,
            brush: Brush::default(),
            eraser: Brush { size: 3, ..Brush::default() },
            ink: Ink::Paint,
            opacity: 255,
            front: [0, 0, 0, 255],
            back: [255, 255, 255, 255],
            shades: Vec::new(),
            is_perfect: false,
            calm: 0.0,
            is_pressed: false,
            is_filled: false,
            is_solid: true,
            round: 0,
            flood: Flood::default(),
            is_all_layers: false,
            is_radial: false,
            pattern: 0,
            spray: [8, 12],
            join: Join::Replace,
            again: Again::default(),
            is_in_tile: true,
            is_by_tile: true,
            is_smooth: true,
            is_auto: false,
        }
    }
}

impl Tools {
    /// The brush that is used now.
    pub fn held(&self) -> &Brush {
        if self.tool == Tool::Eraser { &self.eraser } else { &self.brush }
    }

    /// The same, to change it.
    pub fn held_mut(&mut self) -> &mut Brush {
        if self.tool == Tool::Eraser { &mut self.eraser } else { &mut self.brush }
    }
}
