//! CC-04, CC-38 · Local bounded request queue. Producers never wait for capacity.
//! One reply slot per job binds responses to their requester. Callers must
//! independently budget the number and byte size of held frame buffers.

use super::{Envelope, Fault, PROTOCOL_VERSION, Reply, Request, WorkerKind};
use std::{
    num::NonZeroUsize,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    },
    time::Instant,
};

/// CC-04 · Construct one queue per service stage, each with its own capacity.
pub fn bounded<T, R>(
    worker: WorkerKind,
    capacity: NonZeroUsize,
) -> (Inbox<T, R>, Receiver<Work<T, R>>) {
    let (sender, receiver) = mpsc::sync_channel(capacity.get());
    (Inbox { worker, sender }, receiver)
}

/// CC-04 · Producers may share this through an Arc.
pub struct Inbox<T, R> {
    worker: WorkerKind,
    sender: SyncSender<Work<T, R>>,
}

/// CC-04 · Cancellation is cooperative and works before or after dequeue.
#[derive(Clone)]
pub struct Control {
    cancelled: Arc<AtomicBool>,
    deadline: Instant,
}

impl Control {
    /// CC-04 · Signal cancellation without needing a free request slot.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// CC-04 · Call between bounded units of work and before staging any output.
    pub fn checkpoint(&self) -> Result<(), Fault> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(Fault::Cancelled)
        } else if Instant::now() >= self.deadline {
            Err(Fault::DeadlineExceeded)
        } else {
            Ok(())
        }
    }

    /// CC-04 · Limit each blocking device call to the remaining stage budget.
    pub fn deadline(&self) -> Instant {
        self.deadline
    }
}

/// CC-04 · A single owner receives a request and can return at most one reply.
pub struct Work<T, R> {
    request: Request<T>,
    control: Control,
    reply: SyncSender<Reply<R>>,
}

/// CC-04 · Dropping the pending handle cancels work and releases queued results.
pub struct Pending<R> {
    envelope: Envelope,
    control: Control,
    reply: Receiver<Reply<R>>,
}

impl<T, R> Inbox<T, R> {
    /// CC-04 · The caller supplies a monotonic stage deadline, including queue time.
    /// On backpressure return ownership of the unsent payload for later scheduling.
    pub fn submit(
        &self,
        request: Request<T>,
        deadline: Instant,
    ) -> Result<Pending<R>, (Fault, Request<T>)> {
        let envelope = request.envelope;
        if envelope.protocol != PROTOCOL_VERSION {
            return Err((Fault::ProtocolMismatch, request));
        }
        if envelope.worker != self.worker {
            return Err((Fault::WrongWorker, request));
        }
        if deadline <= Instant::now() {
            return Err((Fault::DeadlineExceeded, request));
        }
        let (sender, reply) = mpsc::sync_channel(1);
        let control = Control {
            cancelled: Arc::new(AtomicBool::new(false)),
            deadline,
        };
        let work = Work {
            request,
            control: control.clone(),
            reply: sender,
        };
        match self.sender.try_send(work) {
            Ok(()) => Ok(Pending {
                envelope,
                control,
                reply,
            }),
            Err(TrySendError::Full(item)) => Err((Fault::QueueFull, item.request)),
            Err(TrySendError::Disconnected(item)) => Err((Fault::Disconnected, item.request)),
        }
    }
}

impl<T, R> Work<T, R> {
    /// CC-04 · Resolve the live context from the scheduler before accessing media.
    pub fn envelope(&self) -> Envelope {
        self.request.envelope
    }

    /// CC-04 · Reject stale jobs before touching the requested resources.
    pub fn begin(&self, current: Envelope) -> Result<(&T, &Control), Fault> {
        self.envelope().validate_against(current)?;
        self.control.checkpoint()?;
        Ok((&self.request.payload, &self.control))
    }

    /// CC-04 · On cancellation, expiry or lost lease, discard the payload and
    /// deliver the corresponding fault. The original envelope stays attached.
    pub fn finish(self, current: Envelope, result: Result<R, Fault>) -> Result<(), Fault> {
        let envelope = self.envelope();
        let result = envelope
            .validate_against(current)
            .and_then(|_| self.control.checkpoint())
            .and(result);
        self.reply
            .send(Reply { envelope, result })
            .map_err(|_| Fault::Disconnected)
    }
}

impl<R> Pending<R> {
    /// CC-04 · Obtain a cancellation handle for UI, shutdown or timeout handling.
    pub fn control(&self) -> Control {
        self.control.clone()
    }

    /// CC-04 · Poll on the UI thread. Only None means still pending.
    /// A stale project never receives a payload for its predecessor.
    ///
    /// CC-04.03 / CC-38.06 · A completed surface must be released as soon
    /// as its worker generation is rejected, even if the UI keeps the handle.
    /// ```
    /// use creator_ipc::{Envelope, Fault, PROTOCOL_VERSION, Request, WorkerKind, queue};
    /// use std::{sync::Arc, time::{Duration, Instant}};
    /// let lease = Envelope {
    ///     protocol: PROTOCOL_VERSION, worker: WorkerKind::Render, project_id: 1,
    ///     revision: 3, job_id: 8, lease_id: 2, worker_generation: 1,
    /// };
    /// let (inbox, work) = queue::bounded(lease.worker, 1.try_into().unwrap());
    /// let submit = |envelope| inbox.submit(
    ///     Request { envelope, payload: () }, Instant::now() + Duration::from_secs(5),
    /// ).unwrap();
    /// let old = submit(lease);
    /// let frame = Arc::new(vec![0u8; 4]);
    /// work.try_recv().unwrap().finish(lease, Ok(frame.clone())).unwrap();
    /// let next = Envelope { worker_generation: 2, job_id: 9, lease_id: 3, ..lease };
    /// assert_eq!(old.poll(next).unwrap().result, Err(Fault::StaleRequest));
    /// assert_eq!(Arc::strong_count(&frame), 1);
    /// let fresh = submit(next);
    /// work.try_recv().unwrap().finish(next, Ok(frame.clone())).unwrap();
    /// assert!(Arc::ptr_eq(&fresh.poll(next).unwrap().result.unwrap(), &frame));
    /// ```
    pub fn poll(&self, current: Envelope) -> Option<Reply<R>> {
        // CC-38.04–06. Take ownership before the last cancellation and
        // deadline check. No old surface is handed to a newer consumer.
        let reply = self.reply.try_recv();
        let valid = self
            .envelope
            .validate_against(current)
            .and_then(|_| self.control.checkpoint());
        if let Err(fault) = valid {
            self.control.cancel();
            // A producer may have filled the single slot during validation.
            // Drain without waiting for an in-flight worker to acknowledge.
            drop(self.reply.try_recv());
            return Some(Reply {
                envelope: self.envelope,
                result: Err(fault),
            });
        }
        match reply {
            Ok(reply) => Some(reply),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Reply {
                envelope: self.envelope,
                result: Err(Fault::Disconnected),
            }),
        }
    }
}

impl<R> Drop for Pending<R> {
    /// CC-04 · A discarded requester no longer wants any pending work.
    fn drop(&mut self) {
        self.control.cancel();
    }
}
