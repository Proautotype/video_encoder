use std::{
    sync::{
        Arc, Mutex,
        mpsc::{ Sender},
    },
    thread,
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
        let mut handles = vec![];

        for i in 0..worker_count {
            let cloned_sender = sender.clone();
            let queue_clone = Arc::clone(&queue);
            let handle = thread::spawn(move || {
                Self::worker(i, queue_clone, cloned_sender);
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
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
                    let _job = job.lock().unwrap();
                    job_id = _job.id.clone();
                    EncodingRequest {
                        id: job_id.clone(),
                        input: _job.input.clone(),
                        output: _job.output.clone(),
                        width: _job.width,
                        height: _job.height,
                        video_bitrate: _job.video_bitrate,
                        audio_bitrate: _job.audio_bitrate,
                    }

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
