use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tri_core::frame::{Area, Frame};

const FILE: &str = "frame.json";

#[derive(Clone)]
pub struct Frames {
    file: PathBuf,
}

impl Frames {
    pub fn new(folder: &Path) -> Self {
        Self {
            file: folder.join(FILE),
        }
    }

    pub fn load(&self) -> Option<Frame> {
        let kept: Value = serde_json::from_slice(&fs::read(&self.file).ok()?).ok()?;
        let side = |name: &str| kept[name].as_f64().map(|side| side as f32);
        Some(Frame {
            area: Area {
                x: side("x")?,
                y: side("y")?,
                width: side("width")?,
                height: side("height")?,
            },
            maximized: kept["maximized"].as_bool().unwrap_or_default(),
            screen: kept["screen"].as_str().map(str::to_owned),
        })
    }

    pub fn save(&self, frame: &Frame) -> io::Result<()> {
        let kept = json!({
            "x": frame.area.x,
            "y": frame.area.y,
            "width": frame.area.width,
            "height": frame.area.height,
            "maximized": frame.maximized,
            "screen": frame.screen,
        });
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&self.file, format!("{kept:#}\n"))
    }
}
