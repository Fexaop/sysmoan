use std::collections::{HashMap, VecDeque};
use sysinfo::Networks;

const HISTORY_LEN: usize = 60;

#[derive(Clone)]
pub struct IfaceData {
    pub name: String,
    pub rx_rate: u64,
    pub tx_rate: u64,
    pub rx_total: u64,
    pub tx_total: u64,
    pub rx_history: VecDeque<u64>,
    pub tx_history: VecDeque<u64>,
    prev_rx: u64,
    prev_tx: u64,
}

impl IfaceData {
    fn new(name: String) -> Self {
        Self {
            name,
            rx_rate: 0,
            tx_rate: 0,
            rx_total: 0,
            tx_total: 0,
            rx_history: VecDeque::with_capacity(HISTORY_LEN),
            tx_history: VecDeque::with_capacity(HISTORY_LEN),
            prev_rx: 0,
            prev_tx: 0,
        }
    }
}

pub struct NetData {
    pub interfaces: Vec<IfaceData>,
    networks: Networks,
    iface_map: HashMap<String, usize>,
}

impl NetData {
    pub fn new() -> Self {
        Self {
            interfaces: Vec::new(),
            networks: Networks::new_with_refreshed_list(),
            iface_map: HashMap::new(),
        }
    }

    pub fn update(&mut self) {
        self.networks.refresh();

        for (name, data) in self.networks.iter() {
            let idx = if let Some(&i) = self.iface_map.get(name.as_str()) {
                i
            } else {
                let i = self.interfaces.len();
                self.iface_map.insert(name.clone(), i);
                self.interfaces.push(IfaceData::new(name.clone()));
                i
            };

            let iface = &mut self.interfaces[idx];
            let rx = data.total_received();
            let tx = data.total_transmitted();

            iface.rx_rate = rx.saturating_sub(iface.prev_rx);
            iface.tx_rate = tx.saturating_sub(iface.prev_tx);
            iface.prev_rx = rx;
            iface.prev_tx = tx;
            iface.rx_total = rx;
            iface.tx_total = tx;

            if iface.rx_history.len() >= HISTORY_LEN {
                iface.rx_history.pop_front();
            }
            if iface.tx_history.len() >= HISTORY_LEN {
                iface.tx_history.pop_front();
            }
            iface.rx_history.push_back(iface.rx_rate);
            iface.tx_history.push_back(iface.tx_rate);
        }
    }
}
