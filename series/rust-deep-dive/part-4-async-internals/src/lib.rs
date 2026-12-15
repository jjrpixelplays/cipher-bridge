//! A tiny async runtime using only the standard library, to show what
//! Tokio does under the hood: tasks, wakers, a run queue and a timer.
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

/// A spawned future plus a way to put itself back on the run queue.
struct Task {
    future: Mutex<Option<BoxFuture>>,
    queue: Sender<Arc<Task>>,
}

impl Wake for Task {
    /// Waking a task = sending it back to the executor's queue.
    fn wake(self: Arc<Self>) {
        let _ = self.queue.clone().send(self);
    }
}

pub struct Executor {
    queue: Sender<Arc<Task>>,
    ready: Receiver<Arc<Task>>,
}

impl Default for Executor {
    fn default() -> Self {
        let (queue, ready) = mpsc::channel();
        Executor { queue, ready }
    }
}

impl Executor {
    pub fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let task = Arc::new(Task {
            future: Mutex::new(Some(Box::pin(fut))),
            queue: self.queue.clone(),
        });
        self.queue.send(task).expect("executor is running");
    }

    /// Poll ready tasks until none are left. The loop ends when every
    /// Task (and so every Sender) is gone: all futures have finished.
    pub fn run(self) {
        drop(self.queue);
        while let Ok(task) = self.ready.recv() {
            let mut slot = task.future.lock().unwrap();
            if let Some(mut fut) = slot.take() {
                let waker = Waker::from(Arc::clone(&task));
                let mut cx = Context::from_waker(&waker);
                if fut.as_mut().poll(&mut cx).is_pending() {
                    *slot = Some(fut); // not done: wait for a wake
                }
            }
        }
    }
}

/// Run one future to completion on the current thread.
pub fn block_on<F: Future>(fut: F) -> F::Output {
    struct Unpark(Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let mut fut = pin!(fut); // pinned on the stack: it can't move now
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(), // sleep until woken
        }
    }
}

/// Give other tasks a turn: Pending once, after waking ourselves.
pub fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    std::future::poll_fn(move |cx| {
        if yielded {
            return Poll::Ready(());
        }
        yielded = true;
        cx.waker().wake_by_ref(); // "poll me again soon"
        Poll::Pending
    })
}

/// A timer future. Real runtimes use one timer wheel + epoll/kqueue;
/// we use one thread per timer to keep it short.
pub struct Sleep {
    state: Arc<Mutex<(bool, Option<Waker>)>>, // (done, waker)
}

pub fn sleep(d: Duration) -> Sleep {
    let state = Arc::new(Mutex::new((false, None::<Waker>)));
    let s = Arc::clone(&state);
    thread::spawn(move || {
        thread::sleep(d);
        let mut st = s.lock().unwrap();
        st.0 = true;
        if let Some(w) = st.1.take() {
            w.wake(); // tell the executor this task can progress
        }
    });
    Sleep { state }
}

impl Future for Sleep {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut st = self.state.lock().unwrap();
        if st.0 {
            Poll::Ready(())
        } else {
            st.1 = Some(cx.waker().clone()); // store the LATEST waker
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn tasks_interleave_at_await_points() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let ex = Executor::default();
        for name in ["A", "B"] {
            let log = Arc::clone(&log);
            ex.spawn(async move {
                for i in 1..=2 {
                    log.lock().unwrap().push(format!("{name}{i}"));
                    yield_now().await;
                }
            });
        }
        ex.run();
        assert_eq!(*log.lock().unwrap(), ["A1", "B1", "A2", "B2"]);
    }

    #[test]
    fn timers_run_concurrently() {
        let ex = Executor::default();
        let start = Instant::now();
        for _ in 0..5 {
            ex.spawn(async { sleep(Duration::from_millis(100)).await });
        }
        ex.run();
        // five 100 ms sleeps, overlapped: well under 500 ms
        assert!(start.elapsed() < Duration::from_millis(300));
    }

    #[test]
    fn block_on_returns_the_value() {
        let v = block_on(async {
            sleep(Duration::from_millis(10)).await;
            6 * 7
        });
        assert_eq!(v, 42);
    }
}
