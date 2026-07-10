use serde::Deserialize;

use crate::models::statics::SYSTEM_CATALOGUES;

#[derive(Debug, Deserialize)]
pub struct VideoInfo {
    pub filename: String,

    pub width: u32,
    pub height: u32,

    pub duration: f64,

    pub bitrate: u64,

    pub video_codec: String,

    pub audio_codec: String,

    pub fps: f64,

    pub file_size: u64,

    pub channels: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Stream {
    pub codec_type: String,

    pub codec_name: String,

    pub width: Option<u32>,

    pub height: Option<u32>,

    pub avg_frame_rate: Option<String>,

    pub bit_rate: Option<String>,

    pub channels: Option<u32>,
    pub duration: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Format {
    pub filename: String,

    pub duration: String,

    pub size: String,

    pub bit_rate: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ProbeResponse {
    pub streams: Vec<Stream>,
    pub format: Format,
}

#[derive(Debug, Deserialize)]
pub struct SystemCatalogues {
    pub catalogues: Vec<Catalogeue>,
}

#[derive(Debug, Deserialize)]
pub struct Catalogeue {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub video_bitrate: u64,
    pub audio_bitrate: u64,
}

impl Catalogeue {
    pub fn system() -> Vec<Catalogeue> {
        let system_catalogues: SystemCatalogues = serde_json::from_str(SYSTEM_CATALOGUES).unwrap();
        system_catalogues.catalogues
    }
}
