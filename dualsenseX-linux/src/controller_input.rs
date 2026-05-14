// use std::fs;
// use std::fs::File;
// use std::io::{BufRead, BufReader, Read};
// use std::path::{Path, PathBuf};
// use std::process::{Command, Stdio};
// use std::thread;

// use anyhow::{Context, Result};
// use tokio::sync::watch;
// use tracing::{error, info};

#[derive(Debug, Clone, Default)]
pub struct ControllerInputState {
    pub left_trigger: Option<u8>,
    pub right_trigger: Option<u8>,
    pub left_stick: Option<(i32, i32)>,
    pub right_stick: Option<(i32, i32)>,
    pub cross: Option<bool>,
    pub circle: Option<bool>,
    pub square: Option<bool>,
    pub triangle: Option<bool>,
    pub l1: Option<bool>,
    pub r1: Option<bool>,
}

impl ControllerInputState {
    fn update_key_by_name(&mut self, name: &str, value: i32) -> bool {
        let pressed = value != 0;
        match name {
            "BTN_SOUTH" => self.cross = Some(pressed),
            "BTN_EAST" => self.circle = Some(pressed),
            "BTN_WEST" => self.square = Some(pressed),
            "BTN_NORTH" => self.triangle = Some(pressed),
            "BTN_TL" => self.l1 = Some(pressed),
            "BTN_TR" => self.r1 = Some(pressed),
            _ => return false,
        }
        true
    }

    fn update_abs_by_name(&mut self, name: &str, value: i32) -> bool {
        match name {
            "ABS_X" => {
                let y = self.left_stick.map(|(_, y)| y).unwrap_or(0);
                self.left_stick = Some((value, y));
            }
            "ABS_Y" => {
                let x = self.left_stick.map(|(x, _)| x).unwrap_or(0);
                self.left_stick = Some((x, value));
            }
            "ABS_RX" => {
                let y = self.right_stick.map(|(_, y)| y).unwrap_or(0);
                self.right_stick = Some((value, y));
            }
            "ABS_RY" => {
                let x = self.right_stick.map(|(x, _)| x).unwrap_or(0);
                self.right_stick = Some((x, value));
            }
            "ABS_Z" => {
                self.left_trigger = Some(value.clamp(0, 255) as u8);
            }
            "ABS_RZ" => {
                self.right_trigger = Some(value.clamp(0, 255) as u8);
            }
            _ => return false,
        }
        true
    }
}

// pub fn spawn_monitor(tx: watch::Sender<ControllerInputState>) {
//     thread::spawn(move || {
//         if let Err(err) = run_monitor(tx) {
//             error!("Controller input monitor failed: {}", err);
//         }
//     });
// }

// fn run_monitor(tx: watch::Sender<ControllerInputState>) -> Result<()> {
//     let path = find_dualsense_device()?;
//     info!("Monitoring controller input on {}", path.display());

//     File::open(&path).with_context(|| {
//         format!("cannot open {}: permission denied or missing access rights", path.display())
//     })?;

//     let mut child = Command::new("evtest")
//         .arg("--grab")
//         .arg(&path)
//         .stdout(Stdio::piped())
//         .stderr(Stdio::piped())
//         .spawn()
//         .context("starting evtest")?;

//     let stdout = child
//         .stdout
//         .take()
//         .context("capturing evtest stdout")?;
//     let stderr = child
//         .stderr
//         .take()
//         .context("capturing evtest stderr")?;

//     let stderr_handle = thread::spawn(move || {
//         let mut reader = BufReader::new(stderr);
//         let mut text = String::new();
//         let _ = reader.read_to_string(&mut text);
//         text
//     });

//     let reader = BufReader::new(stdout);
//     let mut state = ControllerInputState::default();
//     for line in reader.lines() {
//         let line = line.context("reading evtest output")?;
//         if process_evtest_line(&line, &mut state) {
//             let _ = tx.send(state.clone());
//         }
//     }

//     let status = child.wait().context("waiting for evtest")?;
//     let stderr_text = stderr_handle
//         .join()
//         .unwrap_or_else(|_| "<failed to capture stderr>".to_string());
//     let stderr_suffix = if stderr_text.is_empty() {
//         String::new()
//     } else {
//         format!(": {}", stderr_text)
//     };

//     anyhow::bail!("evtest exited with {}{}", status, stderr_suffix);
// }

// fn process_evtest_line(line: &str, state: &mut ControllerInputState) -> bool {
//     let trimmed = line.trim();
//     if !trimmed.contains("EV_KEY") && !trimmed.contains("EV_ABS") {
//         return false;
//     }

//     let code_name = match parse_evtest_code_name(trimmed) {
//         Some(name) => name,
//         None => return false,
//     };
//     let value = match parse_evtest_value(trimmed) {
//         Some(value) => value,
//         None => return false,
//     };

//     if trimmed.contains("EV_KEY") {
//         state.update_key_by_name(&code_name, value)
//     } else if trimmed.contains("EV_ABS") {
//         state.update_abs_by_name(&code_name, value)
//     } else {
//         false
//     }
// }

// fn parse_evtest_code_name(line: &str) -> Option<String> {
//     let code_part = line.split("code ").nth(1)?;
//     let name_part = code_part.split('(').nth(1)?;
//     Some(name_part.split(')').next()?.to_string())
// }

// fn parse_evtest_value(line: &str) -> Option<i32> {
//     let value_part = line.split("value ").nth(1)?;
//     value_part
//         .trim()
//         .split_whitespace()
//         .next()
//         .and_then(|s| s.parse().ok())
// }

// fn find_dualsense_device() -> Result<PathBuf> {
//     let by_id = Path::new("/dev/input/by-id");
//     if by_id.is_dir() {
//         let mut any_candidate: Option<PathBuf> = None;

//         for entry in fs::read_dir(by_id).context("reading /dev/input/by-id")? {
//             let entry = entry.context("reading /dev/input/by-id entry")?;
//             let name = entry.file_name().to_string_lossy().to_string();
//             if !name.contains("DualSense") || !name.contains("event") {
//                 continue;
//             }

//             let target = fs::read_link(entry.path()).with_context(|| {
//                 format!("resolving symlink {}", entry.path().display())
//             })?;
//             let path = Path::new("/dev/input").join(target);

//             if name.contains("event-joystick") {
//                 return Ok(path);
//             }

//             if any_candidate.is_none() {
//                 any_candidate = Some(path);
//             }
//         }

//         if let Some(path) = any_candidate {
//             return Ok(path);
//         }
//     }

//     anyhow::bail!("DualSense input device not found")
// }
