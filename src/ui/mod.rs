//! UI 组件模块
//!
//! 包含侧边栏和状态栏组件

use crate::theme::{Theme, ThemeColors};
use crate::tools::Tool;
use dioxus::prelude::*;

/// 侧边栏组件
///
/// 显示工具列表和主题切换按钮
#[component]
pub fn Sidebar(
    tools: Vec<Tool>,
    current_tool: Signal<Tool>,
    on_tool_select: EventHandler<Tool>,
    theme: Signal<Theme>,
    on_theme_toggle: EventHandler<()>,
    colors: ThemeColors,
) -> Element {
    let theme_icon = if *theme.read() == Theme::Light {
        "🌙"
    } else {
        "☀️"
    };
    let theme_text = if *theme.read() == Theme::Light {
        "Dark"
    } else {
        "Light"
    };

    rsx! {
        div { style: "width: 250px; min-height: 0; background: {colors.sidebar_bg}; backdrop-filter: blur(10px); border-right: 1px solid {colors.sidebar_border}; display: flex; flex-direction: column; padding: 1rem;",

            // Logo/Header
            div { style: "padding: 1rem; border-bottom: 1px solid {colors.sidebar_border}; margin-bottom: 1rem;",
                h1 { style: "color: {colors.text_primary}; font-size: 1.5rem; font-weight: bold; margin: 0;",
                    "xTools"
                }
                p { style: "color: {colors.text_muted}; font-size: 0.875rem; margin: 0.25rem 0 0 0;",
                    "公众号：代码不太对劲"
                }
            }

            // Tool list
            div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                for tool in tools {
                    {
                        let is_selected = *current_tool.read() == tool;
                        let bg = if is_selected {
                            format!("rgba(49, 130, 206, 0.3)")
                        } else {
                            "transparent".to_string()
                        };
                        let border = if is_selected {
                            format!("rgba(49, 130, 206, 0.5)")
                        } else {
                            "transparent".to_string()
                        };

                        let font_weight = if is_selected { "bold" } else { "normal" };
                        rsx! {
                            div {
                                key: "{tool.name()}",
                                style: "display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem; border-radius: 0.5rem; cursor: pointer; background: {bg}; border: 1px solid {border}; transition: all 0.2s ease;",
                                onclick: move |_| on_tool_select.call(tool),
                                span { style: "font-size: 1.5rem;", "{tool.icon()}" }
                                span { style: "color: {colors.text_primary}; font-weight: {font_weight};", "{tool.name()}" }
                            }
                        }
                    }
                }
            }

            // Spacer
            div { style: "flex: 1;" }

            // Theme toggle button
            div { style: "padding: 0.5rem;",
                button {
                    style: "width: 100%; display: flex; align-items: center; justify-content: center; gap: 0.5rem; padding: 0.75rem; border: none; border-radius: 0.5rem; background: {colors.primary}; color: white; cursor: pointer; transition: all 0.2s ease; font-size: 0.875rem;",
                    onclick: move |_| on_theme_toggle.call(()),
                    span { style: "font-size: 1.25rem;", "{theme_icon}" }
                    "Switch to {theme_text}"
                }
            }

            // Version info
            div { style: "padding: 1rem; border-top: 1px solid {colors.sidebar_border}; margin-top: 0.5rem;",
                p { style: "color: {colors.text_muted}; font-size: 0.75rem; text-align: center; margin: 0;",
                    "xTools v0.1.0"
                }
            }
        }
    }
}

/// 状态栏组件
///
/// 显示当前工具状态信息
#[component]
pub fn StatusBar(status_text: String, colors: ThemeColors) -> Element {
    rsx! {
        div { style: "height: 36px; min-height: 36px; flex-shrink: 0; background: {colors.statusbar_bg}; border-top: 1px solid {colors.statusbar_border}; display: flex; align-items: center; padding: 0 1rem;",
            span { style: "color: {colors.text_secondary}; font-size: 0.8125rem;", "{status_text}" }
            div { style: "flex: 1;" }
            span { style: "color: {colors.text_muted}; font-size: 0.75rem;", "Ready" }
        }
    }
}
