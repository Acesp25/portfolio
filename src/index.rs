use maud::{DOCTYPE, Html, html};
use rocket::get;

use crate::comp::about::about;
use crate::comp::experiences::experiences;
use crate::comp::footer::footer;
use crate::comp::intro::intro;
use crate::comp::nav::nav;
use crate::comp::projects::projects;
use crate::comp::reading::reading;

const SITE_NAME: &str = "Aaron Espinoza";
const SITE_URL: &str = "https://acespinoza.net";
const DESC: &str = "A website about me :)";

const CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/site.css"));

#[get("/")]
pub fn index() -> Html {
    base(
        SITE_NAME,
        DESC,
        html! {
            (tab("projects", titled("Projects", projects())))
            (tab("experience", titled("Experience", experiences())))
            (tab("about", titled("About me", about())))
            (tab("bookshelf", titled("Bookshelf", reading())))
            /* Must stay last: the CSS hides it when a tab before it is open. */
            (tab("home", intro()))
        },
    )
}

fn tab(id: &str, content: Html) -> Html {
    html! {
        section.tab id=(id) {
            (nav(id))
            div."tab-content mx-auto w-full max-w-[90rem] px-6 md:px-12 xl:px-30" {
                (content)
            }
        }
    }
}

/// Shared layout for every page except home.
fn titled(title: &str, content: Html) -> Html {
    html! {
        div."pt-10 pb-12 md:pt-16 md:pb-20" {
            h1."mb-8 text-h1 font-medium md:text-display" { (title) }
            (content)
        }
    }
}

fn base(name: &str, desc: &str, content: Html) -> Html {
    assert!(desc.len() <= 275, "desc too long per SERP limit");

    html! {
        (DOCTYPE)

        html lang="en" {
            head {
                meta charset="UTF-8"; // must be in the first 1024 bytes of the document
                meta name="description" content=(desc);
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (name) }

                meta property="og:type" content="website";
                meta property="og:site_name" content=(SITE_NAME);
                meta property="og:title" content=(name);
                meta property="og:description" content=(desc);
                meta property="og:url" content=(SITE_URL);

                link rel="icon" type="image/x-icon" href="/public/images/me/aura.ico";

                style { (Html::from_already_escaped(CSS.to_string())) }
            }

            body."flex min-h-screen flex-col" {
                main."grow" { (content) }
                (footer())
            }
        }
    }
}
