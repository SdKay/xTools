use dioxus::prelude::*;

use crate::tools::Tool;

#[component]
pub fn Sidebar(
    tools: Vec<Tool>,
    current_tool: Signal<Tool>,
    on_tool_select: EventHandler<Tool>,
) -> Element {
    rsx! {
        div {
            style: "width: 250px; background: rgba(0, 0, 0, 0.2); backdrop-filter: blur(10px); border-right: 1px solid rgba(255, 255, 255, 0.1); display: flex; flex-direction: column; padding: 1rem;",

            // Logo/Header
            div {
                style: "padding: 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.1); margin-bottom: 1rem;",
                h1 {
                    style: "color: white; font-size: 1.5rem; font-weight: bold; margin: 0;",
                    "DevTools"
                }
                p {
                    style: "color: rgba(255, 255, 255, 0.6); font-size: 0.875rem; margin: 0.25rem 0 0 0;",
                    "Developer Utilities"
                }
            }

            // Tool list
            div {
                style: "display: flex; flex-direction: column; gap: 0.5rem;",
                for tool in tools {
                    {
                        let is_selected = *current_tool.read() == tool;
                        let bg = if is_selected { "rgba(49, 130, 206, 0.3)" } else { "transparent" };
                        let border = if is_selected { "rgba(49, 130, 206, 0.5)" } else { "transparent" };
                        let font_weight = if is_selected { "bold" } else { "normal" };

                        rsx! {
                            div {
                                key: "{tool.name()}",
                                style: "display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem; border-radius: 0.5rem; cursor: pointer; background: {bg}; border: 1px solid {border};",
                                onclick: move |_| on_tool_select.call(tool),
                                span {
                                    style: "font-size: 1.5rem;",
                                    "{tool.icon()}"
                                }
                                span {
                                    style: "color: white; font-weight: {font_weight};",
                                    "{tool.name()}"
                                }
                            }
                        }
                    }
                }
            }

            // Spacer to push version to bottom
            div {
                style: "flex: 1;",
            }

            // Version info
            div {
                style: "padding: 1rem; border-top: 1px solid rgba(255, 255, 255, 0.1); margin-top: 1rem;",
                p {
                    style: "color: rgba(255, 255, 255, 0.5); font-size: 0.75rem; text-align: center; margin: 0;",
                    "DevTools v0.1.0"
                }
            }
        }
    }
}

#[component]
pub fn StatusBar(status_text: String) -> Element {
    rsx! {
        div {
            style: "height: 40px; background: rgba(0, 0, 0, 0.3); border-top: 1px solid rgba(255, 255, 255, 0.1); display: flex; align-items: center; padding: 0 1rem;",
            span {
                style: "color: rgba(255, 255, 255, 0.7); font-size: 0.875rem;",
                "{status_text}"
            }
            div {
                style: "flex: 1;",
            }
            span {
                style: "color: rgba(255, 255, 255, 0.5); font-size: 0.75rem;",
                "Ready"
            }
        }
    }
}