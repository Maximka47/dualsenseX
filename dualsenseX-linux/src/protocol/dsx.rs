use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DsxPacket {
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Instruction {
    #[serde(rename = "type")]
    pub kind: u8,
    pub parameters: Vec<serde_json::Value>,
}

impl Instruction {
    // parameters[0] = controller index
    // parameters[1] = trigger (0=left, 1=right)
    // parameters[2] = mode
    // parameters[3..] = force values
    pub fn trigger(&self) -> Option<Trigger> {
        match self.parameters.get(1)?.as_u64()? {
            0 => Some(Trigger::Left),
            1 => Some(Trigger::Right),
            _ => None,
        }
    }

    pub fn mode(&self) -> Option<u8> {
        Some(self.parameters.get(2)?.as_u64()? as u8)
    }

    pub fn forces(&self) -> Vec<u8> {
        self.parameters.iter().skip(3)
            .filter_map(|v| v.as_u64().map(|n| n as u8))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Trigger {
    Left,
    Right,
}