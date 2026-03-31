use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ColorFormat {
    Hex,
    Rgb,
    Hsl,
}

impl ColorFormat {
    pub fn name(&self) -> &'static str {
        match self {
            ColorFormat::Hex => "HEX",
            ColorFormat::Rgb => "RGB",
            ColorFormat::Hsl => "HSL",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn to_rgb(&self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }

    pub fn to_hsl(&self) -> String {
        // Simple RGB to HSL conversion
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

#[derive(Clone)]
pub struct ColorPickerState {
    pub color: Color,
    pub format: ColorFormat,
}

impl ColorPickerState {
    pub fn new() -> Self {
        Self {
            color: Color::new(100, 150, 200),
            format: ColorFormat::Hex,
        }
    }

    pub fn set_color(&mut self, r: u8, g: u8, b: u8) {
        self.color = Color::new(r, g, b);
    }

    pub fn set_format(&mut self, format: ColorFormat) {
        self.format = format;
    }

    pub fn get_color_string(&self) -> String {
        match self.format {
            ColorFormat::Hex => self.color.to_hex(),
            ColorFormat::Rgb => self.color.to_rgb(),
            ColorFormat::Hsl => self.color.to_hsl(),
        }
    }
}

#[component]
pub fn Config(state: Signal<ColorPickerState>) -> Element {
    let mut state = state;
    let format = state.read().format;

    let hex_bg = if format == ColorFormat::Hex { "#3182ce" } else { "#2d3748" };
    let rgb_bg = if format == ColorFormat::Rgb { "#3182ce" } else { "#2d3748" };
    let hsl_bg = if format == ColorFormat::Hsl { "#3182ce" } else { "#2d3748" };

    rsx! {
        div {
            style: "display: flex; gap: 0.5rem; padding: 0.5rem;",
            button {
                style: "padding: 0.5rem 1rem; border: none; border-radius: 0.25rem; background: {hex_bg}; color: white; cursor: pointer;",
                onclick: move |_| state.write().set_format(ColorFormat::Hex),
                "HEX"
            }
            button {
                style: "padding: 0.5rem 1rem; border: none; border-radius: 0.25rem; background: {rgb_bg}; color: white; cursor: pointer;",
                onclick: move |_| state.write().set_format(ColorFormat::Rgb),
                "RGB"
            }
            button {
                style: "padding: 0.5rem 1rem; border: none; border-radius: 0.25rem; background: {hsl_bg}; color: white; cursor: pointer;",
                onclick: move |_| state.write().set_format(ColorFormat::Hsl),
                "HSL"
            }
        }
    }
}

#[component]
pub fn Main(state: Signal<ColorPickerState>) -> Element {
    let mut state = state;
    let color = state.read().color;
    let color_hex = color.to_hex();

    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 1.5rem; padding: 2rem; background: rgba(255, 255, 255, 0.1); backdrop-filter: blur(10px); border-radius: 1.5rem; box-shadow: 0 20px 60px rgba(0,0,0,0.3); max-width: 400px; width: 100%;",

            // Color preview
            div {
                style: "display: flex; flex-direction: column; align-items: center; gap: 1rem;",
                div {
                    style: "width: 200px; height: 200px; border-radius: 1rem; border: 3px solid rgba(255, 255, 255, 0.3); background: {color_hex};",
                }
                div {
                    style: "font-size: 1.5rem; color: white; font-weight: bold;",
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
                        style: "color: white; width: 3rem;",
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
                        style: "flex: 1; accent-color: #e53e3e;",
                    }
                }
                // Green slider
                div {
                    style: "display: flex; align-items: center; gap: 1rem;",
                    span {
                        style: "color: white; width: 3rem;",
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
                        style: "flex: 1; accent-color: #38a169;",
                    }
                }
                // Blue slider
                div {
                    style: "display: flex; align-items: center; gap: 1rem;",
                    span {
                        style: "color: white; width: 3rem;",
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
                        style: "flex: 1; accent-color: #3182ce;",
                    }
                }
            }

            // Color presets
            div {
                style: "display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.5rem;",
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #e53e3e; cursor: pointer;",
                    onclick: move |_| state.write().set_color(229, 62, 62),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #dd6b20; cursor: pointer;",
                    onclick: move |_| state.write().set_color(221, 107, 32),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #d69e2e; cursor: pointer;",
                    onclick: move |_| state.write().set_color(214, 158, 46),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #38a169; cursor: pointer;",
                    onclick: move |_| state.write().set_color(56, 161, 105),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #319795; cursor: pointer;",
                    onclick: move |_| state.write().set_color(49, 151, 149),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #3182ce; cursor: pointer;",
                    onclick: move |_| state.write().set_color(49, 130, 206),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #805ad5; cursor: pointer;",
                    onclick: move |_| state.write().set_color(128, 90, 213),
                    ""
                }
                button {
                    style: "padding: 0.75rem; border: none; border-radius: 0.5rem; background: #d53f8c; cursor: pointer;",
                    onclick: move |_| state.write().set_color(213, 63, 140),
                    ""
                }
            }
        }
    }
}