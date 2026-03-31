//! 计算器工具模块
//!
//! 提供标准、程序员、科学三种模式的计算器功能

use crate::theme::ThemeColors;
use dioxus::prelude::*;

/// 计算器模式枚举
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CalculatorMode {
    /// 标准模式 - 基本算术运算
    Standard,
    /// 程序员模式 - 位运算支持
    Programmer,
    /// 科学模式 - 三角函数、对数等
    Scientific,
}

impl CalculatorMode {
    /// 获取模式名称
    pub fn name(&self) -> &'static str {
        match self {
            CalculatorMode::Standard => "Standard",
            CalculatorMode::Programmer => "Programmer",
            CalculatorMode::Scientific => "Scientific",
        }
    }
}

/// 计算器状态
#[derive(Clone)]
pub struct CalculatorState {
    /// 当前显示的数字
    pub display: String,
    /// 上一个输入的值
    pub previous_value: Option<f64>,
    /// 当前操作符
    pub operator: Option<char>,
    /// 是否等待输入新值
    pub waiting_for_new_value: bool,
    /// 当前计算器模式
    pub mode: CalculatorMode,
}

impl CalculatorState {
    /// 创建新的计算器状态
    pub fn new() -> Self {
        Self {
            display: "0".to_string(),
            previous_value: None,
            operator: None,
            waiting_for_new_value: false,
            mode: CalculatorMode::Standard,
        }
    }

    /// 输入数字
    pub fn input_digit(&mut self, digit: char) {
        if self.waiting_for_new_value {
            self.display = digit.to_string();
            self.waiting_for_new_value = false;
        } else {
            if self.display == "0" {
                self.display = digit.to_string();
            } else {
                self.display.push(digit);
            }
        }
    }

    /// 输入小数点
    pub fn input_decimal(&mut self) {
        if self.waiting_for_new_value {
            self.display = "0.".to_string();
            self.waiting_for_new_value = false;
        } else if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    /// 清除所有
    pub fn clear(&mut self) {
        *self = Self::new();
    }

    /// 设置操作符
    pub fn set_operator(&mut self, op: char) {
        if let Some(_p) = self.previous_value {
            if !self.waiting_for_new_value {
                self.calculate();
            }
        }
        self.previous_value = Some(self.display.parse().unwrap_or(0.0));
        self.operator = Some(op);
        self.waiting_for_new_value = true;
    }

    /// 执行计算
    pub fn calculate(&mut self) {
        if let (Some(p), Some(op)) = (self.previous_value, self.operator) {
            let current = self.display.parse().unwrap_or(0.0);
            let result = match op {
                '+' => p + current,
                '-' => p - current,
                '*' => p * current,
                '/' => {
                    if current != 0.0 {
                        p / current
                    } else {
                        f64::INFINITY
                    }
                }
                _ => return,
            };
            self.display = if result.is_finite() {
                if result.fract() == 0.0 {
                    format!("{}", result as i64)
                } else {
                    format!("{:.6}", result)
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            } else {
                "Error".to_string()
            };
            self.previous_value = Some(result);
            self.waiting_for_new_value = true;
            self.operator = None;
        }
    }

    /// 切换正负号
    pub fn toggle_sign(&mut self) {
        if let Ok(num) = self.display.parse::<f64>() {
            self.display = format!("{}", -num);
        }
    }

    /// 转换为百分比
    pub fn percent(&mut self) {
        if let Ok(num) = self.display.parse::<f64>() {
            self.display = format!("{}", num / 100.0);
        }
    }

    /// 设置计算器模式
    pub fn set_mode(&mut self, mode: CalculatorMode) {
        self.mode = mode;
    }
}

/// 计算器配置栏组件
///
/// 提供模式切换按钮
#[component]
pub fn Config(state: Signal<CalculatorState>, colors: ThemeColors) -> Element {
    let mut state = state;
    let mode = state.read().mode;

    let standard_bg = if mode == CalculatorMode::Standard {
        colors.primary
    } else {
        colors.special_btn_bg
    };
    let programmer_bg = if mode == CalculatorMode::Programmer {
        colors.primary
    } else {
        colors.special_btn_bg
    };
    let scientific_bg = if mode == CalculatorMode::Scientific {
        colors.primary
    } else {
        colors.special_btn_bg
    };

    let btn_style = "padding: 0.5rem 1rem; border: none; border-radius: 0.375rem; color: white; cursor: pointer; transition: all 0.2s ease; font-weight: 500;";

    rsx! {
        div {
            style: "display: flex; gap: 0.5rem; padding: 0.5rem; flex-wrap: wrap;",
            button {
                style: "{btn_style} background: {standard_bg};",
                onclick: move |_| state.write().set_mode(CalculatorMode::Standard),
                "Standard"
            }
            button {
                style: "{btn_style} background: {programmer_bg};",
                onclick: move |_| state.write().set_mode(CalculatorMode::Programmer),
                "Programmer"
            }
            button {
                style: "{btn_style} background: {scientific_bg};",
                onclick: move |_| state.write().set_mode(CalculatorMode::Scientific),
                "Scientific"
            }
        }
    }
}

/// 计算器主界面组件
///
/// 显示计算器按钮和显示区域
#[component]
pub fn Main(state: Signal<CalculatorState>, colors: ThemeColors) -> Element {
    let mut state = state;

    let button_style = "font-size: 1.5rem; padding: 1rem; border: none; border-radius: 0.5rem; margin: 0.25rem; cursor: pointer; transition: all 0.15s ease; color: white;";
    let number_style = format!("background: {};", colors.num_btn_bg);
    let operator_style = format!("background: {};", colors.op_btn_bg);
    let special_style = format!("background: {};", colors.special_btn_bg);
    let clear_style = format!("background: {};", colors.clear_btn_bg);

    rsx! {
        div {
            style: "background: {colors.card_bg}; backdrop-filter: blur(10px); border-radius: 1.5rem; padding: 2rem; box-shadow: 0 20px 60px rgba(0,0,0,0.15); max-width: 400px; width: 100%;",

            // Display
            div {
                style: "background: {colors.input_bg}; color: {colors.text_primary}; font-size: 3rem; font-weight: 300; text-align: right; padding: 1rem; border-radius: 0.75rem; margin-bottom: 1.5rem; overflow: hidden; min-height: 4rem; display: flex; align-items: center; justify-content: flex-end;",
                "{state.read().display}"
            }

            // Button grid
            div {
                style: "display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.5rem;",

                // Row 1
                button {
                    style: "{button_style} {clear_style}",
                    onclick: move |_| state.write().clear(),
                    "AC"
                }
                button {
                    style: "{button_style} {special_style}",
                    onclick: move |_| state.write().toggle_sign(),
                    "+/-"
                }
                button {
                    style: "{button_style} {special_style}",
                    onclick: move |_| state.write().percent(),
                    "%"
                }
                button {
                    style: "{button_style} {operator_style}",
                    onclick: move |_| state.write().set_operator('/'),
                    "÷"
                }

                // Row 2
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('7'),
                    "7"
                }
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('8'),
                    "8"
                }
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('9'),
                    "9"
                }
                button {
                    style: "{button_style} {operator_style}",
                    onclick: move |_| state.write().set_operator('*'),
                    "×"
                }

                // Row 3
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('4'),
                    "4"
                }
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('5'),
                    "5"
                }
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('6'),
                    "6"
                }
                button {
                    style: "{button_style} {operator_style}",
                    onclick: move |_| state.write().set_operator('-'),
                    "-"
                }

                // Row 4
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('1'),
                    "1"
                }
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('2'),
                    "2"
                }
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_digit('3'),
                    "3"
                }
                button {
                    style: "{button_style} {operator_style}",
                    onclick: move |_| state.write().set_operator('+'),
                    "+"
                }

                // Row 5
                button {
                    style: "{button_style} {number_style}; grid-column: span 2;",
                    onclick: move |_| state.write().input_digit('0'),
                    "0"
                }
                button {
                    style: "{button_style} {number_style}",
                    onclick: move |_| state.write().input_decimal(),
                    "."
                }
                button {
                    style: "{button_style} {operator_style}",
                    onclick: move |_| state.write().calculate(),
                    "="
                }
            }
        }
    }
}
