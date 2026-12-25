//! Where a preview is looked at from: how large it is drawn, and which part of it is seen.

use std::cell::Cell;

/// How large a preview can be drawn. Whole numbers keep every pixel of a picture the same size.
const STEPS: [f32; 21] = [
    0.031_25, 0.062_5, 0.125, 0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0,
    24.0, 32.0, 40.0, 48.0, 64.0,
];
/// A preview that fits by itself isn't drawn larger than this.
const MOST_TO_FIT: f32 = 32.0;
/// How much is left free around a preview that fits, on each side.
const FREE: f32 = 8.0;
/// How much of a preview always stays in sight.
const IN_SIGHT: f32 = 48.0;

/// Looks at something that is `size` large through an opening that is `room` large. All places
/// are in points from the opening's top left corner.
pub struct Camera {
    size: [f32; 2],
    /// How large the opening was when it was drawn last.
    room: Cell<[f32; 2]>,
    /// How many times its own size it is drawn, or `None` to let it fit.
    zoom: Option<f32>,
    /// How far its middle is from the middle of the opening.
    away: [f32; 2],
    /// What `away` was when somebody took hold of it.
    held: Option<[f32; 2]>,
    /// How far a wheel has turned since the last step.
    turned: f32,
}

impl Camera {
    pub fn new(width: u32, height: u32) -> Camera {
        Camera {
            size: [width.max(1) as f32, height.max(1) as f32],
            room: Cell::new([0.0; 2]),
            zoom: None,
            away: [0.0; 2],
            held: None,
            turned: 0.0,
        }
    }

    /// Takes another size, and looks from where it did.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = Camera::new(width, height).size;
    }

    /// Whether the other one looks at something as large.
    pub fn is_like(&self, other: &Camera) -> bool {
        self.size == other.size
    }

    /// Says how large the opening is.
    pub fn set_room(&self, room: [f32; 2]) {
        self.room.set(room);
    }

    pub fn is_fitting(&self) -> bool {
        self.zoom.is_none()
    }

    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// How many times its own size it is drawn.
    pub fn zoom(&self) -> f32 {
        self.zoom.unwrap_or_else(|| self.zoom_to_fit())
    }

    /// The largest whole number of times that fits, or less than once if that doesn't.
    fn zoom_to_fit(&self) -> f32 {
        let room = self.room.get();
        let zoom = (0..2)
            .map(|side| (room[side] - 2.0 * FREE) / self.size[side])
            .fold(f32::INFINITY, f32::min);
        if zoom >= 1.0 { zoom.floor().min(MOST_TO_FIT) } else { zoom.max(0.001) }
    }

    /// Where it is drawn: left, top, width and height.
    pub fn place(&self) -> [f32; 4] {
        let (room, zoom) = (self.room.get(), self.zoom());
        let away = self.kept_in_sight(self.away, zoom);
        let [width, height] = self.size.map(|side| side * zoom);
        // On whole points, so that the pixels of a picture are sharp.
        [
            ((room[0] - width) / 2.0 + away[0]).round(),
            ((room[1] - height) / 2.0 + away[1]).round(),
            width,
            height,
        ]
    }

    fn kept_in_sight(&self, away: [f32; 2], zoom: f32) -> [f32; 2] {
        let room = self.room.get();
        std::array::from_fn(|side| {
            let most = ((self.size[side] * zoom + room[side]) / 2.0 - IN_SIGHT).max(0.0);
            away[side].clamp(-most, most)
        })
    }

    /// The part of it that is seen through the opening: left, top, width and height, in its own
    /// measure. It can be more than there is.
    pub fn sight(&self) -> [f32; 4] {
        let ([left, top, ..], zoom, room) = (self.place(), self.zoom(), self.room.get());
        [-left / zoom, -top / zoom, room[0] / zoom, room[1] / zoom]
    }

    /// Draws it in the middle again, as large as it fits.
    pub fn fit(&mut self) {
        (self.zoom, self.away, self.held) = (None, [0.0; 2], None);
    }

    /// Draws it so many times its size. What is at a place stays there, or in the middle.
    pub fn zoom_to(&mut self, zoom: f32, at: Option<[f32; 2]>) {
        let least = STEPS[0].min(self.zoom_to_fit());
        let (before, zoom) = (self.zoom(), zoom.clamp(least, STEPS[STEPS.len() - 1]));
        let (room, away) = (self.room.get(), self.kept_in_sight(self.away, before));
        let moved = std::array::from_fn(|side| {
            let at = at.map_or(0.0, |at| at[side] - room[side] / 2.0);
            at - (at - away[side]) * zoom / before
        });
        self.away = self.kept_in_sight(moved, zoom);
        self.zoom = Some(zoom);
    }

    /// Goes to the next larger step.
    pub fn closer(&mut self, at: Option<[f32; 2]>) {
        let zoom = self.zoom() * 1.001;
        if let Some(next) = STEPS.into_iter().find(|step| *step > zoom) {
            self.zoom_to(next, at);
        }
    }

    /// Goes to the next smaller step.
    pub fn further(&mut self, at: Option<[f32; 2]>) {
        let zoom = self.zoom() * 0.999;
        if let Some(next) = STEPS.into_iter().rev().find(|step| *step < zoom) {
            self.zoom_to(next, at);
        }
    }

    /// Goes a step for each notch that a wheel turns. Some wheels turn by parts of one.
    pub fn turn(&mut self, notches: f32, at: [f32; 2]) {
        if self.turned * notches < 0.0 {
            self.turned = 0.0;
        }
        self.turned += notches;
        while self.turned >= 0.99 {
            self.turned = (self.turned - 1.0).max(0.0);
            self.closer(Some(at));
        }
        while self.turned <= -0.99 {
            self.turned = (self.turned + 1.0).min(0.0);
            self.further(Some(at));
        }
    }

    /// Brings a place on what it looks at into the middle.
    pub fn look_at(&mut self, at: [f32; 2]) {
        let zoom = self.zoom();
        let away = [0, 1].map(|side| (self.size[side] / 2.0 - at[side]) * zoom);
        self.move_from(away, [0.0; 2]);
    }

    /// Moves it.
    pub fn move_by(&mut self, by: [f32; 2]) {
        self.move_from(self.away, by);
    }

    fn move_from(&mut self, from: [f32; 2], by: [f32; 2]) {
        // Once it is moved it doesn't fit by itself any more.
        let zoom = self.zoom();
        self.zoom = Some(zoom);
        self.away = self.kept_in_sight([from[0] + by[0], from[1] + by[1]], zoom);
    }

    /// Takes hold of it.
    pub fn hold(&mut self) {
        self.held = Some(self.away);
    }

    /// Moves it so far from where somebody took hold of it.
    pub fn pull(&mut self, by: [f32; 2]) {
        if let Some(from) = self.held.filter(|_| by != [0.0; 2]) {
            self.move_from(from, by);
        }
    }

    pub fn let_go(&mut self) {
        self.held = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(size: [u32; 2], room: [f32; 2]) -> Camera {
        let camera = Camera::new(size[0], size[1]);
        camera.set_room(room);
        camera
    }

    /// Which part of the preview is at a place.
    fn seen(camera: &Camera, at: [f32; 2]) -> [f32; 2] {
        let [left, top, ..] = camera.place();
        [(at[0] - left) / camera.zoom(), (at[1] - top) / camera.zoom()]
    }

    #[test]
    fn fits_by_whole_numbers_and_shrinks_what_is_too_large() {
        assert_eq!(camera([16, 16], [116.0, 200.0]).zoom(), 6.0);
        assert_eq!(camera([16, 16], [116.0, 200.0]).place(), [10.0, 52.0, 96.0, 96.0]);
        assert_eq!(camera([1, 1], [900.0, 900.0]).zoom(), 32.0);
        assert_eq!(camera([400, 100], [216.0, 216.0]).zoom(), 0.5);
        assert!(camera([16, 16], [0.0, 0.0]).zoom() > 0.0);
    }

    #[test]
    fn what_is_under_the_pointer_stays_there() {
        let mut camera = camera([64, 64], [400.0, 300.0]);
        let at = [250.0, 100.0];
        let before = seen(&camera, at);
        for _ in 0..3 {
            camera.closer(Some(at));
        }
        let after = seen(&camera, at);
        assert!(camera.zoom() > 4.0);
        assert!((before[0] - after[0]).abs() < 0.2 && (before[1] - after[1]).abs() < 0.2);
    }

    #[test]
    fn goes_by_steps_and_stops_at_the_last() {
        let mut camera = camera([100, 100], [271.0, 271.0]);
        assert_eq!(camera.zoom(), 2.0);
        camera.closer(None);
        assert_eq!(camera.zoom(), 3.0);
        camera.zoom_to(2.5, None);
        camera.further(None);
        assert_eq!(camera.zoom(), 2.0);
        for _ in 0..40 {
            camera.closer(None);
        }
        assert_eq!(camera.zoom(), 64.0);
        for _ in 0..40 {
            camera.further(None);
        }
        assert_eq!(camera.zoom(), STEPS[0]);
        camera.fit();
        assert_eq!((camera.zoom(), camera.is_fitting()), (2.0, true));
    }

    #[test]
    fn a_wheel_that_turns_by_parts_of_a_notch_adds_them_up() {
        let mut camera = camera([100, 100], [271.0, 271.0]);
        for _ in 0..3 {
            camera.turn(0.25, [0.0; 2]);
        }
        assert_eq!(camera.zoom(), 2.0);
        camera.turn(0.25, [0.0; 2]);
        assert_eq!(camera.zoom(), 3.0);
        camera.turn(-2.0, [0.0; 2]);
        assert_eq!(camera.zoom(), 1.0);
    }

    #[test]
    fn some_of_it_always_stays_in_sight() {
        let mut camera = camera([100, 100], [216.0, 216.0]);
        camera.move_by([9000.0, -9000.0]);
        let [left, top, _, height] = camera.place();
        assert_eq!(216.0 - left, IN_SIGHT);
        assert_eq!(top + height, IN_SIGHT);
    }

    #[test]
    fn is_pulled_from_where_it_was_held() {
        let mut camera = camera([100, 100], [271.0, 271.0]);
        camera.hold();
        camera.pull([0.0; 2]);
        assert!(camera.is_fitting(), "a click alone changes nothing");
        camera.pull([10.0, 0.0]);
        camera.pull([20.0, 5.0]);
        assert_eq!(camera.away, [20.0, 5.0]);
        camera.let_go();
        camera.pull([90.0, 90.0]);
        assert_eq!(camera.away, [20.0, 5.0]);
    }
}
