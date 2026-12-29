//! Every image on the site goes through this module.
//!
//! One place decides the URL shape and the attribute set, so those can't
//! drift between components. Components supply the filename, the alt text
//! and the Tailwind classes.

use maud::{Html, html};

/// Subdirectory under `/public/images`.
#[derive(Clone, Copy)]
pub enum Dir {
    About,
    Experiences,
    Projects,
    Reading,
    Me,
}

impl Dir {
    const fn as_str(self) -> &'static str {
        match self {
            Dir::About => "about",
            Dir::Experiences => "experiences",
            Dir::Projects => "projects",
            Dir::Reading => "reading",
            Dir::Me => "me",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Photo {
    dir: Dir,
    file: &'static str,
    alt: &'static str,
}

impl Photo {
    pub const fn about(file: &'static str, alt: &'static str) -> Self {
        Self { dir: Dir::About, file, alt }
    }
    pub const fn experience(file: &'static str, alt: &'static str) -> Self {
        Self { dir: Dir::Experiences, file, alt }
    }
    pub const fn project(file: &'static str, alt: &'static str) -> Self {
        Self { dir: Dir::Projects, file, alt }
    }
    pub const fn book(file: &'static str, alt: &'static str) -> Self {
        Self { dir: Dir::Reading, file, alt }
    }
    pub const fn me(file: &'static str, alt: &'static str) -> Self {
        Self { dir: Dir::Me, file, alt }
    }

    pub fn src(&self) -> String {
        format!("/public/images/{}/{}.webp", self.dir.as_str(), self.file)
    }


    /// Never lazy: a lazy image in a hidden tab only starts loading once the
    /// tab is shown, which makes it pop in late.
    pub fn img(&self, class: &str) -> Html {
        html! {
            img class=(class) src=(self.src()) alt=(self.alt)
                decoding="sync";
        }
    }

    /// For an image that repeats information already in adjacent text.
    /// Hidden from screen readers so it isn't announced twice.
    pub fn decorative(&self, class: &str) -> Html {
        html! {
            img class=(class) src=(self.src()) alt="" aria-hidden="true"
                decoding="sync";
        }
    }
}
