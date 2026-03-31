use dioxus::prelude::*;

mod tools;
mod ui;

use tools::{calculator, color_picker, Tool};
use ui::{Sidebar, StatusBar};

#[derive(Clone)]
struct AppState {
    current_tool: Tool,
    calculator_state: Signal<calculator::CalculatorState>,
    color_picker_state: Signal<color_picker::ColorPickerState>,
}

impl AppState {
    fn new() -> Self {
        Self {
            current_tool: Tool::Calculator,
            calculator_state: Signal::new(calculator::CalculatorState::new()),
            color_picker_state: Signal::new(color_picker::ColorPickerState::new()),
        }
    }

    fn set_current_tool(&mut self, tool: Tool) {
        self.current_tool = tool;
    }

    fn get_status_text(&self) -> String {
        match self.current_tool {
            Tool::Calculator => {
                let state = self.calculator_state.read();
                format!("Calculator - {} Mode", state.mode.name())
            }
            Tool::ColorPicker => {
                let state = self.color_picker_state.read();
                format!("Color Picker - {} Format", state.format.name())
            }
        }
    }
}

fn main() {
    launch(app);
}

#[component]
fn app() -> Element {
    let mut app_state = use_signal(AppState::new);
    let tools = tools::all_tools();

    let current_tool = app_state.read().current_tool;
    let status_text = app_state.read().get_status_text();

    rsx! {
        div {
            style: "font-family: 'Segoe UI', sans-serif; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); min-height: 100vh; display: flex; flex-direction: column;",
            // Main content area
            div {
                style: "display: flex; flex: 1;",
                // Sidebar
                Sidebar {
                    tools: tools.clone(),
                    current_tool: Signal::new(current_tool),
                    on_tool_select: move |tool| {
                        app_state.write().set_current_tool(tool);
                    },
                }
                // Right panel
                div {
                    style: "flex: 1; display: flex; flex-direction: column; padding: 1rem;",
                    // Tool config area
                    div {
                        style: "background: rgba(0, 0, 0, 0.2); backdrop-filter: blur(10px); border-radius: 0.75rem; margin-bottom: 1rem; padding: 1rem;",
                        match current_tool {
                            Tool::Calculator => rsx! {
                                calculator::Config {
                                    state: app_state.read().calculator_state,
                                }
                            },
                            Tool::ColorPicker => rsx! {
                                color_picker::Config {
                                    state: app_state.read().color_picker_state,
                                }
                            },
                        }
                    }
                    // Tool main area
                    div {
                        style: "flex: 1; display: flex; justify-content: center; align-items: center;",
                        match current_tool {
                            Tool::Calculator => rsx! {
                                calculator::Main {
                                    state: app_state.read().calculator_state,
                                }
                            },
                            Tool::ColorPicker => rsx! {
                                color_picker::Main {
                                    state: app_state.read().color_picker_state,
                                }
                            },
                        }
                    }
                }
            }
            // Status bar
            StatusBar {
                status_text: status_text,
            }
        }
    }
}