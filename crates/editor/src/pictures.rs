//! The pictures that a page of Markdown shows, read once each.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use editor_core::{File, Project};
use rune::{Image, ImageCache};

use crate::files;

/// A picture, and how large it is.
#[derive(Clone)]
pub struct Shown {
    pub image: Image,
    pub size: [f32; 2],
}

/// Hands out the pictures that the open page links to. Its copies are all the same one.
#[derive(Clone)]
pub struct Pictures(Rc<Inside>);

struct Inside {
    cache: ImageCache,
    /// The page, and the game it is in.
    page: RefCell<Option<(Project, File)>>,
    /// By what the page calls them. One that can't be shown is `None`.
    read: RefCell<HashMap<String, Option<Shown>>>,
}

impl Pictures {
    pub fn new() -> Pictures {
        // It wakes nobody, as each picture is waited for.
        let cache = ImageCache::new(Arc::new(|| {}));
        Pictures(Rc::new(Inside { cache, page: RefCell::default(), read: RefCell::default() }))
    }

    /// Goes to another page, or reads the same one again.
    pub fn turn_to(&self, page: Option<(Project, File)>) {
        *self.0.page.borrow_mut() = page;
        self.0.read.borrow_mut().clear();
    }

    /// The picture behind a link of the page.
    pub fn get(&self, link: &str) -> Option<Shown> {
        let read = || {
            let page = self.0.page.borrow();
            let (project, file) = page.as_ref()?;
            let picture = files::picture(project, project.linked(file, link)?)?;
            let size = [picture.width as f32, picture.height as f32];
            let image = self.0.cache.rgba(picture.width, picture.height, picture.pixels);
            // Until it is ready, Rune writes what it is, and the page would jump after that.
            image.wait().ok()?;
            Some(Shown { image, size })
        };
        self.0.read.borrow_mut().entry(link.to_owned()).or_insert_with(read).clone()
    }
}
