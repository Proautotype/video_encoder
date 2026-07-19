use std::{
    fmt::format, sync::{
        Arc, Mutex, mpsc::Sender,
    }, thread,
};

use crate::{
    events::worker_message::WorkerMessage,
    infrastructure::mpeg_service::FfmpegService,
    models::{encoding_plan::EncodingJob, encoding_request::EncodingRequest},
};

type JobQueue = Arc<Mutex<Vec<Arc<Mutex<EncodingJob>>>>>;

pub struct ParallelJobRunner;

impl ParallelJobRunner {
    pub fn run(jobs: Vec<Arc<Mutex<EncodingJob>>>, worker_count: usize, sender: Sender<WorkerMessage>) {
        let queue = Arc::new(Mutex::new(jobs));

        for i in 0..worker_count {
            let cloned_sender = sender.clone();
            let queue_clone = Arc::clone(&queue);
            thread::spawn(move || {
                Self::worker(i, queue_clone, cloned_sender);
            });
        }

    }

    pub fn worker(id: usize, queue: JobQueue, sender: Sender<WorkerMessage>) {
        loop {
            let job = {
                let mut jobs = queue.lock().unwrap();
                jobs.pop()
            };
            let mut job_id = String::new(); ;
            let encoding_request = match job {
                Some(job) => {
                    let locked_job = job.lock().unwrap();
                    job_id = locked_job.id.clone();
                    let encode = EncodingRequest {
                        id: locked_job.id.clone(),
                        input: locked_job.input.clone(),
                        output: locked_job.output.clone(),
                        width: locked_job.width,
                        height: locked_job.height,
                        video_bitrate: locked_job.video_bitrate,
                        audio_bitrate: locked_job.audio_bitrate,
                    };
                    sender.send(WorkerMessage::JobCompleted { job_id: encode.id.clone() }).unwrap();

                    encode
                }
                None => {
                    println!("[Worker {}] No more jobs. Exiting.", id);
                    sender.send(WorkerMessage::JobFailed { job_id: job_id, reason:"No more jobs".into() }).unwrap();
                    break;
                }
            };

            // sender
            sender.send(WorkerMessage::JobStarted { job_id: encoding_request.id.clone() }).unwrap();

            match FfmpegService::execute(&encoding_request){
                Ok(_) => {
                    sender.send(WorkerMessage::JobCompleted { job_id: encoding_request.id.clone() }).unwrap();
                }
                Err(error) => {
                     println!("[Worker {}] Error: {}", id, error);
                     sender.send(WorkerMessage::JobFailed { 
                        job_id: encoding_request.id.clone(),
                        reason: error.to_string(),
                    }).unwrap();
                },
            }
            sender
                .send(WorkerMessage::JobCompleted {
                    job_id: encoding_request.id.clone(),
                })
                .unwrap();
        }
    }
}
