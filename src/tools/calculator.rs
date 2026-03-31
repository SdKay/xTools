use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CalculatorMode {
    Standard,
    Programmer,
    Scientific,
}

impl CalculatorMode {
    pub fn name(&self) -> &'static str {
        match self {
            CalculatorMode::Standard => "Standard",
            CalculatorMode::Programmer => "Programmer",
            CalculatorMode::Scientific => "Scientific",
        }
    }
}

#[derive(Clone)]
pub struct CalculatorState {
    pub display: String,
    pub previous_value: Option<f64>,
    pub operator: Option<char>,
    pub waiting_for_new_value: bool,
    pub mode: CalculatorMode,
}

impl CalculatorState {
    pub fn new() -> Self {
        Self {
            display: "0".to_string(),
            previous_value: None,
            operator: None,
            waiting_for_new_value: false,
            mode: CalculatorMode::Standard,
        }
    }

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

    pub fn input_decimal(&mut self) {
        if self.waiting_for_new_value {
            self.display = "0.".to_string();
            self.waiting_for_new_value = false;
        } else if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }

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

    pub fn calculate(&mut self) {
        if let (Some(p), Some(op)) = (self.previous_value, self.operator) {
            let current = self.display.parse().unwrap_or(0.0);
            let result = match op {
                '+' => p + current,
                '-' => p - current,
                '*' => p * current,
                '/' => if current != 0.0 { p / current } else { f64::INFINITY },
                _ => return,
            };
            self.display = if result.is_finite() {
                if result.fract() == 0.0 {
                    format!("{}", result as i64)
                } else {
                    format!("{:.6}", result).trim_end_matches('0').trim_end_matches('.').to_string()
                }
            } else {
                "Error".to_string()
            };
            self.previous_value = Some(result);
            self.waiting_for_new_value = true;
            self.operator = None;
        }
    }

    pub fn toggle_sign(&mut self) {
        if let Ok(num) = self.display.parse::<f64>() {
            self.display = format!("{}", -num);
        }
    }

    pub fn percent(&mut self) {
        if let Ok(num) = self.display.parse::<f64>() {
            self.display = format!("{}", num / 100.0);
        }
    }

    pub fn set_mode(&mut self, mode: CalculatorMode) {
        self.mode = mode;
        // When switching modes, we might want to reset or convert the display
        // For now, just change the mode
    }
}

#[component]
pub fn Config(state: Signal<CalculatorState>) -> Element {
    let mut state = state;
    let mode = state.read().mode;

    let standard_bg = if mode == CalculatorMode::Standard { "#3182ce" } else { "#2d3748" };
    let programmer_bg = if mode == CalculatorMode::Programmer { "#3182ce" } else { "#2d3748" };
    let scientific_bg = if mode == CalculatorMode::Scientific { "#3182ce" } else { "#2d3748" };

    rsx! {
        div {
            style: "display: flex; gap: 0.5rem; padding: 0.5rem;",
            button {
                style: "padding: 0.5rem 1rem; border: none; border-radius: 0.25rem; background: {standard_bg}; color: white; cursor: pointer;",
                onclick: move |_| state.write().set_mode(CalculatorMode::Standard),
                "Standard"
            }
            button {
                style: "padding: 0.5rem 1rem; border: none; border-radius: 0.25rem; background: {programmer_bg}; color: white; cursor: pointer;",
                onclick: move |_| state.write().set_mode(CalculatorMode::Programmer),
                "Programmer"
            }
            button {
                style: "padding: 0.5rem 1rem; border: none; border-radius: 0.25rem; background: {scientific_bg}; color: white; cursor: pointer;",
                onclick: move |_| state.write().set_mode(CalculatorMode::Scientific),
                "Scientific"
            }
        }
    }
}

#[component]
pub fn Main(state: Signal<CalculatorState>) -> Element {
    let mut state = state;

    let button_style = "font-size: 1.5rem; padding: 1rem; border: none; border-radius: 0.5rem; margin: 0.25rem; cursor: pointer; transition: background 0.2s;";
    let number_style = "background: #2d3748; color: white;";
    let operator_style = "background: #ed8936; color: white;";
    let special_style = "background: #4a5568; color: white;";
    let clear_style = "background: #e53e3e; color: white;";

    rsx! {
        div {
            style: "background: rgba(255, 255, 255, 0.1); backdrop-filter: blur(10px); border-radius: 1.5rem; padding: 2rem; box-shadow: 0 20px 60px rgba(0,0,0,0.3); max-width: 400px; width: 100%;",
            // Display
            div {
                style: "background: rgba(0, 0, 0, 0.3); color: white; font-size: 3rem; text-align: right; padding: 1rem; border-radius: 0.75rem; margin-bottom: 1.5rem; overflow: hidden; min-height: 4rem;",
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