//! How the export of a game goes.

use std::path::Path;

use rune::{El, Tx, col, el, row};
use rune_kit::{Button, ButtonVariant, Dialog};

use crate::app::App;
use crate::explorer::FileAct;
use crate::exporting::Exported;
use crate::icons;
use crate::theme::*;

/// What went wrong, written as a sentence.
fn sentence(why: &str) -> String {
    let mut letters = why.chars();
    let first: String = letters.next().map(|it| it.to_uppercase().collect()).unwrap_or_default();
    format!("{first}{}.", letters.as_str())
}

pub fn exporting(app: &App, look: &Look, layer: &mut Vec<El>) {
    let Some(export) = &app.export else { return };
    let name = |to: &Path| to.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (image, colors, title, about) = match export {
        Exported::Running { to, .. } => {
            (&icons::PACKAGE, BLUE, format!("Exporting {}…", name(to)), String::new())
        }
        Exported::Done(to) => (
            &icons::PACKAGE,
            GREEN,
            format!("Exported {}", name(to)),
            "It runs on its own, without Lumen.".to_owned(),
        ),
        Exported::Failed(why) => {
            (&icons::PROBLEM, RED, "The game wasn't exported".to_owned(), sentence(why))
        }
    };
    let button = |name: &'static str, variant, act: fn(&mut App, &mut Tx)| {
        Button::new(name).variant(variant).on_press(act).build(&look.kit).key(name)
    };
    let is_running = matches!(export, Exported::Running { .. });
    let mut foot = row().w_full().gap(8.0).items_center().child(el().grow(1.0));
    match export {
        Exported::Running { .. } => {}
        Exported::Done(_) => {
            let show = FileAct::Reveal.title();
            foot = foot
                .child(button(show, ButtonVariant::Neutral, App::reveal_export))
                .child(button("Done", ButtonVariant::Contrast, |app, _| app.end_export()));
        }
        Exported::Failed(_) => {
            foot = foot.child(button("OK", ButtonVariant::Contrast, |app, _| app.end_export()));
        }
    }
    Dialog::new("exporting", title.clone())
        .open(true)
        .header(false)
        .fit()
        .width(400.0)
        .on_close(|app: &mut App| app.end_export())
        .child(
            col()
                .w_full()
                .px(20.0)
                .pt(26.0)
                .pb(18.0)
                .gap(22.0)
                .child(look.hero(image, colors, &title, &about))
                .children((!is_running).then_some(foot)),
        )
        .build(&look.kit, layer);
}
