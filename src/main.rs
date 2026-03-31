use dioxus::prelude::*;
use dioxus_desktop::{LogicalSize, use_window};

mod theme;
mod tools;
mod ui;

use theme::{Theme, get_colors};
use tools::{Tool, calculator, color_picker};
use ui::{Sidebar, StatusBar};

/// 应用全局状态
#[derive(Clone)]
struct AppState {
    /// 当前选中的工具
    current_tool: Tool,
    /// 当前主题
    theme: Theme,
    /// 计算器状态
    calculator_state: Signal<calculator::CalculatorState>,
    /// 取色器状态
    color_picker_state: Signal<color_picker::ColorPickerState>,
}

impl AppState {
    /// 创建新的应用状态
    fn new() -> Self {
        Self {
            current_tool: Tool::Calculator,
            theme: Theme::Light,
            calculator_state: Signal::new(calculator::CalculatorState::new()),
            color_picker_state: Signal::new(color_picker::ColorPickerState::new()),
        }
    }

    /// 切换当前工具
    fn set_current_tool(&mut self, tool: Tool) {
        self.current_tool = tool;
    }

    /// 切换主题
    fn toggle_theme(&mut self) {
        self.theme = self.theme.toggle();
    }

    /// 获取状态栏显示的文本
    fn get_status_text(&self) -> String {
        match self.current_tool {
            Tool::Calculator => {
                let state = self.calculator_state.read();
                format!("Calculator - {}", state.mode.name())
            }
            Tool::ColorPicker => {
                let state = self.color_picker_state.read();
                format!("Color Picker - {} Format", state.format.name())
            }
        }
    }

    /// 获取当前主题的配色方案
    fn get_colors(&self) -> theme::ThemeColors {
        get_colors(self.theme)
    }
}

fn main() {
    use dioxus::prelude::LaunchBuilder;
    use dioxus_desktop::{Config, LogicalSize, WindowBuilder};

    // 初始最小高度使用计算器的高度
    let initial_min_height = Tool::Calculator.min_height() + 100;

    let window = WindowBuilder::new()
        .with_min_inner_size(LogicalSize::new(800, initial_min_height))
        .with_title("xTools");

    let config = Config::new().with_window(window);

    LaunchBuilder::new().with_cfg(config).launch(app);
}

/// 窗口调整组件 - 负责在工具切换时自动调整窗口大小
#[component]
fn WindowResizeHandler(current_tool: Tool) -> Element {
    // 监听工具变化
    let tool = current_tool;

    use_effect(move || {
        let min_height = tool.min_height() + 100;

        // 获取窗口引用
        let desktop = use_window();
        let window = &desktop.window;

        // 设置最小尺寸
        let _ = window.set_min_inner_size(Some(LogicalSize::new(800.0, min_height as f64)));

        // 如果当前窗口高度小于新工具所需高度，自动调整
        let current_size = window.inner_size();
        if current_size.height < min_height {
            let _ = window.set_inner_size(LogicalSize::new(
                current_size.width as f64,
                min_height as f64,
            ));
        }
    });

    // 这个组件不渲染任何内容
    rsx! {}
}

/// 主应用组件
#[component]
fn app() -> Element {
    let mut app_state = use_signal(AppState::new);
    let tools = tools::all_tools();

    let current_tool = app_state.read().current_tool;
    let status_text = app_state.read().get_status_text();
    let colors = app_state.read().get_colors();
    let theme = app_state.read().theme;

    // 构建背景样式
    let bg_style = format!(
        "background: linear-gradient(135deg, {} 0%, {} 100%); height: 100dvh; display: flex; flex-direction: column; overflow: hidden; box-sizing: border-box;",
        colors.gradient_start, colors.gradient_end
    );

    rsx! {
        // 全局样式：移除 html/body 默认边距
        style {
            {
                r#"
                                    html, body {
                                        margin: 0;
                                        padding: 0;
                                        overflow: hidden;
                                    }
                                "#
            }
        }

        // 窗口调整处理器
        WindowResizeHandler { current_tool }

        div { style: "{bg_style}",
            // Main content area
            div { style: "display: flex; flex: 1; overflow: hidden; min-height: 0; background: transparent;",
                // Sidebar
                Sidebar {
                    tools: tools.clone(),
                    current_tool: Signal::new(current_tool),
                    on_tool_select: move |tool| {
                        app_state.write().set_current_tool(tool);
                    },
                    theme: Signal::new(theme),
                    on_theme_toggle: move |_| {
                        app_state.write().toggle_theme();
                    },
                    colors: colors.clone(),
                }
                // Right panel
                div { style: "flex: 1; display: flex; flex-direction: column; padding: 1rem; overflow: hidden; box-sizing: border-box; min-height: 0;",
                    // Tool config area
                    div { style: "background: {colors.card_bg}; backdrop-filter: blur(10px); border-radius: 0.75rem; margin-bottom: 1rem; padding: 1rem; box-shadow: 0 4px 20px rgba(0,0,0,0.15); flex-shrink: 0;",
                        match current_tool {
                            Tool::Calculator => rsx! {
                                calculator::Config { state: app_state.read().calculator_state, colors: colors.clone() }
                            },
                            Tool::ColorPicker => rsx! {
                                color_picker::Config { state: app_state.read().color_picker_state, colors: colors.clone() }
                            },
                        }
                    }
                    // Tool main area
                    div { style: "flex: 1; display: flex; justify-content: center; align-items: flex-start; padding-bottom: 1rem; min-height: 0;",
                        match current_tool {
                            Tool::Calculator => rsx! {
                                calculator::Main { state: app_state.read().calculator_state, colors: colors.clone() }
                            },
                            Tool::ColorPicker => rsx! {
                                color_picker::Main { state: app_state.read().color_picker_state, colors: colors.clone() }
                            },
                        }
                    }
                }
            }
            // Status bar
            StatusBar { status_text, colors: colors.clone() }
        }
    }
}
