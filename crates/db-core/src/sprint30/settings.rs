//! Editor, date, accessibility, language, and shortcut prefs for Sprint 30.

/// Fixed system shortcuts. Custom bindings may not rewrite these.
pub const SYSTEM_SHORTCUTS: &[(&str, &str)] = &[
    ("search", "Ctrl+K"),
    ("new-object", "Ctrl+N"),
    ("help", "Ctrl+/"),
    ("copilot", "Ctrl+J"),
];

/// Shown when enabling local-only mode.
pub const LOCAL_ONLY_EXPLAIN: &str = "local-network";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    Start,
    Center,
    End,
}

impl Justify {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Start => Self::Center,
            Self::Center => Self::End,
            Self::End => Self::Start,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorPrefs {
    pub font: String,
    pub size: u32,
    pub justify: Justify,
}

impl Default for EditorPrefs {
    fn default() -> Self {
        Self {
            font: "Inter".into(),
            size: 16,
            justify: Justify::Start,
        }
    }
}

impl EditorPrefs {
    pub fn label(&self) -> String {
        format!(
            "font:{}|size:{}|justify:{}",
            self.font,
            self.size,
            self.justify.as_str()
        )
    }

    pub fn cycle(&mut self, step: u8) {
        match step % 3 {
            1 => {
                self.font = "JetBrains Mono".into();
                self.size = 14;
                self.justify = Justify::Start;
            }
            2 => {
                self.font = "Source Serif".into();
                self.size = 18;
                self.justify = Justify::Center;
            }
            _ => {
                self.font = "Inter".into();
                self.size = 16;
                self.justify = Justify::End.next(); // End → Start
                self.justify = Justify::Start;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePrefs {
    pub format: String,
    pub week_start: String,
}

impl Default for DatePrefs {
    fn default() -> Self {
        Self {
            format: "YYYY-MM-DD".into(),
            week_start: "mon".into(),
        }
    }
}

impl DatePrefs {
    pub fn label(&self) -> String {
        format!("date:{}|week-start:{}", self.format, self.week_start)
    }

    pub fn cycle(&mut self, step: u8) {
        match step % 3 {
            1 => {
                self.format = "MM/DD/YYYY".into();
                self.week_start = "sun".into();
            }
            2 => {
                self.format = "DD.MM.YYYY".into();
                self.week_start = "mon".into();
            }
            _ => {
                self.format = "YYYY-MM-DD".into();
                self.week_start = "mon".into();
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessibilityPrefs {
    pub reduce_motion: bool,
    pub text_scale: String,
    pub high_contrast: bool,
}

impl Default for AccessibilityPrefs {
    fn default() -> Self {
        Self {
            reduce_motion: false,
            text_scale: "100".into(),
            high_contrast: false,
        }
    }
}

impl AccessibilityPrefs {
    pub fn label(&self) -> String {
        format!(
            "motion:{}|text-scale:{}|contrast:{}",
            if self.reduce_motion { "reduce" } else { "full" },
            self.text_scale,
            if self.high_contrast {
                "high"
            } else {
                "standard"
            }
        )
    }

    pub fn cycle(&mut self, step: u8) {
        match step % 3 {
            1 => {
                self.reduce_motion = true;
                self.text_scale = "os".into();
                self.high_contrast = false;
            }
            2 => {
                self.reduce_motion = true;
                self.text_scale = "os".into();
                self.high_contrast = true;
            }
            _ => *self = Self::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceLanguage {
    English,
    Arabic,
    Hebrew,
}

impl InterfaceLanguage {
    pub fn label(self) -> String {
        match self {
            Self::English => "lang:en|dir:ltr".into(),
            Self::Arabic => "lang:ar|dir:rtl".into(),
            Self::Hebrew => "lang:he|dir:rtl".into(),
        }
    }

    pub fn cycle(&mut self, step: u8) {
        *self = match step % 3 {
            1 => Self::Arabic,
            2 => Self::Hebrew,
            _ => Self::English,
        };
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomShortcut {
    pub action: String,
    pub keys: String,
}
