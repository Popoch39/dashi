//! The thread that uses the keyring. An operation can block for as long as the user takes to
//! unlock it, and they have to happen in the order they were asked for: one thread does both.

use std::{
    io,
    sync::{Arc, mpsc},
    thread,
};

use tokio::sync::oneshot;

use super::credential_store::CredentialStore;

type Job = Box<dyn FnOnce(&dyn CredentialStore) + Send>;

pub struct KeyringWorker {
    jobs: mpsc::Sender<Job>,
}

impl KeyringWorker {
    /// Starts the thread, which ends with the worker.
    ///
    /// # Errors
    ///
    /// When the system refuses a new thread.
    pub fn start(credentials: Arc<dyn CredentialStore>) -> io::Result<Self> {
        let (jobs, queue) = mpsc::channel::<Job>();
        thread::Builder::new()
            .name("keyring".to_owned())
            .spawn(move || {
                for job in queue {
                    job(&*credentials);
                }
            })?;
        Ok(Self { jobs })
    }

    /// Runs `operation` after the ones asked for before. Its result never comes if the thread
    /// died.
    pub fn run<T: Send + 'static>(
        &self,
        operation: impl FnOnce(&dyn CredentialStore) -> T + Send + 'static,
    ) -> oneshot::Receiver<T> {
        let (result, receiver) = oneshot::channel();
        let job: Job = Box::new(move |credentials| {
            // Nobody may be waiting for it anymore.
            result.send(operation(credentials)).ok();
        });
        // A job that cannot be sent is dropped, which closes the channel of its result.
        self.jobs.send(job).ok();
        receiver
    }
}
