use crate::{
    infrastructure::command_executioner::CommandExecutor, models::video_info::ProbeResponse,
};

pub struct FfProbeService;

impl FfProbeService {
    pub fn read_video_info(input: &str) -> ProbeResponse {
        let rs = CommandExecutor::runi(
            "ffprobe",
            &[
                "-v",
                "quiet",
                "-print_format",
                "json",
                "-show_format",
                "-show_streams",
                input,
            ],
        );

        let probe = serde_json::from_str(&rs).unwrap();
        // println!("Probe Info ->  {:#?}", probe);
        probe
    }
}
