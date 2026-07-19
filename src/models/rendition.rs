
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::encoding_plan::{EncodingJob, JobStatus};

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct Rendition {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub video_bitrate: u64,
    pub audio_bitrate: u64,
}

impl Rendition {
    pub fn to_encoding_job(&self, name: &str) -> EncodingJob {
        EncodingJob {
            id: Uuid::new_v4().to_string(),
            input: name.into(),
            output: format!("/tmp/{}_{}.mp4", name, self.name.clone()),
            width: self.width,
            height: self.height,
            video_bitrate: self.video_bitrate,
            audio_bitrate: self.audio_bitrate,
            status: JobStatus::Pending
        }
    }
}
