use std::sync::Arc;
use tokio::process::Command;
use tokio::sync::RwLock;
use crate::protocol::dsx::Instruction;

pub struct Controller {
    pub device: Arc<RwLock<Option<String>>>,
}

pub async fn detect_device() -> Option<String> {
    let output = Command::new("dualsensectl")
        .arg("-l")
        .output()
        .await
        .ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines() {
        let trimmed = line.trim();
        let candidate = trimmed.split_whitespace().next()?;
        if candidate.len() == 17 && candidate.chars().filter(|c| *c == ':').count() == 5 {
            tracing::info!("Auto-detected controller: {}", candidate);
            return Some(candidate.to_string());
        }
    }

    tracing::warn!("No DualSense controller found");
    None
}

impl Controller {
    pub fn new(device: Arc<RwLock<Option<String>>>) -> Self {
        Self { device }
    }

    pub async fn handle_instruction(&self, instruction: &Instruction) {
        // type 2 = TriggerUpdate in Race Element's DSX protocol
        if instruction.kind != 2 {
            tracing::debug!("Skipping instruction type {}", instruction.kind);
            return;
        }

        let trigger = match instruction.trigger() {
            Some(t) => t,
            None => return,
        };

        let trigger_str = match trigger {
            crate::protocol::dsx::Trigger::Left => "left",
            crate::protocol::dsx::Trigger::Right => "right",
        };

        let mode = match instruction.mode() {
            Some(m) => m,
            None => return,
        };

        let forces = instruction.forces();

        let scale_strength = |v: u8| -> u8 {
            let scaled = (v as f32 / 255.0 * 7.0).round() as u8 + 1;
            scaled.clamp(1, 8)
        };

        let scale_position = |v: u8| -> u8 {
            ((v as f32 / 255.0) * 9.0).round() as u8
        };

        // modes (numeric):
        // 0 = off/normal
        // 1 = feedback (resistance)
        // 2 = weapon
        // 3 = bow
        // 4 = galloping
        // 5 = machine
        // 6 = vibration
        let args: Vec<String> = match mode {
            0 => vec![
                "trigger".into(), trigger_str.into(), "off".into()
            ],
            1 => vec![
                "trigger".into(), trigger_str.into(), "feedback".into(),
                scale_position(*forces.get(0).unwrap_or(&0)).to_string(),
                scale_strength(*forces.get(1).unwrap_or(&1)).to_string(),
            ],
            2 => vec![
                "trigger".into(), trigger_str.into(), "weapon".into(),
                scale_position(*forces.get(0).unwrap_or(&0)).to_string(),
                scale_position(*forces.get(1).unwrap_or(&0)).to_string(),
                scale_strength(*forces.get(2).unwrap_or(&1)).to_string(),
            ],
            3 => vec![
                "trigger".into(), trigger_str.into(), "bow".into(),
                scale_position(*forces.get(0).unwrap_or(&0)).to_string(),
                scale_position(*forces.get(1).unwrap_or(&0)).to_string(),
                scale_strength(*forces.get(2).unwrap_or(&1)).to_string(),
                scale_strength(*forces.get(3).unwrap_or(&1)).to_string(),
            ],
            5 => vec![
                "trigger".into(), trigger_str.into(), "machine".into(),
                scale_position(*forces.get(0).unwrap_or(&0)).to_string(),
                scale_position(*forces.get(1).unwrap_or(&0)).to_string(),
                scale_strength(*forces.get(2).unwrap_or(&1)).to_string(),
                scale_strength(*forces.get(3).unwrap_or(&1)).to_string(),
                forces.get(4).unwrap_or(&0).to_string(),
                forces.get(5).unwrap_or(&0).to_string(),
            ],
            6 => vec![
                "trigger".into(), trigger_str.into(), "vibration".into(),
                scale_position(*forces.get(0).unwrap_or(&0)).to_string(),
                forces.get(1).unwrap_or(&0).to_string(),
                forces.get(2).unwrap_or(&0).to_string(),
            ],
            _ => {
                tracing::warn!("Unknown trigger mode: {}", mode);
                return;
            }
        };

        self.run_dualsensectl(args).await;
    }

    async fn run_dualsensectl(&self, args: Vec<String>) {
        let device = self.device.read().await;
        let mut cmd = Command::new("dualsensectl");

        if let Some(device) = &*device {
            cmd.arg("-d").arg(device);
        } else {
            tracing::warn!("No controller connected, skipping dualsensectl command");
            return;
        }

        cmd.args(&args);

        match cmd.output().await {
            Ok(output) => {
                if !output.status.success() {
                    tracing::warn!(
                        "dualsensectl error: {}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                } else {
                    tracing::debug!("dualsensectl ok: {:?}", args);
                }
            }
            Err(e) => {
                tracing::error!("Failed to run dualsensectl: {}", e);
            }
        }
    }
}