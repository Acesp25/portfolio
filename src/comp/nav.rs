use maud::{Html, html};

const NAV_LINK: &str = "block px-2 py-2 text-cocoa \
    hover:bg-oat hover:text-dark-choc \
    focus-visible:outline-2 focus-visible:outline-dark-choc \
    active:bg-dark-choc active:text-whole-milk";

/// Each tab's id and the classes that highlight its link while it's open.
/// Written out in full because Tailwind only finds whole class names.
const TABS: [(&str, &str); 5] = [
    ("home", "group-not-has-[.tab:not(#home):target]/page:bg-oat group-not-has-[.tab:not(#home):target]/page:text-dark-choc"),
    ("experience", "group-has-[#experience:target]/page:bg-oat group-has-[#experience:target]/page:text-dark-choc"),
    ("projects", "group-has-[#projects:target]/page:bg-oat group-has-[#projects:target]/page:text-dark-choc"),
    ("about", "group-has-[#about:target]/page:bg-oat group-has-[#about:target]/page:text-dark-choc"),
    ("bookshelf", "group-has-[#bookshelf:target]/page:bg-oat group-has-[#bookshelf:target]/page:text-dark-choc"),
];

pub fn nav() -> Html {
    html! {
        header."mx-auto w-full max-w-[90rem] px-6 text-nav md:px-12 xl:px-30" {
            div."flex flex-col gap-2 border-b border-choc-milk py-4 \
                 lg:flex-row lg:items-center lg:justify-between" {
                a."self-start py-2 focus-visible:outline-2 focus-visible:outline-dark-choc" href="#home" {
                    "acespinoza.net"
                }
                nav aria-label="Main" {
                    ul."-mx-2 flex flex-wrap lg:mx-0 lg:gap-3" {
                        @for (id, current) in TABS {
                            li {
                                a class={ (NAV_LINK) " " (current) } href={ "#" (id) } {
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
