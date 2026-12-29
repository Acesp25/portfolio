use maud::{Html, html};

use super::images::Photo;

pub const INTRO_PFP: Photo = Photo::me("introaura", "Aaron Espinoza");

pub fn intro() -> Html {
    html! {
        div."flex flex-col gap-10 py-10 md:flex-row md:items-center md:justify-between md:pt-16 md:pb-20" {
            div."max-w-xl xl:max-w-2xl" {
                h1."text-h1 font-medium xl:text-display" { "Aaron Espinoza" }
                p."mt-4 text-h3 font-medium lg:text-h2" { "Software, Systems, and Chocolate Milk" }
                p."mt-8 max-w-[37.5rem] text-cocoa" {
                    "Incoming graduate performance engineer at Graphcore. My interests include: "
                    "operating systems, computer networking, and wireless communications."
                }
            }
            (INTRO_PFP.img("aspect-[403/415] w-full max-w-[28.1875rem] shrink-0 object-cover md:w-2/5 lg:w-[28.1875rem]"))
        }
    }
}
