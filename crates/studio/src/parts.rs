//! The small things that the window is made of, as Lumen's error window has them.

use rune::{Align, El, Icon, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant};

use crate::studio::Studio;
use crate::theme::*;

impl Look {
    /// Something that stands out from the page.
    pub fn raise(&self, it: El, radius: f32) -> El {
        self.lift().into_iter().fold(it.radius(radius).fill(self.raised), El::box_shadow)
    }

    /// A page or a panel: a card on the shell.
    pub fn card(&self, it: El) -> El {
        it.radius(CARD).fill(self.page).border(1.0, self.line).clip_rounded(CARD)
    }

    /// The small box with an icon before a title.
    pub fn tile(&self, image: &'static Icon) -> El {
        let inside = icon(image, 13.0).color(self.soft);
        self.raise(row().size(22.0, 22.0).center().child(inside), 6.0).a11y_hidden()
    }

    /// A button that is only an icon.
    pub fn icon_button(
        &self,
        key: &'static str,
        image: &'static Icon,
        label: &str,
        act: impl Fn(&mut Studio, &mut Tx) + 'static,
    ) -> El {
        IconButton::new(image)
            .variant(IconButtonVariant::GhostMuted)
            .label(label)
            .help(label)
            .on_press(act)
            .build(&self.kit)
            .key(key)
    }

    /// The key that does the same as what it is on.
    pub fn keycap(&self, keys: &str) -> El {
        row()
            .h(18.0)
            .px(5.0)
            .radius(4.0)
            .border(1.0, self.line)
            .center()
            .child(text(keys).font(KEY).color(self.faint))
            .a11y_hidden()
    }

    /// What a page says when it has nothing to show.
    pub fn empty(&self, image: &'static Icon, title: &str, more: &str) -> El {
        let circle = row().size(42.0, 42.0).radius(BLOCK).fill(self.select).center();
        col()
            .key("empty")
            .items_center()
            .child(circle.child(icon(image, 18.0).color(self.soft)).a11y_hidden())
            .child(text(title).font(TITLE).color(self.ink).mt(18.0))
            .child(
                text(more)
                    .font(BODY)
                    .color(self.muted)
                    .wrap()
                    .align(Align::Center)
                    .max_w(300.0)
                    .mt(2.0),
            )
    }

    /// A line of a table: what something is, and its value at the other end.
    pub fn fact(&self, name: &str, value: String) -> El {
        row()
            .key(name.to_owned())
            .w_full()
            .min_h(32.0)
            .gap(16.0)
            .items_center()
            .child(text(name).font(BODY).color(self.muted))
            .child(el().grow(1.0))
            .child(text(value).font(BODY).color(self.ink).selectable(true).truncate())
    }

    /// A line that keeps two things apart.
    pub fn rule(&self) -> El {
        el().w_full().h(1.0).fill(self.line).a11y_hidden()
    }
}

/// Text on one line, cut where the room ends.
pub fn line(words: &str, style: TextStyle, color: rune::Color) -> El {
    text(words).font(style).color(color).truncate().shrink()
}

/// How a key held with the system's command key is written.
pub fn command(key: &str) -> String {
    if cfg!(target_os = "macos") { format!("⌘{key}") } else { format!("Ctrl {key}") }
}
