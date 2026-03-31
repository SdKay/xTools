# 扩展工具指南

本文档详细介绍如何为 xtool 添加新的工具。

## 目录

1. [概述](#概述)
2. [工具结构规范](#工具结构规范)
3. [创建新工具步骤](#创建新工具步骤)
4. [示例：添加一个简单工具](#示例添加一个简单工具)
5. [状态管理](#状态管理)
6. [UI 组件规范](#ui-组件规范)
7. [集成到主应用](#集成到主应用)

---

## 概述

xtool 采用模块化架构，每个工具都是一个独立的 Rust 模块。工具需要提供两个主要 UI 组件：
- **Config 组件**：工具的配置栏（顶部按钮/选项）
- **Main 组件**：工具的主界面

---

## 工具结构规范

每个工具模块应遵循以下结构：

```rust
//! [工具名称] 工具模块
//!
//! 提供 [功能描述]

use dioxus::prelude::*;
use crate::theme::ThemeColors;

/// [状态类型 1] 枚举（可选）
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MyEnum {
    ModeA,
    ModeB,
}

impl MyEnum {
    pub fn name(&self) -> &'static str { ... }
}

/// [状态类型 2] 结构体（可选）
#[derive(Clone, Copy)]
pub struct MyData {
    pub field1: u32,
    pub field2: String,
}

/// 工具状态结构体
#[derive(Clone)]
pub struct ToolState {
    pub mode: MyEnum,
    pub data: MyData,
    // ... 其他状态字段
}

impl ToolState {
    pub fn new() -> Self { ... }
    // ... 状态操作方法
}

/// Config 组件：工具配置栏
#[component]
pub fn Config(state: Signal<ToolState>, colors: ThemeColors) -> Element {
    // 渲染配置按钮
}

/// Main 组件：工具主界面
#[component]
pub fn Main(state: Signal<ToolState>, colors: ThemeColors) -> Element {
    // 渲染主界面
}
```

---

## 创建新工具步骤

### 步骤 1：在 tools/mod.rs 中注册工具

在 `src/tools/mod.rs` 的 `Tool` 枚举中添加新工具：

```rust
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Calculator,
    ColorPicker,
    MyNewTool,  // 添加新工具
}

impl Tool {
    pub fn name(&self) -> &'static str {
        match self {
            Tool::Calculator => "Calculator",
            Tool::ColorPicker => "Color Picker",
            Tool::MyNewTool => "My New Tool",  // 添加名称
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Tool::Calculator => "🧮",
            Tool::ColorPicker => "🎨",
            Tool::MyNewTool => "✨",  // 添加图标
        }
    }
}

pub fn all_tools() -> Vec<Tool> {
    vec![Tool::Calculator, Tool::ColorPicker, Tool::MyNewTool]  // 添加到列表
}
```

### 步骤 2：创建工具模块文件

在 `src/tools/` 目录下创建新文件，例如 `my_new_tool.rs`。

### 步骤 3：在 main.rs 中集成

1. 导入模块：
```rust
mod tools;
mod ui;
mod theme;

use tools::{calculator, color_picker, my_new_tool, Tool};  // 添加导入
```

2. 在 `AppState` 中添加状态：
```rust
#[derive(Clone)]
struct AppState {
    current_tool: Tool,
    theme: Theme,
    calculator_state: Signal<calculator::CalculatorState>,
    color_picker_state: Signal<color_picker::ColorPickerState>,
    my_new_tool_state: Signal<my_new_tool::MyNewToolState>,  // 添加状态
}

impl AppState {
    fn new() -> Self {
        Self {
            current_tool: Tool::Calculator,
            theme: Theme::Dark,
            calculator_state: Signal::new(calculator::CalculatorState::new()),
            color_picker_state: Signal::new(color_picker::ColorPickerState::new()),
            my_new_tool_state: Signal::new(my_new_tool::MyNewToolState::new()),  // 初始化
        }
    }
}
```

3. 在主界面渲染中添加匹配分支：
```rust
match current_tool {
    Tool::Calculator => rsx! { ... },
    Tool::ColorPicker => rsx! { ... },
    Tool::MyNewTool => rsx! {  // 添加渲染
        my_new_tool::Config {
            state: app_state.read().my_new_tool_state,
            colors: colors.clone(),
        }
        my_new_tool::Main {
            state: app_state.read().my_new_tool_state,
            colors: colors.clone(),
        }
    },
}
```

---

## 示例：添加一个简单工具

下面以"字符串工具"为例，演示完整添加过程。

### 1. 创建工具模块

`src/tools/string_tool.rs`:

```rust
//! 字符串工具模块
//!
//! 提供字符串转换功能（大写、小写、首字母大写）

use dioxus::prelude::*;
use crate::theme::ThemeColors;

/// 字符串转换模式
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringMode {
    Uppercase,    // 全部大写
    Lowercase,    // 全部小写
    TitleCase,    // 首字母大写
}

impl StringMode {
    pub fn name(&self) -> &'static str {
        match self {
            StringMode::Uppercase => "UPPERCASE",
            StringMode::Lowercase => "lowercase",
            StringMode::TitleCase => "Title Case",
        }
    }
}

/// 字符串工具状态
#[derive(Clone)]
pub struct StringToolState {
    pub input: String,
    pub output: String,
    pub mode: StringMode,
}

impl StringToolState {
    pub fn new() -> Self {
        Self {
            input: String::new(),
            output: String::new(),
            mode: StringMode::Uppercase,
        }
    }

    /// 设置输入文本并转换
    pub fn set_input(&mut self, text: &str) {
        self.input = text.to_string();
        self.convert();
    }

    /// 设置转换模式
    pub fn set_mode(&mut self, mode: StringMode) {
        self.mode = mode;
        self.convert();
    }

    /// 执行转换
    fn convert(&mut self) {
        self.output = match self.mode {
            StringMode::Uppercase => self.input.to_uppercase(),
            StringMode::Lowercase => self.input.to_lowercase(),
            StringMode::TitleCase => self.input
                .split_whitespace()
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        None => String::new(),
                        Some(first) => {
                            first.to_uppercase().collect::<String>() + chars.as_str().to_lowercase().as_str()
                        }
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        };
    }
}

/// Config 组件：模式选择
#[component]
pub fn Config(state: Signal<StringToolState>, colors: ThemeColors) -> Element {
    let mut state = state;
    let mode = state.read().mode;

    let btn_style = "padding: 0.5rem 1rem; border: none; border-radius: 0.375rem; color: white; cursor: pointer; transition: all 0.2s ease;";

    rsx! {
        div {
            style: "display: flex; gap: 0.5rem; padding: 0.5rem; flex-wrap: wrap;",
            button {
                style: "{btn_style} background: {};",
                if mode == StringMode::Uppercase { colors.primary } else { colors.special_btn_bg },
                onclick: move |_| state.write().set_mode(StringMode::Uppercase),
                "UPPERCASE"
            }
            button {
                style: "{btn_style} background: {};",
                if mode == StringMode::Lowercase { colors.primary } else { colors.special_btn_bg },
                onclick: move |_| state.write().set_mode(StringMode::Lowercase),
                "lowercase"
            }
            button {
                style: "{btn_style} background: {};",
                if mode == StringMode::TitleCase { colors.primary } else { colors.special_btn_bg },
                onclick: move |_| state.write().set_mode(StringMode::TitleCase),
                "Title Case"
            }
        }
    }
}

/// Main 组件：字符串转换界面
#[component]
pub fn Main(state: Signal<StringToolState>, colors: ThemeColors) -> Element {
    let mut state = state;
    let current_mode = state.read().mode;

    let input_style = format!(
        "width: 100%; padding: 1rem; border: none; border-radius: 0.5rem; background: {}; color: {}; font-size: 1rem; resize: vertical; min-height: 100px;",
        colors.input_bg, colors.text_primary
    );

    let output_style = format!(
        "width: 100%; padding: 1rem; border: none; border-radius: 0.5rem; background: {}; color: {}; font-size: 1rem; min-height: 100px; word-break: break-all;",
        colors.input_bg, colors.accent
    );

    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 1.5rem; padding: 2rem; background: {colors.card_bg}; backdrop-filter: blur(10px); border-radius: 1.5rem; box-shadow: 0 20px 60px rgba(0,0,0,0.15); max-width: 500px; width: 100%;",

            // Input area
            div {
                style: "display: flex; flex-direction: column; gap: 0.5rem;",
                label {
                    style: "color: {colors.text_primary}; font-weight: 500;",
                    "Input:"
                }
                textarea {
                    value: "{state.read().input}",
                    placeholder: "Enter text to convert...",
                    style: "{input_style}",
                    oninput: move |e| {
                        state.write().set_input(&e.value());
                    }
                }
            }

            // Output area
            div {
                style: "display: flex; flex-direction: column; gap: 0.5rem;",
                label {
                    style: "color: {colors.text_primary}; font-weight: 500;",
                    "Output ({current_mode.name()}):"
                }
                div {
                    style: "{output_style}",
                    "{state.read().output}"
                }
            }
        }
    }
}
```

### 2. 注册工具

在 `src/tools/mod.rs` 中添加：

```rust
pub mod calculator;
pub mod color_picker;
pub mod string_tool;  // 添加模块

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Calculator,
    ColorPicker,
    StringTool,  // 添加工具
}

impl Tool {
    pub fn name(&self) -> &'static str {
        match self {
            Tool::Calculator => "Calculator",
            Tool::ColorPicker => "Color Picker",
            Tool::StringTool => "String Tool",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Tool::Calculator => "🧮",
            Tool::ColorPicker => "🎨",
            Tool::StringTool => "🔤",
        }
    }
}

pub fn all_tools() -> Vec<Tool> {
    vec![Tool::Calculator, Tool::ColorPicker, Tool::StringTool]
}
```

### 3. 集成到主应用

按照前面描述的步骤修改 `main.rs`。

---

## 状态管理

### 使用 Signal

Dioxus 的 `Signal<T>` 是响应式状态管理的基础：

```rust
// 创建状态
let state = use_signal(|| MyState::new());

// 读取状态
let value = state.read().field;

// 写入状态
state.write().some_method();
```

### 状态设计原则

1. **状态集中**：所有工具状态集中在 `AppState` 中管理
2. **不可变更新**：使用 `.write()` 获取可变借用
3. **派生状态**：使用 `read()` 只在需要时获取值

---

## UI 组件规范

### Config 组件

- 接收 `state: Signal<ToolState>` 和 `colors: ThemeColors`
- 提供工具的配置选项（模式切换、格式选择等）
- 按钮使用主题色高亮当前选中项

```rust
#[component]
pub fn Config(state: Signal<ToolState>, colors: ThemeColors) -> Element {
    let current = state.read().current_option;

    rsx! {
        div {
            style: "display: flex; gap: 0.5rem; padding: 0.5rem;",
            button {
                style: "background: {};",
                if current == OptionA { colors.primary } else { colors.special_btn_bg },
                onclick: move |_| state.write().set_option(OptionA),
                "Option A"
            }
            // ... more buttons
        }
    }
}
```

### Main 组件

- 接收相同参数
- 渲染工具的主要功能界面
- 使用 `colors` 中的变量确保主题一致

### 主题颜色使用

始终使用 `ThemeColors` 提供的颜色：

| 颜色变量 | 用途 |
|---------|------|
| `gradient_start/end` | 背景渐变 |
| `sidebar_bg` | 侧边栏背景 |
| `card_bg` | 卡片/面板背景 |
| `primary` | 主按钮背景 |
| `accent` | 强调色（高亮输出等）|
| `text_primary` | 主要文本 |
| `text_muted` | 次要文本 |

---

## 集成到主应用

完整的集成代码示例：

```rust
// main.rs

use dioxus::prelude::*;

mod tools;
mod ui;
mod theme;

use tools::{calculator, color_picker, string_tool, Tool};
use ui::{Sidebar, StatusBar};
use theme::{Theme, get_colors};

#[derive(Clone)]
struct AppState {
    current_tool: Tool,
    theme: Theme,
    calculator_state: Signal<calculator::CalculatorState>,
    color_picker_state: Signal<color_picker::ColorPickerState>,
    string_tool_state: Signal<string_tool::StringToolState>,  // 新增
}

impl AppState {
    fn new() -> Self {
        Self {
            current_tool: Tool::Calculator,
            theme: Theme::Dark,
            calculator_state: Signal::new(calculator::CalculatorState::new()),
            color_picker_state: Signal::new(color_picker::ColorPickerState::new()),
            string_tool_state: Signal::new(string_tool::StringToolState::new()),  // 新增
        }
    }

    fn set_current_tool(&mut self, tool: Tool) {
        self.current_tool = tool;
    }

    fn toggle_theme(&mut self) {
        self.theme = self.theme.toggle();
    }

    fn get_status_text(&self) -> String {
        match self.current_tool {
            Tool::Calculator => format!("Calculator - {} Mode", self.calculator_state.read().mode.name()),
            Tool::ColorPicker => format!("Color Picker - {} Format", self.color_picker_state.read().format.name()),
            Tool::StringTool => format!("String Tool - {}", self.string_tool_state.read().mode.name()),
        }
    }

    fn get_colors(&self) -> theme::ThemeColors {
        get_colors(self.theme)
    }
}

#[component]
fn app() -> Element {
    let mut app_state = use_signal(AppState::new);
    let tools = tools::all_tools();

    let current_tool = app_state.read().current_tool;
    let status_text = app_state.read().get_status_text();
    let colors = app_state.read().get_colors();
    let theme = app_state.read().theme;

    rsx! {
        div {
            style: "background: linear-gradient(135deg, {} 0%, {} 100%); min-height: 100vh; display: flex; flex-direction: column;",
            colors.gradient_start, colors.gradient_end,

            div {
                style: "display: flex; flex: 1; overflow: hidden;",

                Sidebar {
                    tools: tools.clone(),
                    current_tool: Signal::new(current_tool),
                    on_tool_select: move |tool| app_state.write().set_current_tool(tool),
                    theme: Signal::new(theme),
                    on_theme_toggle: move |_| app_state.write().toggle_theme(),
                    colors: colors.clone(),
                }

                div {
                    style: "flex: 1; display: flex; flex-direction: column; padding: 1rem; overflow: hidden;",

                    div {
                        style: "background: {colors.card_bg}; border-radius: 0.75rem; margin-bottom: 1rem; padding: 1rem;",
                        match current_tool {
                            Tool::Calculator => rsx! {
                                calculator::Config { state: app_state.read().calculator_state, colors: colors.clone() }
                            },
                            Tool::ColorPicker => rsx! {
                                color_picker::Config { state: app_state.read().color_picker_state, colors: colors.clone() }
                            },
                            Tool::StringTool => rsx! {
                                string_tool::Config { state: app_state.read().string_tool_state, colors: colors.clone() }
                            },
                        }
                    }

                    div {
                        style: "flex: 1; display: flex; justify-content: center; align-items: flex-start; overflow-y: auto;",
                        match current_tool {
                            Tool::Calculator => rsx! {
                                calculator::Main { state: app_state.read().calculator_state, colors: colors.clone() }
                            },
                            Tool::ColorPicker => rsx! {
                                color_picker::Main { state: app_state.read().color_picker_state, colors: colors.clone() }
                            },
                            Tool::StringTool => rsx! {
                                string_tool::Main { state: app_state.read().string_tool_state, colors: colors.clone() }
                            },
                        }
                    }
                }
            }

            StatusBar {
                status_text: status_text,
                colors: colors.clone(),
            }
        }
    }
}

fn main() {
    launch(app);
}
```

---

## 性能优化建议

1. **避免不必要渲染**：使用 `Signal` 而非 `use_state`
2. **减少状态传递**：只在必要时更新状态
3. **使用 key**：在列表渲染时添加唯一 key

---

## 总结

添加新工具只需：
1. 在 `tools/mod.rs` 注册工具类型
2. 创建工具模块文件（实现状态和组件）
3. 在 `main.rs` 集成状态和渲染

遵循本指南的规范，可以快速扩展各种开发工具！