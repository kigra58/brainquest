-- Friends, their requests, private messages, notifications and the call history.
CREATE TABLE friend_requests (
    from_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    to_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (from_id, to_id)
);
CREATE INDEX idx_friend_requests_to ON friend_requests(to_id);

-- One row in each direction, so a friend list is a single lookup.
CREATE TABLE friendships (
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    friend_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (user_id, friend_id)
);

CREATE TABLE direct_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    from_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    to_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    body TEXT NOT NULL CHECK (length(body) BETWEEN 1 AND 500),
    created_at TEXT NOT NULL,
    read_at TEXT
);
CREATE INDEX idx_direct_messages_pair ON direct_messages(from_id, to_id, id);
CREATE INDEX idx_direct_messages_unread ON direct_messages(to_id, read_at);

CREATE TABLE notifications (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    actor_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN ('friend', 'game', 'chat', 'call')),
    kind TEXT NOT NULL,
    body TEXT NOT NULL,
    ref TEXT NOT NULL DEFAULT '',
    is_read INTEGER NOT NULL DEFAULT 0 CHECK (is_read IN (0, 1)),
    created_at TEXT NOT NULL
);
CREATE INDEX idx_notifications_user ON notifications(user_id, category, id);

CREATE TABLE calls (
    id TEXT PRIMARY KEY,
    caller_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    callee_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('voice', 'video')),
    status TEXT NOT NULL CHECK (status IN ('ringing', 'answered', 'ended', 'declined', 'missed')),
    created_at TEXT NOT NULL,
    answered_at TEXT,
    ended_at TEXT
);
CREATE INDEX idx_calls_caller ON calls(caller_id, created_at);
CREATE INDEX idx_calls_callee ON calls(callee_id, created_at);
