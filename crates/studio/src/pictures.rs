//! The pictures that a page of Markdown shows, read once each.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use rune::{Image, ImageCache};
use studio_core::{File, Project};

use crate::files;

/// A picture, and how large it is.
#[derive(Clone)]
pub struct Shown {
    pub image: Image,
    pub size: [f32; 2],
}

/// Hands out the pictures that the open pages link to. Its copies are all the same one.
#[derive(Clone)]
pub struct Pictures(Rc<Inside>);

struct Inside {
    cache: ImageCache,
    /// The game that they are in.
    project: RefCell<Option<Project>>,
    /// By the path of a page and what that calls them. One that can't be shown is `None`.
    read: RefCell<HashMap<(String, String), Option<Shown>>>,
}

impl Pictures {
    pub fn new() -> Pictures {
        // It wakes nobody, as each picture is waited for.
        let cache = ImageCache::new(Arc::new(|| {}));
        Pictures(Rc::new(Inside { cache, project: RefCell::default(), read: RefCell::default() }))
    }

    /// Reads them again from here on.
    pub fn turn_to(&self, project: Option<Project>) {
        *self.0.project.borrow_mut() = project;
        self.0.read.borrow_mut().clear();
    }

    /// The picture behind a link of a page.
    pub fn get(&self, page: &File, link: &str) -> Option<Shown> {
        let read = || {
            let project = self.0.project.borrow();
            let project = project.as_ref()?;
            let picture = files::picture(project, project.linked(page, link)?)?;
            let size = [picture.width as f32, picture.height as f32];
            let image = self.0.cache.rgba(picture.width, picture.height, picture.pixels);
            // Until it is ready, Rune writes what it is, and the page would jump after that.
            image.wait().ok()?;
            Some(Shown { image, size })
        };
        self.0
            .read
            .borrow_mut()
            .entry((page.path.clone(), link.to_owned()))
            .or_insert_with(read)
            .clone()
    }
}
