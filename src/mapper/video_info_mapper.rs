use crate::models::video_info::{ProbeResponse, VideoInfo};

pub struct VideoInfoMapper;

impl VideoInfoMapper {
    pub fn from(probe: &ProbeResponse) -> VideoInfo {
        // 1. Separate your video and audio streams safely by reference
        let video_stream = probe
            .streams
            .iter()
            .find(|s| s.codec_type == "video")
            .expect("No video stream found in probe response");

        let audio_stream = probe.streams.iter().find(|s| s.codec_type == "audio");

        VideoInfo {
            filename: probe.clone().format.filename,
            width: video_stream.width.unwrap_or(0),
            height: video_stream.height.unwrap_or(0),

            // These are already numeric/Option types in your struct:
            duration: video_stream.duration.parse().unwrap_or(0.0),
            bitrate: video_stream.bit_rate.clone().unwrap().parse().unwrap_or(0),

            // These are owned Strings, so we clone them to move them into VideoInfo
            video_codec: video_stream.codec_name.clone(),
            audio_codec: audio_stream
                .map(|s| s.codec_name.clone())
                .unwrap_or_else(|| "none".to_string()),

            // FIXED: Using Self:: to call the internal helper function
            // Using .as_deref() turns Option<String> neatly into Option<&str>
            fps: Self::parse_fps(video_stream.avg_frame_rate.as_deref().unwrap_or("0/0")),

            file_size: probe.format.size.clone().parse().unwrap_or(0),

            // Safely pulling channels from the audio stream instead of the video stream
            channels: audio_stream.and_then(|s| s.channels).unwrap_or(0),
        }
    }

    fn parse_fps(ffprobe_fps: &str) -> f64 {
        let parts: Vec<&str> = ffprobe_fps.split('/').collect();
        if parts.len() == 2 {
            let num: f64 = parts[0].parse().unwrap_or(0.0);
            let den: f64 = parts[1].parse().unwrap_or(1.0);
            if den != 0.0 {
                return num / den;
            }
        }
        0.0
    }
}
