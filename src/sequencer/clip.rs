/// Clip launcher data - the Bitwig/Ableton-like clip grid.

use serde::{Deserialize, Serialize};
use super::pattern::Pattern;

/// A clip references a pattern and has launch settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub pattern_id: usize,
    pub name: String,
    pub color: [u8; 3], // RGB
    pub playing: bool,
    pub muted: bool,
    pub loop_enabled: bool,
    pub quantization: LaunchQuantization,
}

impl Clip {
    pub fn new(pattern_id: usize, name: &str) -> Self {
        Clip {
            pattern_id,
            name: name.to_string(),
            color: [100, 200, 150],
            playing: false,
            muted: false,
            loop_enabled: true,
            quantization: LaunchQuantization::Bar,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum LaunchQuantization {
    Free,
    Beat,
    Bar,
    FourBars,
}

/// A scene is a horizontal row of clips that launch together.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub clips: Vec<Option<usize>>, // clip index per track, None = empty
}

impl Scene {
    pub fn new(name: &str, num_tracks: usize) -> Self {
        Scene {
            name: name.to_string(),
            clips: vec![None; num_tracks],
        }
    }
}

/// The clip launcher grid: tracks × scenes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipLauncher {
    pub tracks: usize,
    pub scenes: Vec<Scene>,
    pub clips: Vec<Clip>,
}

impl ClipLauncher {
    pub fn new(tracks: usize, scenes_count: usize) -> Self {
        ClipLauncher {
            tracks,
            scenes: (0..scenes_count)
                .map(|i| Scene::new(&format!("Scene {}", i + 1), tracks))
                .collect(),
            clips: Vec::new(),
        }
    }

    pub fn add_clip(&mut self, pattern_id: usize, name: &str) -> usize {
        let idx = self.clips.len();
        self.clips.push(Clip::new(pattern_id, name));
        idx
    }

    pub fn set_clip(&mut self, scene: usize, track: usize, clip_idx: usize) {
        if scene < self.scenes.len() && track < self.tracks {
            self.scenes[scene].clips[track] = Some(clip_idx);
        }
    }
}
