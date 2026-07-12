use crate::models::rendition::Rendition;

pub struct EncodingPlan {
    pub renditions: Vec<Rendition>,
}

#[derive(Debug)]
pub struct EncodingJob {
    pub id: String,
    pub input: String,
    pub output: String,
    pub width: u32,
    pub height: u32,
    pub video_bitrate: u64,
    pub audio_bitrate: u64,
    pub status: JobStatus
}

#[derive(Debug, PartialEq)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed(String)
}