use std::sync::mpsc::{self, Receiver};

use crate::{
    events::worker_message::WorkerMessage, infrastructure::{parallel_job_runner::ParallelJobRunner, probe_service::FfProbeService}, mapper::video_info_mapper::VideoInfoMapper, models::{
        encoding_plan::EncodingPlan,
        video_info::{ProbeResponse, VideoInfo},
    }, services::{encoding_planner::EncodingPlanner, job_builder::JobBuilder, job_registry::JobRegistry},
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
    input: String,                       // represents input file
    probe: Option<ProbeResponse>, // represents the media file info after probe (video, audio)
    video_info: Option<VideoInfo>, // represents extracted video info
    encoding_plan: Option<EncodingPlan>, // represents the encoding plan containing several renditions
    job_registry: JobRegistry,
    receiver: Option<Receiver<WorkerMessage>>,
}

impl EncodingSession {
    pub fn new(input: &str) -> EncodingSession {
        // create the channel
        EncodingSession {
            worker_count: 3,
            session_state: SessionState::Created,
            input: input.to_string(),
            probe: None,
            video_info: None,
            encoding_plan: None,
            job_registry: JobRegistry::new(Vec::new()),
            receiver: None,
        }
    }

    pub fn start(&mut self) {
        let (tx, rx) = mpsc::channel::<WorkerMessage>();
        self.receiver = Some(rx);

        self.session_state = SessionState::Probing;
        self.probe = Some(FfProbeService::read_video_info(&self.input.clone()));

        println!("Probe Info ->  {:#?}", self.probe);
        self.session_state = SessionState::ExtractingVideoInfo;
        self.video_info = Some(VideoInfoMapper::from(
            &self.probe.as_ref().expect("Video mapping failed"),
        ));

        println!("video_info ->  {:#?}", self.video_info);

        self.session_state = SessionState::Planning;
        self.encoding_plan = Some(EncodingPlanner::create(
            &self.video_info.as_ref().expect("Planning encoding failed"),
        ));

        println!(
            "encoding_plan -> "
        );

        self.session_state = SessionState::BuildingJobs;
        let encoding_jobs = JobBuilder::build(
            self.input.clone(),
            &self.encoding_plan.as_ref().expect("building jobs failed"),
        );
        self.job_registry = JobRegistry::new(encoding_jobs);
        self.session_state = SessionState::Encoding;

        // `run` clones `tx` for each worker and drops its own copy, so the channel
        // stays open only while workers are alive. Move `tx` in (don't keep a copy)
        // and take the receiver out of `self`.
        let handles = ParallelJobRunner::run(self.job_registry.all(), self.worker_count, tx);
        let rx = self.receiver.take().expect("Receiver missing");

        // Drain messages until every worker has finished and dropped its sender.
        // Terminating on channel disconnect (rather than an "all completed" check
        // mid-stream) guarantees the loop always closes exactly once, and never
        // before the encodes are actually done.
        for message in rx.iter() {
            println!("Received: {:?}", message);

            match message {
                WorkerMessage::JobStarted { job_id } => {
                    self.job_registry.mark_running(&job_id);
                }
                WorkerMessage::JobCompleted { job_id } => {
                    self.job_registry.mark_completed(&job_id);
                }
                WorkerMessage::JobFailed { job_id, reason } => {
                    self.job_registry.mark_failed(&job_id, &reason);
                }
            }
        }

        // Ensure the worker threads have fully exited before we inspect results.
        for handle in handles {
            let _ = handle.join();
        }

        if self.job_registry.is_all_completed() {
            self.session_state = SessionState::Packaging;
            println!("All jobs completed");
        } else {
            self.session_state = SessionState::Failed;
            println!("Some jobs did not complete successfully");
        }
    }

    pub fn get_completion_percentage(&self) -> f32 {
        self.job_registry.get_completion_percentage()
    }
}
