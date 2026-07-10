use std::sync::{Arc, Mutex};

use crate::models::encoding_plan::{EncodingJob, EncodingPlan};

pub struct JobBuilder;

type SharedJob = Arc<Mutex<EncodingJob>>;
type SharedJobs = Vec<SharedJob>;

impl JobBuilder {
    pub fn build(input: String, plan: &EncodingPlan) -> SharedJobs {
        let mut jobs: SharedJobs = Vec::new();

        for rendition in plan.renditions.clone() {
            let job = rendition.to_encoding_job(&input);
            jobs.push(
                Arc::new(Mutex::new(job))
            );
        }

        jobs
    }
}
