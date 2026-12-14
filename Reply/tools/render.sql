-- Perfetto v59.1. Use one stock Reply swipe or wheel trace per query.
-- Keep the two application processes separate in case both are alive.
WITH app_threads AS (
  SELECT p.name AS app, t.utid, t.name AS thread_name, t.is_main_thread
  FROM thread t JOIN process p USING (upid)
  WHERE p.name IN ('dev.daybrite.reply', 'com.example.reply')
    AND (t.is_main_thread OR t.name = 'RenderThread')
), events AS (
  SELECT app, s.name, s.ts,
         sum(s.name LIKE '% ACTION_DOWN %') OVER (PARTITION BY t.utid ORDER BY s.ts) AS gesture,
         t.utid
  FROM slice s
  JOIN thread_track tt ON tt.id = s.track_id
  JOIN app_threads t USING (utid)
  WHERE t.is_main_thread AND s.name LIKE 'dispatchInputEvent MotionEvent ACTION_%'
), input_counts AS (
  SELECT app, sum(name LIKE '% ACTION_DOWN %') AS downs,
         sum(name LIKE '% ACTION_SCROLL %') AS wheels
  FROM events GROUP BY app
), moves AS (
  SELECT app, (ts - lag(ts) OVER (PARTITION BY utid, gesture ORDER BY ts)) / 1e6 AS gap
  FROM events WHERE name LIKE '% ACTION_MOVE %'
), move_times AS (
  SELECT app, count(*) AS moves, round(percentile(gap, 50), 2) AS move_gap_p50_ms,
         round(percentile(gap, 95), 2) AS move_gap_p95_ms
  FROM moves GROUP BY app
), work AS (
  SELECT utid, s.ts AS start_ns, s.ts + s.dur AS end_ns
  FROM sched s JOIN app_threads USING (utid)
  WHERE thread_name = 'RenderThread' AND s.dur > 0
), render AS (
  SELECT app, utid, s.name AS stage, s.ts AS lo, s.ts + s.dur AS hi
  FROM slice s
  JOIN thread_track tt ON tt.id = s.track_id
  JOIN app_threads t USING (utid)
  WHERE t.thread_name = 'RenderThread' AND s.dur > 0
), ops AS (
  SELECT app, count(*) FILTER (WHERE stage = 'flush commands') AS flushes,
         count(*) FILTER (WHERE stage = 'FillRectOp') AS rects,
         round(percentile((hi-lo) / 1e6, 95) FILTER (WHERE stage='flush commands'), 2) AS flush_wall_p95_ms
  FROM render GROUP BY app
), stages AS (
  -- Intersect scheduler slices with elapsed drawing stages to exclude descheduled time.
  SELECT app, stage, sum(min(hi, end_ns) - max(lo, start_ns)) / 1e6 AS ms
  FROM render JOIN work USING (utid)
  WHERE stage IN ('prepareTree', 'flush commands', 'eglSwapBuffersWithDamageKHR')
    AND start_ns < hi AND end_ns > lo
  GROUP BY app, stage
)
SELECT app, downs, wheels, moves, move_gap_p50_ms, move_gap_p95_ms, flushes,
       round(1.0 * rects / flushes, 2) AS rects_per_flush,
       round(max(ms) FILTER (WHERE stage='prepareTree') / flushes, 3) AS tree_cpu_ms,
       round(max(ms) FILTER (WHERE stage='flush commands') / flushes, 3) AS flush_cpu_ms,
       round(max(ms) FILTER (WHERE stage='eglSwapBuffersWithDamageKHR') / flushes, 3) AS swap_cpu_ms,
       flush_wall_p95_ms
FROM stages JOIN ops USING (app)
JOIN input_counts USING (app) LEFT JOIN move_times USING (app)
WHERE flushes > 0
GROUP BY app;
