use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use crate::models::encoding_plan::{EncodingJob, JobStatus};

pub type SharedJob = Arc<Mutex<EncodingJob>>;

pub struct JobRegistry {
    jobs: HashMap<String, SharedJob>,
}

impl JobRegistry {
    pub fn new(jobs: Vec<SharedJob>) -> Self {
        let mut hashed_jobs: HashMap<String, SharedJob> = HashMap::new();
        for job in jobs {
            let id = job.lock().unwrap().id.clone();
            hashed_jobs.insert(id, job);
        }
        JobRegistry { jobs: hashed_jobs }
    }

    pub fn find(&self, id: &str) -> Option<SharedJob> {
        return self.jobs.get(id).map(Arc::clone);
    }

    pub fn all(&self) -> Vec<SharedJob> {
        self.jobs.values().map(Arc::clone).collect()
    }

    pub fn mark_running(&self, id: &str) {
        Self::internal_job_marker(self, id, JobStatus::Running);
    }

    pub fn mark_completed(&self, id: &str) {
        Self::internal_job_marker(self, id, JobStatus::Completed);
    }

    pub fn mark_failed(&self, id: &str, reason: &str) {
        Self::internal_job_marker(self, id, JobStatus::Failed(reason.into()));
    }

    pub fn is_all_completed(&self) -> bool{
       return self.all().iter().all(|job| job.lock().unwrap().status == JobStatus::Completed);
    }

    fn internal_job_marker(&self, id: &str, status: JobStatus) {
        if let Some(job) = self.jobs.get(id) {
            job.lock().unwrap().status = status;
        }
    }

    pub fn get_completion_percentage(&self) -> f32 {
        let total_jobs = self.jobs.len();
        if total_jobs == 0 {
            return 100.0;
        }

        let completed_jobs = self.jobs
            .values()
            .filter(|job| {
                let locked = job.lock().unwrap();
                // Match your completed criteria. Note: if you want "Failed" jobs to 
                // count as 'processed/done' for the total bar, you can add them here too.
                locked.status == JobStatus::Completed
            })
            .count();

        (completed_jobs as f32 / total_jobs as f32) * 100.0
    }
}
