-- Perfetto v59.1, one Reply trace. Count only frames with a matching UI callback,
-- render pass and FrameTimeline pair. A MOVE in the callback is an input proxy.
WITH chunks AS MATERIALIZED (
  SELECT s.id, s.ts, s.dur, s.name, t.utid, t.upid
  FROM slice s JOIN thread_track tt ON tt.id = s.track_id
  JOIN thread t USING (utid) JOIN process p USING (upid)
  WHERE p.name IN ('dev.daybrite.reply', 'com.example.reply')
    AND (t.name = 'RenderThread' OR t.is_main_thread) AND s.dur > 0
), gestures AS (
  SELECT upid, min(ts) AS start_ns FROM chunks
  WHERE name GLOB 'dispatchInputEvent MotionEvent ACTION_DOWN *' GROUP BY upid
), frames AS (
  SELECT f.utid, f.upid, f.ts, cast(substr(f.name, length('Choreographer#doFrame ') + 1) AS int) AS token,
         EXISTS (
           SELECT 1 FROM chunks m WHERE m.utid = f.utid
             AND m.name GLOB 'dispatchInputEvent MotionEvent ACTION_MOVE *'
             AND m.ts >= f.ts AND m.ts < f.ts + f.dur
         ) AS has_move
  FROM chunks f JOIN gestures USING (upid)
  WHERE f.name GLOB 'Choreographer#doFrame [0-9]*' AND f.ts >= start_ns
), draws AS (
  SELECT upid, cast(substr(name, length('DrawFrames ') + 1) AS int) AS token, id
  FROM chunks WHERE name GLOB 'DrawFrames [0-9]*'
), finished AS (
  SELECT upid, surface_frame_token AS token, jank_type LIKE '%App Deadline Missed%' AS missed
  FROM actual_frame_timeline_slice WHERE dur > 0
), deadlines AS (
  SELECT upid, surface_frame_token AS token, ts AS expected_ns, dur AS budget_ns
  FROM expected_frame_timeline_slice WHERE dur > 0
), costs AS (
  SELECT d.id, sum(s.dur) / 1e6 AS flush_ms
  FROM draws d JOIN descendant_slice(d.id) s
  WHERE s.name = 'flush commands' AND s.dur > 0 GROUP BY d.id
), starts AS (
  SELECT utid, upid, token, has_move, missed, expected_ns, budget_ns, ts, flush_ms
  FROM frames JOIN draws USING (upid, token)
  JOIN finished USING (upid, token) JOIN deadlines USING (upid, token)
  LEFT JOIN costs USING (id)
)
SELECT has_move, count(*) AS frames, sum(missed) AS app_misses,
       sum(missed AND ts >= expected_ns + budget_ns) AS missed_started_past_deadline,
       sum(missed AND ts >= expected_ns + 0.75 * budget_ns) AS missed_started_last_quarter_or_later,
       round(percentile((ts - expected_ns) / 1e6, 50), 2) AS start_delay_p50_ms,
       round(percentile((ts - expected_ns) / 1e6, 95), 2) AS start_delay_p95_ms,
       count(flush_ms) AS frames_with_flush,
       round(percentile(flush_ms, 50), 2) AS flush_wall_p50_ms,
       round(percentile(flush_ms, 95), 2) AS flush_wall_p95_ms
FROM starts GROUP BY has_move;
