-- Presence is independent of turn state. Only opted-in workspaces have rows.
CREATE TABLE wake_settings (
    project_id INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    after_id   INTEGER NOT NULL, -- never wake for a pre-enable backlog
    max_turns  INTEGER NOT NULL CHECK (max_turns BETWEEN 1 AND 100)
) STRICT;

CREATE TABLE wake_sessions (
    agent_id        INTEGER PRIMARY KEY REFERENCES agents(id) ON DELETE CASCADE,
    project_id      INTEGER NOT NULL REFERENCES wake_settings(project_id) ON DELETE CASCADE,
    idle_since      INTEGER,
    watcher_pid     INTEGER,
    watcher_started INTEGER,
    through_id      INTEGER NOT NULL DEFAULT 0,
    attempts        INTEGER NOT NULL DEFAULT 0,
    last_attempt    INTEGER,
    outcome         TEXT
) STRICT;
