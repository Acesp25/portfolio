use maud::{Html, html};

use super::images::Photo;

pub const FENCING: Photo = Photo::about("fencing", "Me in my foil fencing gear");

pub fn about() -> Html {
    html! {
        div."flex flex-col gap-10 border-t border-choc-milk/30 bg-cream p-6 shadow-card \
             lg:flex-row lg:items-center lg:justify-between lg:py-12 lg:pr-9 lg:pl-10" {
            div."max-w-[38.75rem]" {
                div."space-y-5" {
                    p {
                        "I graduated from Texas State University with a bachelor's degree "
                        "in Computer Science, Applied Math, and Chinese. I'm currently an "
                        "incoming performance engineer at Graphcore and FreeBSD contributor."
                    }
                    p {
                        "When I'm not looking at code, I enjoy competing in a wide range of "
                        "sports. My current fixations are foil fencing, soccer, tennis, and "
                        "swimming. I also enjoy reading books about my favorite computer "
                        "topics, and playing competitive video games."
                    }
                    p {
                        "Having a creative outlet is very important to me. When it's not "
                        "programming, I love expressing my creativity by editing videos in "
                        "After Effects."
                    }
                }

                div."mt-14 text-nav" {
                    h2."mb-1 text-cocoa" { "Technical Stack" }
                    (stack("Languages", "C, Rust, Python, Java, Bash"))
                    (stack("Systems Programming", "FreeBSD drivers, POSIX (pthreads, sockets, IPC), ATF & Kyua testing"))
                    (stack("AI & ML", "PyTorch, TensorFlow, UNets, GANs"))
                    (stack("Networking", "pf, Unbound, WireGuard, Tailscale"))
                    (stack("Environments & Virtualization", "FreeBSD, Linux, bhyve, QEMU, jails"))
                    (stack("Tools", "DTrace, GDB, Wireshark"))
                }
            }
            (FENCING.img("aspect-[375/577] w-full max-w-[23.4375rem] object-cover lg:w-2/5 lg:shrink-0"))
        }
    }
}

fn stack(label: &str, items: &str) -> Html {
    html! {
        p { (label) ": " (items) }
    }
}
