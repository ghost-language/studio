//! The settings: a page for each thing, and beside them the list of the pages, as the system's
//! own settings have them. Each page begins with what it is about, and has its rows in groups.

use std::ops::Range;
use std::path::Path;

use rune::{Color, El, Icon, ScrollSpec, Span, Tx, col, el, icon, row, text};
use rune_kit::syntax::Syntax;
use rune_kit::{Button, ButtonVariant, Dialog, SegmentedControl, Switch, TextInput};
use studio_core::shown;

use crate::commands::Command;
use crate::files;
use crate::icons;
use crate::parts::line;
use crate::studio::Studio;
use crate::theme::*;

/// Where Lumen is got, what it is made of, and where somebody can say what is wrong with it.
const GET: &str = "https://github.com/ghost-language/lumen#install";
const SOURCE: &str = "https://github.com/ghost-language/lumen";
const ISSUES: &str = "https://github.com/ghost-language/lumen/issues";
const GHOST: &str = "https://github.com/ghost-language/ghost";

const SIZE: [f32; 2] = [760.0, 560.0];
const SIDE: f32 = 206.0;

/// A page of the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    General,
    Appearance,
    Playing,
    Keyboard,
    About,
}

impl Page {
    pub const ALL: [Page; 5] =
        [Page::General, Page::Appearance, Page::Playing, Page::Keyboard, Page::About];

    pub fn name(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Appearance => "Appearance",
            Page::Playing => "Playing",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    /// The key of it in the list.
    pub fn key(self) -> String {
        format!("page {}", self.name())
    }

    fn about(self) -> &'static str {
        match self {
            Page::General => "How Lumen starts, and where your games are.",
            Page::Appearance => "Light or dark, how files are listed, and how large code is.",
            Page::Playing => "What happens when you press Play.",
            Page::Keyboard => "Everything that has a key of its own.",
            Page::About => "A 2D game engine for games written in Ghost.",
        }
    }

    /// What can be found on it, besides its name.
    fn words(self) -> &'static str {
        match self {
            Page::General => "start last game open folder new games",
            Page::Appearance => "theme system light dark files tree type code size letters font",
            Page::Playing => "lumen run output prints choose engine",
            Page::Keyboard => "keys shortcuts commands",
            Page::About => "version source ghost problem report issue",
        }
    }

    fn tile(self) -> (&'static Icon, Solid) {
        match self {
            Page::General => (&icons::GENERAL, GREY),
            Page::Appearance => (&icons::CONTRAST, BLUE),
            Page::Playing => (&icons::PLAY, GREEN),
            Page::Keyboard => (&icons::KEYBOARD, PURPLE),
            Page::About => (&icons::LOGO, ORANGE),
        }
    }

    /// Whether what is typed is in its name or on it.
    fn fits(self, typed: &str) -> bool {
        let words = format!("{} {}", self.name(), self.words()).to_lowercase();
        typed.to_lowercase().split_whitespace().all(|it| words.contains(it))
    }
}

/// The pages that fit what is typed.
fn found(studio: &Studio) -> Vec<Page> {
    Page::ALL.into_iter().filter(|it| it.fits(&studio.typed.text)).collect()
}

pub fn settings(studio: &Studio, look: &Look, layer: &mut Vec<El>) {
    let found = found(studio);
    // The page stays, unless what is looked for is on another.
    let page = match found.first() {
        Some(first) if !found.contains(&studio.page) => *first,
        _ => studio.page,
    };
    let close = look
        .icon_button("close-settings", &icons::CLOSE, "Close", |studio, tx| {
            studio.show_over(None, tx);
        })
        .pin(None, Some(10.0), Some(10.0), None);
    let (image, colors) = page.tile();
    let title = if page == Page::About { "Lumen" } else { page.name() };
    let sheet = col().key(page.name()).w_full().h_full().scroll(ScrollSpec::default()).child(
        col()
            .w_full()
            .px(26.0)
            .pt(28.0)
            .pb(26.0)
            .gap(20.0)
            .child(look.hero(image, colors, title, page.about()))
            .children(match page {
                Page::General => general(studio, look),
                Page::Appearance => appearance(studio, look),
                Page::Playing => playing(studio, look),
                Page::Keyboard => keyboard(look),
                Page::About => about(look),
            }),
    );
    Dialog::new("settings-page", "Settings")
        .open(true)
        .header(false)
        .width(SIZE[0])
        .height(SIZE[1])
        .on_close_tx(|studio: &mut Studio, tx| studio.show_over(None, tx))
        .child(
            row()
                .w_full()
                .h_full()
                .child(sidebar(studio, &found, page, look))
                .child(el().grow(1.0).w(0.0).h_full().child(sheet).child(close)),
        )
        .build(&look.kit, layer);
}

fn sidebar(studio: &Studio, found: &[Page], page: Page, look: &Look) -> El {
    let search = TextInput::new(&studio.typed)
        .label("Search the settings")
        .placeholder("Search")
        .leading_icon(&icons::SEARCH)
        .width(None)
        .on_edit(|studio: &mut Studio| &mut studio.typed)
        .on_change(|studio: &mut Studio, _| {
            let found = self::found(studio);
            if !found.contains(&studio.page) {
                studio.page = found.first().copied().unwrap_or(studio.page);
            }
        })
        .build(&look.kit)
        .key("typed");
    let entry = |it: &Page| {
        let it = *it;
        let (image, colors) = it.tile();
        let entry = row()
            .key(it.key())
            .role("tab")
            .label(it.name())
            .checked(it == page)
            .focusable(true)
            .w_full()
            .h(34.0)
            .px(7.0)
            .gap(9.0)
            .radius(CONTROL)
            .items_center()
            .child(look.solid(image, colors, 20.0))
            .child(text(it.name()).font(BODY).color(look.ink));
        let entry = if it == page { entry.fill(look.select) } else { entry.hover(look.hover) };
        entry.on_press(move |studio: &mut Studio| studio.page = it)
    };
    let mut list = col().key("pages").role("tablist").w_full().gap(2.0).pt(12.0);
    list = list.children(found.iter().map(entry));
    if found.is_empty() {
        list = list.child(text("Nothing is called that").font(SMALL).color(look.faint).px(7.0));
    }
    let card = col()
        .w_full()
        .h_full()
        .padding(10.0)
        .radius(BLOCK)
        .fill(look.shell)
        .border(1.0, look.line)
        .child(search)
        .child(list);
    el().w(SIDE).h_full().padding(8.0).pr(0.0).child(card)
}

/// A row: what it is about, and what it is set to at its other end.
fn setting(name: &str, more: &str, look: &Look, it: El) -> El {
    let mut words = col().grow(1.0).w(0.0).child(text(name).font(BODY).color(look.ink));
    if !more.is_empty() {
        words = words.child(text(more).font(SMALL).color(look.muted).wrap().w_full());
    }
    row()
        .key(name.to_owned())
        .w_full()
        .min_h(44.0)
        .px(14.0)
        .py(9.0)
        .gap(16.0)
        .items_center()
        .child(words)
        .child(it)
}

/// Some rows under a name.
fn part(name: &str, look: &Look, it: El) -> El {
    let name = text(name).font(HEADING).color(look.muted).px(14.0);
    col().w_full().gap(7.0).child(name).child(it)
}

fn switch(name: &str, is_on: bool, look: &Look, act: impl Fn(&mut Studio) + 'static) -> El {
    Switch::new(is_on)
        .label(name)
        .hide_label()
        .track_on_color(Color::srgb(GREEN[1]))
        .on_toggle(move |studio: &mut Studio| {
            act(studio);
            studio.keep_settings();
        })
        .build(&look.kit)
        .key(format!("switch {name}"))
}

fn button(
    name: &'static str,
    variant: ButtonVariant,
    look: &Look,
    act: impl Fn(&mut Studio, &mut Tx) + 'static,
) -> El {
    Button::new(name).variant(variant).on_press(act).build(&look.kit).key(name)
}

/// A path on the row under its name, as it can be long, with what changes it.
fn place(name: &str, path: Option<&Path>, look: &Look, buttons: Vec<El>) -> El {
    let path = path.map_or_else(|| "Not found".to_owned(), shown);
    let words = col()
        .grow(1.0)
        .w(0.0)
        .child(text(name).font(BODY).color(look.ink))
        .child(line(&path, SMALL, look.muted).key("place"));
    row()
        .key(name.to_owned())
        .w_full()
        .min_h(52.0)
        .px(14.0)
        .py(9.0)
        .gap(8.0)
        .items_center()
        .child(words)
        .children(buttons)
}

fn general(studio: &Studio, look: &Look) -> Vec<El> {
    let starts = "Open the last game when Lumen starts";
    let last = switch(starts, !studio.settings.is_starting_empty, look, |studio| {
        studio.settings.is_starting_empty = !studio.settings.is_starting_empty;
    });
    let choose = button("Choose…", ButtonVariant::Neutral, look, Studio::ask_for_games_folder);
    let folder = place("New games are made in", Some(&studio.games_folder()), look, vec![choose]);
    vec![look.group([setting(starts, "", look, last)]), look.group([folder])]
}

fn appearance(studio: &Studio, look: &Look) -> Vec<El> {
    let themes = [("System", None), ("Light", Some(false)), ("Dark", Some(true))];
    let themes = themes.map(|(name, is_dark)| theme(studio, name, is_dark, look));
    let themes = row()
        .key("themes")
        .role("radiogroup")
        .label("Theme")
        .w_full()
        .px(14.0)
        .py(16.0)
        .gap(18.0)
        .justify_center()
        .children(themes);
    let list =
        SegmentedControl::new(&["Folders", "Type"], Some(usize::from(studio.settings.is_by_type)))
            .key("list-by")
            .label("List files by")
            .fit()
            .on_pick(|studio: &mut Studio, at, _| {
                studio.settings.is_by_type = at == 1;
                studio.keep_settings();
            })
            .build(&look.kit);
    let size = studio.code_size();
    let step = |key, image, label: &str, by: f32| {
        look.icon_button(key, image, label, move |studio, _| {
            let size = (studio.code_size() + by).clamp(CODE_SIZES[0], CODE_SIZES[1]);
            studio.settings.code_size = Some(size);
            studio.keep_settings();
        })
        .disabled(!(CODE_SIZES[0]..=CODE_SIZES[1]).contains(&(size + by)))
    };
    let steps = row()
        .gap(4.0)
        .items_center()
        .child(step("smaller", &icons::MINUS, "Smaller", -1.0))
        .child(row().w(26.0).center().child(text(size.to_string()).font(BODY).color(look.ink)))
        .child(step("larger", &icons::PLUS, "Larger", 1.0));
    let words = "let door = new Door(12, \"north\");";
    let code = row().w_full().px(14.0).py(12.0).child(sample(words, size, look));
    vec![
        part("Theme", look, look.group([themes])),
        part("Files", look, look.group([setting("List files by", "", look, list)])),
        part("Code", look, look.group([setting("Size of the letters", "", look, steps), code])),
    ]
}

/// A line of code as it is shown on a page.
fn sample(words: &str, size: f32, look: &Look) -> El {
    let color = |(range, kind): (Range<usize>, Syntax)| {
        Span::new(range.start, range.end).color(look.syntax.color(kind))
    };
    let parts = files::parts(words, "it.gs").into_iter().map(color).collect::<Vec<Span>>();
    text(words).key("sample").font(code_of(size)).color(look.ink).spans(parts)
}

/// One of the themes, as a small picture of the window.
fn theme(studio: &Studio, name: &'static str, is_dark: Option<bool>, look: &Look) -> El {
    const PICTURE: [f32; 2] = [132.0, 84.0];
    let is_chosen = studio.settings.is_dark == is_dark;
    let [wide, tall] = PICTURE;
    let inside = match is_dark {
        Some(is_dark) => el().size(wide, tall).child(window(PICTURE, &Look::of(is_dark))),
        // One half of each.
        None => {
            let half = |is_dark: bool, left: f32| {
                let whole = window(PICTURE, &Look::of(is_dark)).absolute(-left, 0.0);
                el().size(wide / 2.0, tall).clip_x().child(whole).absolute(left, 0.0)
            };
            el().size(wide, tall).child(half(false, 0.0)).child(half(true, wide / 2.0))
        }
    };
    look.choice(name, inside, is_chosen)
        .on_press(move |studio: &mut Studio, tx: &mut Tx| studio.change_theme(is_dark, tx))
}

/// The window, drawn small.
fn window([wide, tall]: [f32; 2], look: &Look) -> El {
    let bar = |width: f32, color: Color| el().size(width, 3.0).radius(1.5).fill(color);
    let files = [18.0, 24.0, 15.0, 21.0, 17.0];
    let files = col()
        .w(36.0)
        .px(6.0)
        .pt(9.0)
        .gap(6.0)
        .children(files.map(|width| bar(width, look.muted.alpha(0.35))));
    let code = [
        [(14.0, look.purple.ink), (20.0, look.muted)],
        [(9.0, look.blue.ink), (26.0, look.muted)],
        [(22.0, look.muted), (12.0, look.amber.ink)],
        [(12.0, look.purple.ink), (16.0, look.cyan.ink)],
    ];
    let code = code.map(|parts| {
        row().gap(4.0).children(parts.map(|(width, color)| bar(width, color.alpha(0.75))))
    });
    let page = col()
        .grow(1.0)
        .h_full()
        .radius(5.0)
        .fill(look.page)
        .border(1.0, look.line)
        .px(8.0)
        .pt(9.0)
        .gap(6.0)
        .children(code);
    row()
        .size(wide, tall)
        .fill(look.shell)
        .child(files)
        .child(el().grow(1.0).h_full().py(6.0).pr(6.0).child(page))
        .a11y_hidden()
}

fn playing(studio: &Studio, look: &Look) -> Vec<El> {
    let mut parts = Vec::new();
    if studio.lumen.is_none() {
        let get = button("Get Lumen", ButtonVariant::Contrast, look, |studio, tx| {
            studio.follow(GET, tx);
        });
        let words = "Lumen runs the game. Install it and play again, or choose where it is.";
        let words = text(words).font(BODY).color(look.amber.ink).wrap();
        parts.push(
            row()
                .key("no-lumen")
                .role("alert")
                .w_full()
                .px(14.0)
                .py(12.0)
                .gap(12.0)
                .radius(BLOCK)
                .fill(look.amber.back)
                .items_center()
                .child(icon(&icons::WARNING, 16.0).color(look.amber.ink).a11y_hidden())
                .child(col().grow(1.0).w(0.0).child(words.w_full()))
                .child(get),
        );
    }
    let mut buttons = Vec::new();
    if studio.settings.lumen.is_some() {
        buttons.push(button("Look for it", ButtonVariant::Neutral, look, |studio, _| {
            studio.choose_lumen(None);
        }));
    }
    buttons.push(button("Choose…", ButtonVariant::Neutral, look, Studio::ask_for_lumen));
    parts.push(look.group([place("Run games with", studio.lumen.as_deref(), look, buttons)]));
    let opens = "Show what a game prints";
    let output = switch(opens, studio.wants_output, look, |studio| {
        studio.wants_output = !studio.wants_output;
    });
    let more = "The output opens by itself. It always does for an error.";
    parts.push(look.group([setting(opens, more, look, output)]));
    parts
}

fn keyboard(look: &Look) -> Vec<El> {
    use Command::*;
    let groups: [(&str, &[Command]); 3] = [
        ("Game", &[Play, Stop, New, Open, ReadAgain]),
        ("Window", &[Find, Files, Details, Output, Settings]),
        ("Page", &[Source]),
    ];
    let group = |(name, commands): (&str, &[Command])| {
        let entry = |command: &Command| {
            row()
                .w_full()
                .h(36.0)
                .px(14.0)
                .gap(10.0)
                .items_center()
                .child(icon(command.icon(), 15.0).color(look.soft).a11y_hidden())
                .child(text(command.title()).font(BODY).color(look.ink))
                .child(el().grow(1.0))
                .children(command.keys().map(|keys| look.key_in(&keys, look.soft)))
        };
        part(name, look, look.group(commands.iter().map(entry)))
    };
    let mut parts: Vec<El> = groups.into_iter().map(group).collect();
    let other = [
        ("Play a sound, or pause it", "Space"),
        ("Go back or forward in a sound", "← →"),
        ("Zoom a picture", "+ −"),
        ("Fit a picture", "0"),
    ];
    parts.push(part(
        "Pictures and sounds",
        look,
        look.group(other.map(|(name, keys)| {
            row()
                .w_full()
                .h(36.0)
                .px(14.0)
                .items_center()
                .child(text(name).font(BODY).color(look.ink))
                .child(el().grow(1.0))
                .child(look.key_in(keys, look.soft))
        })),
    ));
    parts
}

fn about(look: &Look) -> Vec<El> {
    let version = text(env!("CARGO_PKG_VERSION")).font(BODY).color(look.muted).selectable(true);
    let link = |name: &'static str, url: &'static str| {
        let arrow = icon(&icons::OPEN_OUTSIDE, 14.0).color(look.faint).a11y_hidden();
        setting(name, "", look, arrow)
            .role("link")
            .label(name)
            .focusable(true)
            .hover(look.hover)
            .on_press(move |studio: &mut Studio, tx: &mut Tx| studio.follow(url, tx))
    };
    vec![
        look.group([setting("Version", "", look, version)]),
        look.group([
            link("Source code", SOURCE),
            link("Ghost, the language", GHOST),
            link("Report a problem", ISSUES),
        ]),
    ]
}
