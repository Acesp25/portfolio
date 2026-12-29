use maud::{Html, html};

const FOOTER_LINK: &str = "underline underline-offset-4 \
    hover:bg-oat hover:text-dark-choc \
    focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-whole-milk";

pub fn footer() -> Html {
    html! {
        footer."bg-dark-choc text-whole-milk" {
            div."mx-auto flex max-w-[90rem] flex-col gap-8 px-6 py-12 \
                 md:flex-row md:justify-between md:px-12 md:py-14 xl:px-30" {
                div {
                    p."text-h3 font-medium" {
                        a class=(FOOTER_LINK) href="mailto:me@acespinoza.net" { "me@acespinoza.net" }
                    }
                    p."mt-2 flex gap-6 text-nav" {
                        a class=(FOOTER_LINK) href="https://github.com/Acesp25" { "GitHub ↗" }
                        a class=(FOOTER_LINK) href="https://www.linkedin.com/in/aceespinoza" { "LinkedIn ↗" }
                    }
                }
                div."md:w-60 lg:w-96" {
                    p."text-h3 font-medium" { "Be well." }
                    p."mt-2 text-nav text-oat" { "Powered by FreeBSD & chocolate milk." }
                }
            }
        }
    }
}
