use std::{
    sync::{
        Arc, Mutex, mpsc::Sender,
    },
    thread::{self, JoinHandle},
};

use crate::{
    events::worker_message::WorkerMessage,
    infrastructure::mpeg_service::FfmpegService,
    models::{encoding_plan::EncodingJob, encoding_request::EncodingRequest},
};

type JobQueue = Arc<Mutex<Vec<Arc<Mutex<EncodingJob>>>>>;

pub struct ParallelJobRunner;

impl ParallelJobRunner {
    pub fn run(
        jobs: Vec<Arc<Mutex<EncodingJob>>>,
        worker_count: usize,
        sender: Sender<WorkerMessage>,
    ) -> Vec<JoinHandle<()>> {
        let queue = Arc::new(Mutex::new(jobs));

        let mut handles = Vec::with_capacity(worker_count);
        for i in 0..worker_count {
            let cloned_sender = sender.clone();
            let queue_clone = Arc::clone(&queue);
            handles.push(thread::spawn(move || {
                Self::worker(i, queue_clone, cloned_sender);
            }));
        }

        // Drop the runner's own sender so the only remaining senders belong to the
        // spawned workers. Once every worker finishes and drops its clone, the
        // channel disconnects and the listener loop can terminate.
        drop(sender);

        handles
    }

    pub fn worker(id: usize, queue: JobQueue, sender: Sender<WorkerMessage>) {
        loop {
            let job = {
                let mut jobs = queue.lock().unwrap();
                jobs.pop()
            };

            let Some(job) = job else {
                println!("[Worker {}] No more jobs. Exiting.", id);
                break;
            };

            // Copy out the fields we need and release the job lock before running
            // ffmpeg so the listener isn't blocked while encoding is in progress.
            let encoding_request = {
                let locked_job = job.lock().unwrap();
                EncodingRequest {
                    id: locked_job.id.clone(),
                    input: locked_job.input.clone(),
                    output: locked_job.output.clone(),
                    width: locked_job.width,
                    height: locked_job.height,
                    video_bitrate: locked_job.video_bitrate,
                    audio_bitrate: locked_job.audio_bitrate,
                }
            };

            if sender
                .send(WorkerMessage::JobStarted {
                    job_id: encoding_request.id.clone(),
                })
                .is_err()
            {
                // Listener has gone away; no point continuing.
                break;
            }

            let message = match FfmpegService::execute(&encoding_request) {
                Ok(output) if output.status.success() => WorkerMessage::JobCompleted {
                    job_id: encoding_request.id.clone(),
                },
                Ok(output) => {
                    let reason = format!("ffmpeg exited with {}", output.status);
                    println!("[Worker {}] {}", id, reason);
                    WorkerMessage::JobFailed {
                        job_id: encoding_request.id.clone(),
                        reason,
                    }
                }
                Err(error) => {
                    println!("[Worker {}] Error: {}", id, error);
                    WorkerMessage::JobFailed {
                        job_id: encoding_request.id.clone(),
                        reason: error.to_string(),
                    }
                }
            };

            if sender.send(message).is_err() {
                break;
            }
        }
    }
}
