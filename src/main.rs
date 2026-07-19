use crate::{infrastructure::probe_service::FfProbeService, services::encoding_session::EncodingSession};

mod events;
mod infrastructure;
mod mapper;
mod models;
mod services;

fn main() {
    EncodingSession::new("Hokum.mp4").start();
}
