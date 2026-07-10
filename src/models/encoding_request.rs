#[derive(Debug, Default)]
pub struct EncodingRequest {
    pub id: String,
    pub input: String,
    pub output: String,
    pub width: u32,
    pub height: u32,
    pub video_bitrate: u64,
    pub audio_bitrate: u64,
}