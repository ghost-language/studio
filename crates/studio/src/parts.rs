//! The small things that the window is made of, as Lumen's error window has them.

use rune::{Align, Color, El, Icon, Shadow, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant};

use crate::commands::Command;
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

    /// A tile in a colour of its own with a white icon, as large as it is told to be.
    pub fn solid(&self, image: &'static Icon, colors: Solid, size: f32) -> El {
        let [top, bottom] = colors.map(Color::srgb);
        let ring = Shadow { spread: 0.5, color: Color::BLACK.alpha(0.2), ..Shadow::default() };
        row()
            .size(size, size)
            .center()
            .radius(size * 0.27)
            .gradient(top, bottom)
            .box_shadow(ring)
            .child(icon(image, size * 0.62).color(Color::WHITE))
            .a11y_hidden()
    }

    /// What a page or a dialog begins with: what it is about.
    pub fn hero(&self, image: &'static Icon, colors: Solid, name: &str, about: &str) -> El {
        col()
            .key("hero")
            .w_full()
            .items_center()
            .child(self.solid(image, colors, 52.0))
            .child(text(name).font(HERO).color(self.ink).mt(12.0))
            .child(text(about).font(BODY).color(self.muted).mt(3.0))
    }

    /// One of a few things to choose from that are easier shown than said.
    pub fn choice(&self, name: &str, picture: El, is_chosen: bool) -> El {
        let ring = if is_chosen { self.blue.ink } else { Color::TRANSPARENT };
        let picture = picture.radius(CONTROL).clip_rounded(CONTROL).border(1.0, self.edge);
        let font = if is_chosen { TITLE } else { BODY };
        col()
            .key(name.to_owned())
            .role("radio")
            .label(name.to_owned())
            .checked(is_chosen)
            .focusable(true)
            .items_center()
            .gap(7.0)
            .child(el().padding(3.0).radius(CARD).border(2.0, ring).child(picture))
            .child(text(name).font(font).color(if is_chosen { self.ink } else { self.soft }))
    }

    /// Rows that belong together, with a line between each two.
    pub fn group(&self, rows: impl IntoIterator<Item = El>) -> El {
        let mut group = col()
            .w_full()
            .radius(BLOCK)
            .fill(self.hover)
            .border(1.0, self.line)
            .clip_rounded(BLOCK);
        for (at, row) in rows.into_iter().enumerate() {
            if at > 0 {
                group = group.child(el().w_full().px(14.0).child(self.rule()));
            }
            group = group.child(row);
        }
        group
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

    /// A button for a command that is only its icon.
    pub fn command_button(&self, key: &'static str, command: Command, studio: &Studio) -> El {
        self.icon_button(key, command.icon(), command.name(studio), move |studio, tx| {
            command.run(studio, tx);
        })
        .help_keys(command.keys())
        .disabled(!command.can(studio))
    }

    /// The key that does the same as what it is on.
    pub fn keycap(&self, keys: &str) -> El {
        self.key_in(keys, self.faint)
    }

    /// A key that is told about, and not only on the side.
    pub fn key_in(&self, keys: &str, color: Color) -> El {
        row()
            .h(18.0)
            .px(5.0)
            .radius(4.0)
            .border(1.0, self.line)
            .center()
            .child(text(keys).font(KEY).color(color))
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
pub fn line(words: &str, style: TextStyle, color: Color) -> El {
    text(words).font(style).color(color).truncate().shrink()
}

/// How a key held with the system's command key is written.
pub fn command(key: &str) -> String {
    if cfg!(target_os = "macos") { format!("⌘{key}") } else { format!("Ctrl {key}") }
}
