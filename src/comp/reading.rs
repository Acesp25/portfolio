use maud::{Html, html};
use std::sync::LazyLock;

use super::images::Photo;

pub fn reading() -> Html {
    html! {
        (shelf("Currently Reading", &[&REVEREND_INSANITY]))
        (shelf("Favorites", &[&UNDERSTANDING_PROGRAMMER, &NINETEEN_EIGHTY_FOUR]))
        (shelf("On Hold", &[&ALCHEMIST, &NOTES_UNDERGROUND, &HOUSE_OF_LEAVES]))
        (shelf("Planning to Read", &[&BROTHERS_KARAMAZOV, &TO_SELL_IS_HUMAN, &TRIPLE_PACKAGE]))
        (shelf("Previously Read", &[&BLINK, &EMBRACE_THE_SUCK]))
    }
}

fn shelf(title: &str, books: &[&Book]) -> Html {
    html! {
        section."border-choc-milk/30 not-first-of-type:mt-16 not-first-of-type:border-t \
                 not-first-of-type:pt-8" {
            h2."text-h3 font-medium md:text-h2" { (title) }
            div."mt-6 grid gap-x-15 gap-y-10 sm:grid-cols-2 lg:grid-cols-3" {
                @for book in books { (book.showcase()) }
            }
        }
    }
}

static BROTHERS_KARAMAZOV: LazyLock<Book> = LazyLock::new(|| Book {
    title: "The Brothers Karamazov",
    author: "Fyodor Dostoevsky",
    cover: Photo::book("brotherskaramazov", "Cover of The Brothers Karamazov"),
    thoughts: None,
});

static REVEREND_INSANITY: LazyLock<Book> = LazyLock::new(|| Book {
    title: "Reverend Insanity",
    author: "蛊真人",
    cover: Photo::book("reverendinsanity", "Cover of Reverend Insanity"),
    thoughts: Some(html! {
        p {
            "Currently on Volume #3"
        }
    }),
});

static ALCHEMIST: LazyLock<Book> = LazyLock::new(|| Book {
    title: "The Alchemist",
    author: "Paulo Coelho",
    cover: Photo::book("alchemist", "Cover of The Alchemist"),
    thoughts: None,
});

static NOTES_UNDERGROUND: LazyLock<Book> = LazyLock::new(|| Book {
    title: "Notes From the Underground",
    author: "Fyodor Dostoevsky",
    cover: Photo::book("notesfromunder", "Cover of Notes From the Underground"),
    thoughts: None,
});

static HOUSE_OF_LEAVES: LazyLock<Book> = LazyLock::new(|| Book {
    title: "House of Leaves",
    author: "Mark Z. Danielewski",
    cover: Photo::book("house", "Cover of House of Leaves"),
    thoughts: None,
});

static UNDERSTANDING_PROGRAMMER: LazyLock<Book> = LazyLock::new(|| Book {
    title: "Understanding the Professional Programmer",
    author: "Gerald M. Weinberg",
    cover: Photo::book(
        "understandingprogrammer",
        "Cover of Understanding the Professional Programmer",
    ),
    thoughts: Some(html! {
        p {
            "Although this book was written almost 40 years ago, it was oddly comforting "
            "to see that the same struggles for programmers back then are still relevant "
            "today. Thinking about it again, maybe that's more disappointing than "
            "comforting. Either way, I recommend it to programmers and to the people "
            "managing them."
        }
    }),
});

static NINETEEN_EIGHTY_FOUR: LazyLock<Book> = LazyLock::new(|| Book {
    title: "1984",
    author: "George Orwell",
    cover: Photo::book("1984", "Cover of 1984"),
    thoughts: Some(html! {
        p { "Does this one need an explanation?" }
    }),
});

static TO_SELL_IS_HUMAN: LazyLock<Book> = LazyLock::new(|| Book {
    title: "To Sell is Human",
    author: "Daniel H. Pink",
    cover: Photo::book("tosell", "Cover of To Sell is Human"),
    thoughts: None,
});

static TRIPLE_PACKAGE: LazyLock<Book> = LazyLock::new(|| Book {
    title: "The Triple Package",
    author: "Amy Chua, Jed Rubenfeld",
    cover: Photo::book("thetriple", "Cover of The Triple Package"),
    thoughts: None,
});

static BLINK: LazyLock<Book> = LazyLock::new(|| Book {
    title: "Blink",
    author: "Malcolm Gladwell",
    cover: Photo::book("blink", "Cover of Blink"),
    thoughts: Some(html! {
        p {
            "A great read! I learned a lot about our instincts and our brain's rapid "
            "initial processing."
        }
    }),
});

static EMBRACE_THE_SUCK: LazyLock<Book> = LazyLock::new(|| Book {
    title: "Embrace the Suck",
    author: "Brent Gleeson",
    cover: Photo::book("embracesuck", "Cover of Embrace the Suck"),
    thoughts: Some(html! {
        p {
            "A guide to living a fulfilling life. I thought it would be a cringy read, "
            "but it eases you through with engaging anecdotes and a lot of relatability."
        }
    }),
});

struct Book {
    title:  &'static str,
    author: &'static str,
    cover:  Photo,
    thoughts: Option<Html>,
}

impl Book {
    fn showcase(&self) -> Html {
        html! {
            article {
                (self.cover.img("aspect-[2/3] w-44 object-cover shadow-card"))
                h3."mt-4 text-h3 font-medium tracking-tight" { (self.title) }
                p."text-cocoa" { "Author: " (self.author) }
                @if let Some(thoughts) = &self.thoughts {
                    div."mt-2" { (thoughts) }
                }
            }
        }
    }
}
