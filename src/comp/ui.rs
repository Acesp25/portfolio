use maud::{Html, html};

/// Which icon a card shows in its collapsed state. Both rotate when open.
#[derive(Clone, Copy)]
pub enum Marker {
    Chevron,
    Plus,
}

impl Marker {
    fn icon(self) -> Html {
        let (path, class) = match self {
            Marker::Chevron => ("M5 9l7 7 7-7", "size-6 shrink-0 text-cocoa transition-transform duration-300 group-open:rotate-180"),
            Marker::Plus => ("M12 3v18M3 12h18", "size-6 shrink-0 transition-transform duration-300 group-open:rotate-45"),
        };

        html! {
            svg class=(class) viewBox="0 0 24 24" fill="none" stroke="currentColor"
                stroke-width="2" aria-hidden="true" {
                path d=(path) {}
            }
        }
    }
}

/// An expandable card built on native <details>, so opening it with the
/// mouse, Enter or Space all work without JavaScript.
pub struct Card {
    pub marker: Marker,
    pub summary: Html,
    pub panel: Html,
}

impl Card {
    pub fn render(self) -> Html {
        html! {
            details."card group border-t border-choc-milk/40 bg-cream shadow-card odd:bg-oat" {
                summary."flex cursor-pointer list-none items-center gap-4 p-4 md:gap-6 md:p-6 \
                         [&::-webkit-details-marker]:hidden \
                         focus-visible:outline-2 focus-visible:outline-offset-2 \
                         focus-visible:outline-dark-choc" {
                    (self.summary)
                    (self.marker.icon())
                }
                /* The outer div is what the open/close animation clips. */
                div."min-h-0 overflow-hidden" {
                    div."border-t border-choc-milk p-4 md:p-6" { (self.panel) }
                }
            }
        }
    }
}

/// Layout for the prose inside an open card. The `[&_ul]` style variants
/// reach the plain `p`/`ul`/`li` tags in each entry's `desc`.
pub const PROSE: &str = "max-w-[45rem] space-y-4 \
    [&_ul]:list-disc [&_ul]:space-y-2 [&_ul]:pl-6 [&_li]:marker:text-cocoa";

pub struct Link {
    pub label: &'static str,
    pub href: &'static str,
}

pub fn link_list(links: &[Link]) -> Html {
    html! {
        @if !links.is_empty() {
            ul {
                @for l in links {
                    li {
                        a."underline underline-offset-4 hover:bg-dark-choc hover:text-whole-milk \
                           focus-visible:outline-2 focus-visible:outline-dark-choc"
                          href=(l.href) { (l.label) " ↗" }
                    }
                }
            }
        }
    }
}
