use std::fs;

use crate::models::encoding_request::{EncodingRequest};
use crate::{infrastructure::command_executioner::CommandExecutor};
use std::io::Result;

pub struct FfmpegService;

impl FfmpegService {

    pub fn execute(job: &EncodingRequest)-> Result<std::process::Output> {
        let video_filter = format!("scale={}:{}", job.width, job.height);
        let video_bitrate = format!("{}k", job.video_bitrate / 1000);
        let audio_bitrate = format!("{}k", job.audio_bitrate / 1000);

        let args = [
            "-y",
            "-i",
            &job.input,
            "-vf",
            &video_filter,
            "-c:v",
            "libx264",
            "-b:v",
            &video_bitrate,
            "-c:a",
            "aac",
            "-b:a",
            &audio_bitrate,
            &job.output,
        ];

        println!("Encoding args {:?} ", args);

        CommandExecutor::runw("ffmpeg", &args)
        // Ok(_)
    }

    pub fn check_version() {
        CommandExecutor::run("ffmpeg", &["-version"]);
    }

    pub fn convert_to_mp4(input: &str, output: &str) {
        CommandExecutor::run(
            "ffmpeg",
            &["-i", input, "-c:v", "libx264", "-c:a", "aac", output],
        );
    }

    pub fn generate_hlf(input: &str, output_dir: &str) {
        fs::create_dir_all(output_dir).expect("Could not create output directory");

        let output_file = format!("{}/index.m3u8", output_dir);

        CommandExecutor::run(
            "ffmpeg",
            &[
                "-i",
                input,
                "-codec:V",
                "libx264",
                "-codec:a",
                "aac",
                "-hls_time",
                "6",
                "-hls_playlist_type",
                "vod",
                &output_file,
            ],
        );
    }
}
