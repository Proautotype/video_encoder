use std::sync::mpsc::{self, Receiver};

use crate::{
    events::worker_message::WorkerMessage, infrastructure::{parallel_job_runner::ParallelJobRunner, probe_service::FfProbeService}, mapper::video_info_mapper::VideoInfoMapper, models::{
        encoding_plan::EncodingPlan,
        video_info::{ProbeResponse, VideoInfo},
    }, services::{encoding_planner::EncodingPlanner, job_builder::JobBuilder, job_registry::SharedJob},
};

pub enum SessionState {
    Created,
    Probing,
    ExtractingVideoInfo,
    Planning,
    BuildingJobs,
    Encoding,
    Packaging,
    Completed,
    Failed,
}
pub struct EncodingSession {
    worker_count: usize,
    session_state: SessionState,
    input: String,               // represents input file
    probe: Option<ProbeResponse>,        // represents the media file info after probe (video, audio)
    video_info: Option<VideoInfo>,       // represents extracted video info
    encoding_plan: Option<EncodingPlan>, // represents the encoding plan containing several renditions
    encoding_jobs: Vec<SharedJob>,
    receiver: Option<Receiver<WorkerMessage>>,
}

impl EncodingSession {
    pub fn new(input: &str)-> EncodingSession {
        // create the channel

        EncodingSession {
            worker_count: 3,
            session_state: SessionState::Created,
            input: input.to_string(),
            probe: None,
            video_info: None,
            encoding_plan: None,
            encoding_jobs: vec![],
            receiver: None,
        }
        
    }
    pub fn start(&mut self) {
        let (tx, rx) = mpsc::channel::<WorkerMessage>();
        self.receiver = Some(rx);
        self.session_state = SessionState::Probing;
        self.probe = Some(FfProbeService::read_video_info(&self.input.clone()));
        self.session_state = SessionState::ExtractingVideoInfo;
        self.video_info = Some(VideoInfoMapper::from(&self.probe.as_ref().expect("Video mapping failed")));
        self.session_state = SessionState::Planning;
        self.encoding_plan = Some(EncodingPlanner::create(&self.video_info.as_ref().expect("Planning encoding failed")));
        self.session_state = SessionState::BuildingJobs;
        let jobs = JobBuilder::build(self.input.clone(), &self.encoding_plan.as_ref().expect("building jobs failed"));
        self.session_state = SessionState::Encoding;
        ParallelJobRunner::run(jobs, self.worker_count, tx);
    }
}

// define the tools for DI
pub trait VideoProbe {
    fn probe(&self, input: &str) -> ProbeResponse;
}

pub trait PlanBuilder {
    fn build(&self, video: &VideoInfo) -> EncodingPlan;
}

pub trait JobFactory {
    fn build(&self, plan: &EncodingPlan) -> Vec<SharedJob>;
}

pub trait JobRunner {
    fn run(&self, jobs: Vec<SharedJob>);
}
