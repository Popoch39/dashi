//! A thread for what can block, such as a keyring the user has to unlock or a slow disk. Its jobs
//! happen in the order they were asked for.

use std::{io, sync::mpsc, thread};

use tokio::sync::oneshot;

type Job<T> = Box<dyn FnOnce(&T) + Send>;

/// Owns the `T` its jobs work with.
pub struct Worker<T> {
    jobs: mpsc::Sender<Job<T>>,
}

impl<T: Send + 'static> Worker<T> {
    /// Starts the thread `name`, which ends with the worker.
    ///
    /// # Errors
    ///
    /// When the system refuses a new thread.
    pub fn start(name: &str, tool: T) -> io::Result<Self> {
        let (jobs, queue) = mpsc::channel::<Job<T>>();
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                for job in queue {
                    job(&tool);
                }
            })?;
        Ok(Self { jobs })
    }

    /// Runs `operation` after the ones asked for before. Its result never comes if the thread
    /// died.
    pub fn run<R: Send + 'static>(
        &self,
        operation: impl FnOnce(&T) -> R + Send + 'static,
    ) -> oneshot::Receiver<R> {
        let (result, receiver) = oneshot::channel();
        let job: Job<T> = Box::new(move |tool| {
            // Nobody may be waiting for it anymore.
            result.send(operation(tool)).ok();
        });
        // A job that cannot be sent is dropped, which closes the channel of its result.
        self.jobs.send(job).ok();
        receiver
    }
}
