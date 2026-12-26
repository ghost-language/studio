//! What can be done about a problem: a menu at the caret, and lines on the cards about it.

use rune::{Cursor, El, Tx, col, icon, row, text};

use crate::app::App;
use crate::icons;
use crate::parts::line;
use crate::text_act::TextAct;
use crate::theme::*;

const ROW: f32 = 28.0;
const INSET: f32 = 4.0;
/// How wide the menu is.
pub const WIDE: f32 = 340.0;

/// How tall the menu is with so many rows.
pub fn tall(rows: usize) -> f32 {
    rows as f32 * ROW + 2.0 * INSET
}

/// The menu at the caret.
pub fn menu(app: &App, at: usize, chosen: usize, wide: f32, look: &Look) -> El {
    let rows = app.fixes_of(at).iter().enumerate().map(|(at, fix)| {
        let it = row()
            .key(format!("fix {at}"))
            .role("menuitem")
            .label(fix.title.clone())
            .checked(at == chosen)
            .w_full()
            .h(ROW)
            .px(8.0)
            .gap(8.0)
            .radius(CONTROL)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(icon(&icons::FIX, 14.0).color(look.amber.ink).a11y_hidden())
            .child(line(&fix.title, BODY, look.ink).w(0.0).grow(1.0))
            .on_press(move |app: &mut App, tx: &mut Tx| app.fix(at, tx));
        if at == chosen { it.fill(look.select) } else { it.hover(look.hover) }
    });
    col().key("fixes").role("menu").label("Quick Fix").w(wide).padding(INSET).children(rows)
}

/// What can be done, under what is said to be wrong. There is nothing if nothing is known.
pub fn lines(app: &App, at: usize, look: &Look) -> Option<El> {
    let fixes = app.fixes_of(at);
    let each = fixes.iter().enumerate().map(|(at, fix)| {
        let keys = if at == 0 { TextAct::Fix.keys() } else { None };
        row()
            .key(format!("fix {at}"))
            .role("button")
            .label(fix.title.clone())
            .w_full()
            .h(26.0)
            .px(7.0)
            .gap(10.0)
            .radius(6.0)
            .items_center()
            .focusable(true)
            .hover(look.hover)
            .cursor(Cursor::Pointer)
            .child(row().w(20.0).center().child(icon(&icons::FIX, 13.0).color(look.amber.ink)))
            .child(text(fix.title.clone()).font(SMALL).color(look.blue.ink).nowrap())
            .child(row().grow(1.0))
            .children(keys.map(|it| look.keycap(&it)))
            .on_press(move |app: &mut App, tx: &mut Tx| app.fix(at, tx))
    });
    (!fixes.is_empty()).then(|| col().key("fixes").w_full().mx(-7.0).gap(1.0).children(each))
}
