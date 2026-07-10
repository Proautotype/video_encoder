use crate::models::{
    encoding_plan::EncodingPlan,
    rendition::Rendition,
    video_info::{Catalogeue, VideoInfo},
};

pub struct EncodingPlanner;

impl EncodingPlanner {
    pub fn create(video: &VideoInfo) -> EncodingPlan {
        let mut renditions: Vec<Rendition> = Vec::new();

        Catalogeue::system().iter().for_each(|catalogue| {
            if catalogue.height <= video.height {
                renditions.push(
                    Rendition {
                    name: catalogue.name.clone(),
                    width: catalogue.width,
                    height: catalogue.height,
                    video_bitrate: catalogue.video_bitrate,
                    audio_bitrate: catalogue.audio_bitrate,
                });
            }
        });

        return EncodingPlan {
            renditions: renditions,
        };
    }
}
