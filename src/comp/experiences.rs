use maud::{Html, html};
use std::sync::LazyLock;

use super::images::Photo;
use super::ui::{Card, Link, Marker, PROSE, link_list};
use super::tools::{Tool, Tool::*};

pub fn experiences() -> Html {
    html! {
        div."space-y-6" {
            (GRAPHCORE.showcase())
            (FREEBSD_OSS.showcase())
            (TXST.showcase())
            (FREEBSD_GSOC.showcase())
            (GPPH.showcase())
            (TEKRESCUE.showcase())
        }
    }
}

static GRAPHCORE: LazyLock<Experience> = LazyLock::new(|| Experience {
    name: "Graphcore",
    title: "Graduate Performance Engineer",
    date: "Jan 2027 - Present",
    logo: Photo::experience("gphc", "Graphcore"),
    tools: vec![],
    desc: html! {
        p {
            "Incoming January 2027"
        }
    },
    links: vec![],
});

static FREEBSD_OSS: LazyLock<Experience> = LazyLock::new(|| Experience {
    name: "FreeBSD",
    title: "Open Source Contributor",
    date: "Sept 2025 - Present",
    logo: Photo::experience("fbsd", "FreeBSD"),
    tools: vec![C, DTrace, FreeBSD, GDB],
    desc: html! {
        p {
            "My main focus is mostly on network drivers/the network stack altogether. With "
            "additional interests on GPIO and character devices/device drivers in general. "
            "Currently learning wireless :)"
        }
        ul {
            li {
                "Merged fixes to if_mtw(4), including a deadlock fix, error path cleanups, "
                "and general synchronization with linux/vendor wifi driver."
            }
            li {
                "Merged fixes to if_bridge(4) in the network stack, including a "
                "NULL-pointer dereference and a redundant mbuf free in the bridge "
                "input path."
            }
            li {
                "Currently developing veb(4), a virtual Ethernet bridge inspired by "
                "OpenBSD's own veb(4)."
            }
            li { "Changes go through the project's own review process before they land." }
        }
    },
    links: vec![
        Link {
            label: "My commits in freebsd-src",
            href: "https://github.com/freebsd/freebsd-src/commits/main/?author=Acesp25",
        },
        Link {
            label: "Fall 2026 FreeBSD Vendor Summit Presentation",
            href: "https://youtu.be/6LU0CgHkFao?si=3WcACWDKd8xOd9je",
        },
    ],
});

static TXST: LazyLock<Experience> = LazyLock::new(|| Experience {
    name: "Texas State University",
    title: "Deep Learning Researcher",
    date: "Aug 2024 - Dec 2026",
    logo: Photo::experience("txst", "Texas State University"),
    tools: vec![Python, PyTorch, Linux, Bash],
    desc: html! {
        p {
            "Undergraduate research on adversarial machine learning: generating "
            "perturbations that fool facial recognition systems."
        }
        ul {
            li {
                "Hybrid UNet generators in a GAN setup, trained to produce "
                "perturbations that carry out impersonation attacks while staying "
                "imperceptible to a human viewer."
            }
        }
    },
    links: vec![],
});

static FREEBSD_GSOC: LazyLock<Experience> = LazyLock::new(|| Experience {
    name: "FreeBSD",
    title: "Google Summer of Code Student",
    date: "May 2025 - Sept 2025",
    logo: Photo::experience("fbsd", "FreeBSD"),
    tools: vec![Rust, C, FreeBSD, Bash],
    desc: html! {
        p {
            "Selected by FreeBSD for Google Summer of Code to work on writing kernel "
            "device drivers in Rust."
        }
        ul {
            li {
                "Delivered a modular framework for building FreeBSD kernel device "
                "drivers in Rust."
            }
            li { "Wrote a test suite covering reliability and performance." }
            li {
                "Worked under two FreeBSD committer mentors and presented the result "
                "in the project's GSoC showcase video."
            }
        }
    },
    links: vec![
        Link {
            label: "Writeup: Acesp25/gsoc2025",
            href: "https://gist.github.com/Acesp25/8928e35e710fdce1896b5448fc6327df",
        },
        Link {
            label: "FreeBSD GSoC 2025 showcase",
            href: "https://youtu.be/y82-t1tDLWg",
        },
    ],
});

static GPPH: LazyLock<Experience> = LazyLock::new(|| Experience {
    name: "Guangdong Provincial People's Hospital",
    title: "Medical AI Research Intern",
    date: "May 2024 - Aug 2024",
    logo: Photo::experience("gpph", "Guangdong Provincial People's Hospital"),
    tools: vec![Python, PyTorch, TensorFlow, Linux],
    desc: html! {
        p {
            "Placed 1st in the 2024 MICCAI WHS++ Challenge with an ensemble of deep "
            "learning models for whole-heart segmentation across CT and MRI scans. The "
            "work was published in the CARE workshop proceedings."
        }
    },
    links: vec![Link {
        label: "MICCAI publication (ACM DL)",
        href: "https://dl.acm.org/doi/10.1007/978-3-031-87009-5_13",
    }],
});

static TEKRESCUE: LazyLock<Experience> = LazyLock::new(|| Experience {
    name: "tekRESCUE",
    title: "Maintenance Technician",
    date: "Aug 2022 - May 2024",
    logo: Photo::experience("tkrsc", "tekRESCUE"),
    tools: vec![],
    desc: html! {
        p {
            "Performed weekly maintenance on a range of computer systems for both large "
            "and small clients, and was occasionally tasked with customizing servers and "
            "on-site troubleshooting."
        }
    },
    links: vec![],
});

struct Experience {
    name:   &'static str,
    title:  &'static str,
    date:   &'static str,
    logo:   Photo,
    tools:  Vec<Tool>,
    desc:   Html,
    links:  Vec<Link>,
}

impl Experience {
    fn showcase(&self) -> Html {
        Card {
            marker: Marker::Plus,
            summary: html! {
                /* Decorative: the employer name is already in the heading. */
                (self.logo.decorative("size-12 shrink-0 object-contain md:mr-6 md:ml-4 md:my-4 md:size-20"))
                div."flex min-w-0 grow flex-col gap-1 md:flex-row md:items-center md:justify-between md:gap-6" {
                    div {
                        h2."text-h3 font-medium md:text-h2" { (self.name) }
                        p."text-nav text-cocoa md:mt-2 md:text-body" { (self.title) }
                    }
                    p."shrink-0 text-nav text-cocoa" { (self.date) }
                }
            },
            panel: html! {
                div class=(PROSE) {
                    (self.desc)
                    (Tool::link_tools(&self.tools))
                    (link_list(&self.links))
                }
            },
        }
        .render()
    }
}
