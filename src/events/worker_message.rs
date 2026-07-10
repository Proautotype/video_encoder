#[derive(Debug, Clone)]
pub enum WorkerMessage {

    JobStarted {
        job_id: String,
    },

    JobCompleted {
        job_id: String,
    },

    JobFailed {
        job_id: String,
        reason: String,
    },
}
