use ratatui::style::Color;

#[derive(Clone)]
pub struct ColorTheme {
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub border: Color,
    pub header_bg: Color,
    pub header_fg: Color,
    pub selected_bg: Color,
    pub selected_fg: Color,
    pub cpu_low: Color,
    pub cpu_mid: Color,
    pub cpu_high: Color,
    pub mem_color: Color,
    pub swap_color: Color,
    pub net_up: Color,
    pub net_down: Color,
    pub disk_color: Color,
    pub proc_name: Color,
    pub muted: Color,
}

impl ColorTheme {
    pub fn tokyonight() -> Self {
        Self {
            bg: Color::Rgb(26, 27, 38),
            fg: Color::Rgb(192, 202, 245),
            accent: Color::Rgb(122, 162, 247),
            border: Color::Rgb(86, 95, 137),
            header_bg: Color::Rgb(36, 40, 59),
            header_fg: Color::Rgb(122, 162, 247),
            selected_bg: Color::Rgb(41, 46, 66),
            selected_fg: Color::Rgb(224, 175, 104),
            cpu_low: Color::Rgb(158, 206, 106),
            cpu_mid: Color::Rgb(224, 175, 104),
            cpu_high: Color::Rgb(247, 118, 142),
            mem_color: Color::Rgb(187, 154, 247),
            swap_color: Color::Rgb(125, 207, 255),
            net_up: Color::Rgb(158, 206, 106),
            net_down: Color::Rgb(125, 207, 255),
            disk_color: Color::Rgb(224, 175, 104),
            proc_name: Color::Rgb(192, 202, 245),
            muted: Color::Rgb(86, 95, 137),
        }
    }

    pub fn dracula() -> Self {
        Self {
            bg: Color::Rgb(40, 42, 54),
            fg: Color::Rgb(248, 248, 242),
            accent: Color::Rgb(189, 147, 249),
            border: Color::Rgb(68, 71, 90),
            header_bg: Color::Rgb(50, 52, 67),
            header_fg: Color::Rgb(189, 147, 249),
            selected_bg: Color::Rgb(68, 71, 90),
            selected_fg: Color::Rgb(241, 250, 140),
            cpu_low: Color::Rgb(80, 250, 123),
            cpu_mid: Color::Rgb(241, 250, 140),
            cpu_high: Color::Rgb(255, 85, 85),
            mem_color: Color::Rgb(189, 147, 249),
            swap_color: Color::Rgb(139, 233, 253),
            net_up: Color::Rgb(80, 250, 123),
            net_down: Color::Rgb(139, 233, 253),
            disk_color: Color::Rgb(255, 184, 108),
            proc_name: Color::Rgb(248, 248, 242),
            muted: Color::Rgb(98, 114, 164),
        }
    }

    pub fn nord() -> Self {
        Self {
            bg: Color::Rgb(46, 52, 64),
            fg: Color::Rgb(236, 239, 244),
            accent: Color::Rgb(136, 192, 208),
            border: Color::Rgb(67, 76, 94),
            header_bg: Color::Rgb(59, 66, 82),
            header_fg: Color::Rgb(136, 192, 208),
            selected_bg: Color::Rgb(67, 76, 94),
            selected_fg: Color::Rgb(235, 203, 139),
            cpu_low: Color::Rgb(163, 190, 140),
            cpu_mid: Color::Rgb(235, 203, 139),
            cpu_high: Color::Rgb(191, 97, 106),
            mem_color: Color::Rgb(180, 142, 173),
            swap_color: Color::Rgb(136, 192, 208),
            net_up: Color::Rgb(163, 190, 140),
            net_down: Color::Rgb(136, 192, 208),
            disk_color: Color::Rgb(208, 135, 112),
            proc_name: Color::Rgb(236, 239, 244),
            muted: Color::Rgb(76, 86, 106),
        }
    }

    pub fn monokai() -> Self {
        Self {
            bg: Color::Rgb(39, 40, 34),
            fg: Color::Rgb(248, 248, 242),
            accent: Color::Rgb(102, 217, 239),
            border: Color::Rgb(75, 75, 65),
            header_bg: Color::Rgb(50, 51, 44),
            header_fg: Color::Rgb(102, 217, 239),
            selected_bg: Color::Rgb(62, 63, 55),
            selected_fg: Color::Rgb(230, 219, 116),
            cpu_low: Color::Rgb(166, 226, 46),
            cpu_mid: Color::Rgb(230, 219, 116),
            cpu_high: Color::Rgb(249, 38, 114),
            mem_color: Color::Rgb(174, 129, 255),
            swap_color: Color::Rgb(102, 217, 239),
            net_up: Color::Rgb(166, 226, 46),
            net_down: Color::Rgb(102, 217, 239),
            disk_color: Color::Rgb(253, 151, 31),
            proc_name: Color::Rgb(248, 248, 242),
            muted: Color::Rgb(117, 113, 94),
        }
    }

    pub fn all() -> Vec<(&'static str, Self)> {
        vec![
            ("Tokyo Night", Self::tokyonight()),
            ("Dracula", Self::dracula()),
            ("Nord", Self::nord()),
            ("Monokai", Self::monokai()),
        ]
    }

    pub fn cpu_color(&self, pct: f64) -> Color {
        if pct < 50.0 {
            self.cpu_low
        } else if pct < 80.0 {
            self.cpu_mid
        } else {
            self.cpu_high
        }
    }
}
