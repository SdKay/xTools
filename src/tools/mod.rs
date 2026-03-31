pub mod calculator;
pub mod color_picker;

/// 工具类型枚举
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Calculator,
    ColorPicker,
}

impl Tool {
    /// 获取工具名称
    pub fn name(&self) -> &'static str {
        match self {
            Tool::Calculator => "Calculator",
            Tool::ColorPicker => "Color Picker",
        }
    }

    /// 获取工具图标
    pub fn icon(&self) -> &'static str {
        match self {
            Tool::Calculator => "🧮",
            Tool::ColorPicker => "🎨",
        }
    }

    /// 获取工具所需的最小高度（像素）
    pub fn min_height(&self) -> u32 {
        match self {
            // 计算器：显示区域 + 按钮行（5行按钮 + padding）
            Tool::Calculator => 620,
            // 取色器：颜色预览 + 滑块 + 预设
            Tool::ColorPicker => 650,
        }
    }
}

/// 获取所有工具列表
pub fn all_tools() -> Vec<Tool> {
    vec![Tool::Calculator, Tool::ColorPicker]
}
