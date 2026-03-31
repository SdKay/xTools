//! 主题系统模块
//!
//! 提供 Light/Dark 主题切换功能，包含完整的配色方案

/// 主题类型枚举
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// 浅色主题
    Light,
    /// 深色主题
    Dark,
}

impl Theme {
    /// 切换到另一个主题
    pub fn toggle(&self) -> Self {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }
}

/// 主题配色方案
#[derive(Clone, PartialEq)]
pub struct ThemeColors {
    /// 背景渐变起始色
    pub gradient_start: &'static str,
    /// 背景渐变结束色
    pub gradient_end: &'static str,
    /// 侧边栏背景
    pub sidebar_bg: &'static str,
    /// 侧边栏边框色
    pub sidebar_border: &'static str,
    /// 卡片/面板背景
    pub card_bg: &'static str,
    /// 主色调（按钮、选中项）
    pub primary: &'static str,
    /// 主色调悬停
    pub primary_hover: &'static str,
    /// 强调色
    pub accent: &'static str,
    /// 文本主色
    pub text_primary: &'static str,
    /// 文本次色
    pub text_secondary: &'static str,
    /// 文本弱化色
    pub text_muted: &'static str,
    /// 数字按钮背景
    pub num_btn_bg: &'static str,
    /// 操作符按钮背景
    pub op_btn_bg: &'static str,
    /// 特殊按钮背景
    pub special_btn_bg: &'static str,
    /// 清除按钮背景
    pub clear_btn_bg: &'static str,
    /// 输入框背景
    pub input_bg: &'static str,
    /// 状态栏背景
    pub statusbar_bg: &'static str,
    /// 状态栏边框
    pub statusbar_border: &'static str,
}

impl ThemeColors {
    /// 获取深色主题配色
    pub fn dark() -> Self {
        Self {
            gradient_start: "#1a1a2e",
            gradient_end: "#16213e",
            sidebar_bg: "rgba(22, 33, 62, 0.95)",
            sidebar_border: "rgba(255, 255, 255, 0.08)",
            card_bg: "rgba(15, 52, 96, 0.6)",
            primary: "#0f3460",
            primary_hover: "#1a4a7a",
            accent: "#e94560",
            text_primary: "#ffffff",
            text_secondary: "rgba(255, 255, 255, 0.85)",
            text_muted: "rgba(255, 255, 255, 0.5)",
            num_btn_bg: "#2d3748",
            op_btn_bg: "#ed8936",
            special_btn_bg: "#4a5568",
            clear_btn_bg: "#e53e3e",
            input_bg: "rgba(0, 0, 0, 0.3)",
            statusbar_bg: "rgba(22, 33, 62, 0.95)",
            statusbar_border: "rgba(255, 255, 255, 0.08)",
        }
    }

    /// 获取浅色主题配色
    pub fn light() -> Self {
        Self {
            gradient_start: "#f0f2f5",
            gradient_end: "#e0e5ec",
            sidebar_bg: "rgba(255, 255, 255, 0.95)",
            sidebar_border: "rgba(0, 0, 0, 0.08)",
            card_bg: "rgba(255, 255, 255, 0.9)",
            primary: "#2196f3",
            primary_hover: "#1976d2",
            accent: "#ff5722",
            text_primary: "#1a1a2e",
            text_secondary: "rgba(26, 26, 46, 0.85)",
            text_muted: "rgba(26, 26, 46, 0.5)",
            num_btn_bg: "#c0c5cc",
            op_btn_bg: "#ff9800",
            special_btn_bg: "#9e9e9e",
            clear_btn_bg: "#f44336",
            input_bg: "rgba(0, 0, 0, 0.05)",
            statusbar_bg: "rgba(255, 255, 255, 0.95)",
            statusbar_border: "rgba(0, 0, 0, 0.08)",
        }
    }
}

/// 根据主题类型获取对应的配色方案
pub fn get_colors(theme: Theme) -> ThemeColors {
    match theme {
        Theme::Light => ThemeColors::light(),
        Theme::Dark => ThemeColors::dark(),
    }
}
