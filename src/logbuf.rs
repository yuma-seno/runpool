//! In-memory tail of the process's own log, served by the API's `logs` endpoint.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;
use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::layer::Context;
use tracing_subscriber::Layer;

const CAPACITY: usize = 2000;

pub struct LogBuffer {
    lines: Mutex<VecDeque<String>>,
    tx: broadcast::Sender<String>,
}

impl LogBuffer {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            lines: Mutex::new(VecDeque::new()),
            tx: broadcast::channel(256).0,
        })
    }

    pub fn push(&self, line: String) {
        let mut g = self.lines.lock().unwrap();
        if g.len() == CAPACITY {
            g.pop_front();
        }
        g.push_back(line.clone());
        // Sent under the lock so `tail_and_subscribe` cannot miss or repeat a line.
        let _ = self.tx.send(line);
    }

    pub fn tail(&self, n: usize) -> Vec<String> {
        let g = self.lines.lock().unwrap();
        g.iter().skip(g.len().saturating_sub(n)).cloned().collect()
    }

    /// The last `n` lines plus a receiver for everything logged after them.
    pub fn tail_and_subscribe(&self, n: usize) -> (Vec<String>, broadcast::Receiver<String>) {
        let g = self.lines.lock().unwrap();
        let rx = self.tx.subscribe();
        let tail = g.iter().skip(g.len().saturating_sub(n)).cloned().collect();
        (tail, rx)
    }
}

/// Tracing layer feeding a [`LogBuffer`].
pub struct LogLayer(pub Arc<LogBuffer>);

struct Fields(String);

impl Visit for Fields {
    fn record_debug(&mut self, f: &Field, v: &dyn std::fmt::Debug) {
        if f.name() == "message" {
            let _ = write!(self.0, "{v:?}");
        } else {
            let _ = write!(self.0, " {}={v:?}", f.name());
        }
    }
}

impl<S: Subscriber> Layer<S> for LogLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let mut f = Fields(String::new());
        event.record(&mut f);
        let ts = crate::state::now_secs();
        self.0
            .push(format!("{ts} {:<5} {}", event.metadata().level(), f.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_subscriber::layer::SubscriberExt;

    #[test]
    fn keeps_only_the_newest_lines() {
        let b = LogBuffer::new();
        for i in 0..CAPACITY + 5 {
            b.push(format!("l{i}"));
        }
        let t = b.tail(3);
        assert_eq!(t, vec!["l2002", "l2003", "l2004"]);
        assert_eq!(b.tail(usize::MAX).len(), CAPACITY);
    }

    #[test]
    fn layer_captures_events_with_fields() {
        let b = LogBuffer::new();
        let sub = tracing_subscriber::registry().with(LogLayer(b.clone()));
        tracing::subscriber::with_default(sub, || {
            tracing::warn!(slot = 3, "slot failed");
        });
        let line = &b.tail(1)[0];
        assert!(line.contains("WARN"), "{line}");
        assert!(line.contains("slot failed slot=3"), "{line}");
    }
}
