pub mod calculator;
pub mod color_picker;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Calculator,
    ColorPicker,
}

impl Tool {
    pub fn name(&self) -> &'static str {
        match self {
            Tool::Calculator => "Calculator",
            Tool::ColorPicker => "Color Picker",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Tool::Calculator => "🧮",
            Tool::ColorPicker => "🎨",
        }
    }
}

pub fn all_tools() -> Vec<Tool> {
    vec![Tool::Calculator, Tool::ColorPicker]
}