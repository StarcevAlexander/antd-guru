use std::collections::BTreeMap;

/// The severity of a message or notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeType {
    /// Neutral informational content.
    Info,
    /// Operation succeeded.
    Success,
    /// Something needs attention.
    Warning,
    /// Operation failed.
    Error,
}

/// A queued message entry (the `message` API).
#[derive(Debug, Clone, PartialEq)]
pub struct MessageEntry {
    /// Unique key, auto-assigned when not provided.
    pub key: String,
    /// Which severity icon to render.
    pub notice_type: NoticeType,
    /// The message content.
    pub content: String,
    /// Auto-close delay in seconds.
    pub duration: u64,
}

/// The `message` API: FIFO queue with auto-assigned keys.
#[derive(Debug, Default)]
pub struct MessageQueue {
    entries: Vec<MessageEntry>,
    next_key: u64,
}

impl MessageQueue {
    /// Creates an empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes an info message with the default 3s duration.
    pub fn info(&mut self, content: &str) -> String {
        self.open(NoticeType::Info, content, 3, None)
    }

    /// Pushes a success message.
    pub fn success(&mut self, content: &str) -> String {
        self.open(NoticeType::Success, content, 3, None)
    }

    /// Pushes a warning message.
    pub fn warning(&mut self, content: &str) -> String {
        self.open(NoticeType::Warning, content, 3, None)
    }

    /// Pushes an error message.
    pub fn error(&mut self, content: &str) -> String {
        self.open(NoticeType::Error, content, 3, None)
    }

    fn open(
        &mut self,
        notice_type: NoticeType,
        content: &str,
        duration: u64,
        key: Option<&str>,
    ) -> String {
        let key = key
            .map(str::to_string)
            .unwrap_or_else(|| {
                self.next_key += 1;
                format!("message_{}", self.next_key)
            });
        if let Some(existing) = self.entries.iter_mut().find(|e| e.key == key) {
            existing.notice_type = notice_type;
            existing.content = content.to_string();
            existing.duration = duration;
            return key;
        }
        self.entries.push(MessageEntry {
            key: key.clone(),
            notice_type,
            content: content.to_string(),
            duration,
        });
        key
    }

    /// Removes the entry with `key`, returning whether it existed.
    pub fn close(&mut self, key: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.key != key);
        self.entries.len() != before
    }

    /// Current entries, oldest first.
    pub fn entries(&self) -> &[MessageEntry] {
        &self.entries
    }
}

/// One notification slot (the `notification` API renders stacked notices).
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationEntry {
    /// Unique key, auto-assigned when not provided.
    pub key: String,
    /// Which severity icon to render.
    pub notice_type: NoticeType,
    /// The notification title.
    pub title: String,
    /// The notification body.
    pub description: String,
    /// Auto-close delay in seconds.
    pub duration: u64,
}

/// Where the notification stack is anchored on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    /// Top right (default).
    TopRight,
    /// Top left.
    TopLeft,
    /// Bottom right.
    BottomRight,
    /// Bottom left.
    BottomLeft,
}

impl Placement {
    /// The CSS-compatible placement name.
    pub fn as_str(self) -> &'static str {
        match self {
            Placement::TopRight => "topRight",
            Placement::TopLeft => "topLeft",
            Placement::BottomRight => "bottomRight",
            Placement::BottomLeft => "bottomLeft",
        }
    }
}

/// The `notification` API: a keyed stack per placement with max-count
/// eviction, mirroring antd's behavior.
#[derive(Debug, Default)]
pub struct NotificationQueue {
    entries: BTreeMap<String, NotificationEntry>,
    order: Vec<String>,
    max_count: usize,
    next_key: u64,
    placement: Placement,
}

impl NotificationQueue {
    /// Creates a queue anchored at the default placement with no max count.
    pub fn new() -> Self {
        NotificationQueue {
            entries: BTreeMap::new(),
            order: Vec::new(),
            max_count: usize::MAX,
            next_key: 0,
            placement: Placement::TopRight,
        }
    }

    /// Sets the maximum number of visible notifications; the oldest is
    /// evicted when the limit is exceeded.
    pub fn with_max_count(mut self, max: usize) -> Self {
        self.max_count = max.max(1);
        self
    }

    /// Sets the screen placement of the stack.
    pub fn with_placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// The configured placement.
    pub fn placement(&self) -> Placement {
        self.placement
    }

    fn open(
        &mut self,
        notice_type: NoticeType,
        title: &str,
        description: &str,
        duration: u64,
        key: Option<&str>,
    ) -> String {
        let key = key.map_or_else(
            || {
                self.next_key += 1;
                format!("notification_{}", self.next_key)
            },
            str::to_string,
        );
        if !self.entries.contains_key(&key) {
            self.order.push(key.clone());
        }
        self.entries.insert(
            key.clone(),
            NotificationEntry {
                key: key.clone(),
                notice_type,
                title: title.to_string(),
                description: description.to_string(),
                duration,
            },
        );
        while self.order.len() > self.max_count {
            let evicted = self.order.remove(0);
            self.entries.remove(&evicted);
        }
        key
    }

    /// Opens an informational notification (default 4.5s duration).
    pub fn info(&mut self, title: &str, description: &str) -> String {
        self.open(NoticeType::Info, title, description, 4, None)
    }

    /// Opens a success notification.
    pub fn success(&mut self, title: &str, description: &str) -> String {
        self.open(NoticeType::Success, title, description, 4, None)
    }

    /// Opens a warning notification.
    pub fn warning(&mut self, title: &str, description: &str) -> String {
        self.open(NoticeType::Warning, title, description, 4, None)
    }

    /// Opens an error notification.
    pub fn error(&mut self, title: &str, description: &str) -> String {
        self.open(NoticeType::Error, title, description, 4, None)
    }

    /// Updates (or creates) the notification with `key`.
    pub fn update(&mut self, key: &str, title: &str, description: &str) -> String {
        self.open(NoticeType::Info, title, description, 4, Some(key))
    }

    /// Closes the notification with `key`, returning whether it existed.
    pub fn close(&mut self, key: &str) -> bool {
        let existed = self.entries.remove(key).is_some();
        self.order.retain(|k| k != key);
        existed
    }

    /// Visible entries, oldest first.
    pub fn entries(&self) -> Vec<&NotificationEntry> {
        self.order
            .iter()
            .filter_map(|key| self.entries.get(key))
            .collect()
    }

    /// How many notifications are visible.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no notification is visible.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_keys_are_auto_assigned() {
        let mut queue = MessageQueue::new();
        let first = queue.info("hello");
        let second = queue.success("done");
        assert_ne!(first, second);
        assert_eq!(queue.entries().len(), 2);
        assert_eq!(queue.entries()[0].notice_type, NoticeType::Info);
    }

    #[test]
    fn message_same_key_updates_in_place() {
        let mut queue = MessageQueue::new();
        queue.info("first");
        let key = queue.open(NoticeType::Error, "second", 3, Some("fixed"));
        queue.open(NoticeType::Warning, "rewritten", 3, Some("fixed"));
        assert_eq!(queue.entries().len(), 2);
        assert_eq!(queue.entries()[1].content, "rewritten");
        assert_eq!(queue.entries()[1].notice_type, NoticeType::Warning);
        assert!(queue.close(&key));
        assert!(!queue.close(&key));
    }

    #[test]
    fn notification_evicts_oldest_over_max() {
        let mut queue = NotificationQueue::new().with_max_count(2);
        queue.info("one", "1");
        queue.success("two", "2");
        queue.warning("three", "3");
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.entries()[0].title, "two");
        assert_eq!(queue.entries()[1].title, "three");
    }

    #[test]
    fn notification_update_reuses_key() {
        let mut queue = NotificationQueue::new();
        let key = queue.info("old", "body");
        queue.update(&key, "new", "body2");
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.entries()[0].title, "new");
    }

    #[test]
    fn placement_names_match_antd() {
        assert_eq!(Placement::TopRight.as_str(), "topRight");
        assert_eq!(Placement::BottomLeft.as_str(), "bottomLeft");
        let queue = NotificationQueue::new().with_placement(Placement::BottomRight);
        assert_eq!(queue.placement(), Placement::BottomRight);
    }
}
