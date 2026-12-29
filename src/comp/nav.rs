use maud::{Html, html};

const TABS: [&str; 5] = ["home", "projects", "experience", "about", "bookshelf"];

const NAV_LINK: &str = "block px-2 py-2 text-cocoa \
    hover:bg-oat hover:text-dark-choc \
    focus-visible:outline-2 focus-visible:outline-dark-choc \
    active:bg-dark-choc active:text-whole-milk \
    aria-[current=page]:bg-oat aria-[current=page]:text-dark-choc";

pub fn nav(current: &str) -> Html {
    html! {
        header."mx-auto w-full max-w-[90rem] px-6 text-nav md:px-12 xl:px-30" {
            div."flex flex-col gap-2 border-b border-choc-milk py-4 \
                 lg:flex-row lg:items-center lg:justify-between" {
                a."self-start py-2 focus-visible:outline-2 focus-visible:outline-dark-choc" href="#home" {
                    "acespinoza.net"
                }
                nav aria-label="Main" {
                    ul."-mx-2 flex flex-wrap lg:mx-0 lg:gap-3" {
                        @for id in TABS {
                            li {
                                a class=(NAV_LINK) href={ "#" (id) }
                                  aria-current=[(id == current).then_some("page")] {
                                    "[" (id) "]"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
