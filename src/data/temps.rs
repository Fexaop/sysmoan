use sysinfo::Components;

#[derive(Clone)]
pub struct TempSensor {
    pub label: String,
    pub current: f32,
    pub critical: Option<f32>,
    pub high: f32,
}

pub struct TempData {
    pub sensors: Vec<TempSensor>,
    components: Components,
}

impl TempData {
    pub fn new() -> Self {
        Self {
            sensors: Vec::new(),
            components: Components::new_with_refreshed_list(),
        }
    }

    pub fn update(&mut self) {
        self.components.refresh();
        self.sensors = self
            .components
            .iter()
            .map(|c| TempSensor {
                label: c.label().to_string(),
                current: c.temperature(),
                critical: c.critical(),
                high: c.max(),
            })
            .collect();
    }
}
