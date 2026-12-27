-- Leaderboards are computed from the xp_events ledger; this view serves the all-time board.
CREATE VIEW leaderboard_all_time AS
SELECT u.id AS user_id, u.username, s.total_xp
FROM users u JOIN user_stats s ON s.user_id = u.id
WHERE u.is_active = 1;
CREATE INDEX idx_user_stats_xp ON user_stats(total_xp DESC);
