//! 取色器工具模块
//!
//! 提供颜色选择功能，支持 HEX、RGB、HSL 格式输出

use crate::theme::ThemeColors;
use dioxus::prelude::*;

/// 颜色格式枚举
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ColorFormat {
    /// HEX 格式 (#RRGGBB)
    Hex,
    /// RGB 格式 (rgb(r, g, b))
    Rgb,
    /// HSL 格式 (hsl(h, s%, l%))
    Hsl,
}

impl ColorFormat {
    /// 获取格式名称
    pub fn name(&self) -> &'static str {
        match self {
            ColorFormat::Hex => "HEX",
            ColorFormat::Rgb => "RGB",
            ColorFormat::Hsl => "HSL",
        }
    }
}

/// RGB 颜色
#[derive(Clone, Copy)]
pub struct Color {
    /// 红色分量 (0-255)
    pub r: u8,
    /// 绿色分量 (0-255)
    pub g: u8,
    /// 蓝色分量 (0-255)
    pub b: u8,
}

impl Color {
    /// 创建新的颜色
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// 转换为 HEX 格式字符串
    pub fn to_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// 转换为 RGB 格式字符串
    pub fn to_rgb(&self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }

    /// 转换为 HSL 格式字符串
    pub fn to_hsl(&self) -> String {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let mut h = 0.0;
        let l = (max + min) / 2.0;
        let s = if delta == 0.0 {
            0.0
        } else {
            delta / (1.0 - (2.0 * l - 1.0).abs())
        };

        if delta != 0.0 {
            h = if max == r {
                ((g - b) / delta) % 6.0
            } else if max == g {
                ((b - r) / delta) + 2.0
            } else {
                ((r - g) / delta) + 4.0
            } * 60.0;

            if h < 0.0 {
                h += 360.0;
            }
        }

        format!("hsl({:.0}, {:.0}%, {:.0}%)", h, s * 100.0, l * 100.0)
    }
}

/// 取色器状态
#[derive(Clone)]
pub struct ColorPickerState {
    /// 当前选择的颜色
    pub color: Color,
    /// 当前输出格式
    pub format: ColorFormat,
}

impl ColorPickerState {
    /// 创建新的取色器状态
    pub fn new() -> Self {
        Self {
            color: Color::new(100, 150, 200),
            format: ColorFormat::Hex,
        }
    }

    /// 设置颜色值
    pub fn set_color(&mut self, r: u8, g: u8, b: u8) {
        self.color = Color::new(r, g, b);
    }

    /// 设置输出格式
    pub fn set_format(&mut self, format: ColorFormat) {
        self.format = format;
    }

    /// 获取当前格式的颜色字符串
    pub fn get_color_string(&self) -> String {
        match self.format {
            ColorFormat::Hex => self.color.to_hex(),
            ColorFormat::Rgb => self.color.to_rgb(),
            ColorFormat::Hsl => self.color.to_hsl(),
        }
    }
}

/// 取色器配置栏组件
///
/// 提供格式切换按钮
#[component]
pub fn Config(state: Signal<ColorPickerState>, colors: ThemeColors) -> Element {
    let mut state = state;
    let format = state.read().format;

    let hex_bg = if format == ColorFormat::Hex {
        colors.primary
    } else {
        colors.special_btn_bg
    };
    let rgb_bg = if format == ColorFormat::Rgb {
        colors.primary
    } else {
        colors.special_btn_bg
    };
    let hsl_bg = if format == ColorFormat::Hsl {
        colors.primary
    } else {
        colors.special_btn_bg
    };

    let btn_style = "padding: 0.5rem 1rem; border: none; border-radius: 0.375rem; color: white; cursor: pointer; transition: all 0.2s ease; font-weight: 500;";

    rsx! {
        div {
            style: "display: flex; gap: 0.5rem; padding: 0.5rem; flex-wrap: wrap;",
            button {
                style: "{btn_style} background: {hex_bg};",
                onclick: move |_| state.write().set_format(ColorFormat::Hex),
                "HEX"
            }
            button {
                style: "{btn_style} background: {rgb_bg};",
                onclick: move |_| state.write().set_format(ColorFormat::Rgb),
                "RGB"
            }
            button {
                style: "{btn_style} background: {hsl_bg};",
                onclick: move |_| state.write().set_format(ColorFormat::Hsl),
                "HSL"
            }
        }
    }
}

/// 取色器主界面组件
///
/// 提供颜色选择滑块和预设颜色
#[component]
pub fn Main(state: Signal<ColorPickerState>, colors: ThemeColors) -> Element {
    let mut state = state;
    let color = state.read().color;
    let color_hex = color.to_hex();

    let slider_label_style = format!(
        "color: {}; width: 3rem; font-weight: 500;",
        colors.text_primary
    );

    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 1.5rem; padding: 2rem; background: {colors.card_bg}; backdrop-filter: blur(10px); border-radius: 1.5rem; box-shadow: 0 20px 60px rgba(0,0,0,0.15); max-width: 400px; width: 100%;",

            // Color preview
            div {
                style: "display: flex; flex-direction: column; align-items: center; gap: 1rem;",
                div {
                    style: "width: 200px; height: 200px; border-radius: 1rem; border: 3px solid {colors.sidebar_border}; background: {color_hex}; box-shadow: 0 8px 32px rgba(0,0,0,0.2);",
                }
                div {
                    style: "font-size: 1.5rem; color: {colors.text_primary}; font-weight: bold; font-family: monospace;",
                    "{state.read().get_color_string()}"
                }
            }

            // Color sliders
            div {
                style: "display: flex; flex-direction: column; gap: 1rem;",

                // Red slider
                div {
                    style: "display: flex; align-items: center; gap: 1rem;",
                    span {
                        style: "{slider_label_style}",
                        "R: {color.r}"
                    }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "255",
                        value: "{color.r}",
                        oninput: move |e| {
                            if let Ok(value) = e.value().parse::<u8>() {
                                let mut state = state.write();
                                state.set_color(value, color.g, color.b);
                            }
                        },
                        style: "flex: 1; accent-color: #e53e3e; cursor: pointer;",
                    }
                }

                // Green slider
                div {
                    style: "display: flex; align-items: center; gap: 1rem;",
                    span {
                        style: "{slider_label_style}",
                        "G: {color.g}"
                    }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "255",
                        value: "{color.g}",
                        oninput: move |e| {
                            if let Ok(value) = e.value().parse::<u8>() {
                                let mut state = state.write();
                                state.set_color(color.r, value, color.b);
                            }
                        },
                        style: "flex: 1; accent-color: #38a169; cursor: pointer;",
                    }
                }

                // Blue slider
                div {
                    style: "display: flex; align-items: center; gap: 1rem;",
                    span {
                        style: "{slider_label_style}",
                        "B: {color.b}"
                    }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "255",
                        value: "{color.b}",
                        oninput: move |e| {
                            if let Ok(value) = e.value().parse::<u8>() {
                                let mut state = state.write();
                                state.set_color(color.r, color.g, value);
                            }
                        },
                        style: "flex: 1; accent-color: #3182ce; cursor: pointer;",
                    }
                }
            }

            // Color presets
            div {
                style: "display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.5rem;",
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #e53e3e; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(229, 62, 62),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #dd6b20; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(221, 107, 32),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #d69e2e; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(214, 158, 46),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #38a169; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(56, 161, 105),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #319795; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(49, 151, 149),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #3182ce; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(49, 130, 206),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #805ad5; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(128, 90, 213),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #d53f8c; cursor: pointer; transition: transform 0.1s ease;",
                    onclick: move |_| state.write().set_color(213, 63, 140),
                    ""
                }
            }
        }
    }
}
