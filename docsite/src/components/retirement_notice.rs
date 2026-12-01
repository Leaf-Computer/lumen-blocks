use dioxus::prelude::*;

/// Site-wide banner informing visitors that the project is no longer maintained.
#[component]
pub fn RetirementNotice() -> Element {
    rsx! {
        div {
            role: "note",
            class: "border-b border-yellow-500/30 bg-yellow-500/10 px-6 py-3 text-sm text-foreground",
            p { class: "max-w-6xl mx-auto text-center",
                "Thank you for considering Lumen Blocks. "
                strong { "Unfortunately, this project is no longer actively maintained," }
                " so it is not recommended for use in new projects. If you need UI components for Dioxus, please consider using the official "
                a {
                    class: "font-medium underline underline-offset-4 hover:text-primary",
                    href: "https://dioxuslabs.com/components",
                    target: "_blank",
                    "Dioxus Components"
                }
                " instead."
            }
        }
    }
}
