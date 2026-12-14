-- Perfetto v59.1. One trace per trial, taken with the fling driver.
-- Use a fixed wall-clock window after touch release. Collapse frames that
-- share one SurfaceFlinger display frame so each display update counts once.
WITH releases AS (
  SELECT t.upid, s.ts AS lift, row_number() OVER (ORDER BY s.ts) AS gesture
  FROM slice s JOIN thread_track tt ON tt.id = s.track_id
  JOIN thread t USING (utid) JOIN process p USING (upid)
  WHERE p.name IN ('com.example.reply', 'dev.daybrite.reply') AND t.is_main_thread
    AND s.name GLOB 'dispatchInputEvent MotionEvent ACTION_UP *'
), stages AS (
  SELECT r.gesture, s.name, s.dur / 1e6 AS ms
  FROM slice s JOIN thread_track tt ON tt.id = s.track_id
  JOIN thread t USING (utid) JOIN releases r USING (upid)
  WHERE (t.is_main_thread OR t.name = 'RenderThread') AND s.dur > 0
    AND s.ts >= r.lift AND s.ts < r.lift + 500000000
    AND s.name IN ('Record View#draw()', 'postAndWait', 'dequeueBuffer', 'flush commands')
), costs AS (
  SELECT gesture,
         round(percentile(ms, 95) FILTER (WHERE name = 'Record View#draw()'), 2) AS p95_record_ms,
         round(percentile(ms, 95) FILTER (WHERE name = 'postAndWait'), 2) AS p95_wait_ms,
         round(percentile(ms, 95) FILTER (WHERE name = 'dequeueBuffer'), 2) AS p95_dequeue_ms,
         round(percentile(ms, 95) FILTER (WHERE name = 'flush commands'), 2) AS p95_flush_ms
  FROM stages GROUP BY gesture
), displays AS (
  SELECT display_frame_token, ts + dur AS shown
  FROM actual_frame_timeline_slice WHERE surface_frame_token IS NULL AND dur > 0
), frames AS (
  SELECT r.gesture, a.surface_frame_token, a.ts, a.dur, a.jank_type,
         a.display_frame_token, d.shown, r.lift
  FROM actual_frame_timeline_slice a JOIN releases r USING (upid)
  LEFT JOIN displays d USING (display_frame_token)
  WHERE a.ts >= r.lift AND a.ts < r.lift + 500000000 AND a.dur > 0
), display_updates AS (
  SELECT DISTINCT gesture, shown FROM frames WHERE shown IS NOT NULL
), gaps AS (
  SELECT gesture, (shown - lag(shown) OVER (PARTITION BY gesture ORDER BY shown)) / 1e6 AS gap
  FROM display_updates
), cadence AS (
  SELECT gesture, count(*) AS updates, sum(gap > 25) AS gaps_over_25ms,
         round(percentile(gap, 50), 2) AS median_gap_ms,
         round(percentile(gap, 95), 2) AS p95_gap_ms, round(max(gap), 2) AS max_gap_ms
  FROM gaps GROUP BY gesture
)
SELECT gesture, count(*) AS frames, sum(jank_type LIKE '%App Deadline Missed%') AS app_misses,
       round(percentile(dur / 1e6, 95), 2) AS p95_app_ms,
       updates, gaps_over_25ms, median_gap_ms, p95_gap_ms, max_gap_ms,
       p95_record_ms, p95_wait_ms, p95_dequeue_ms, p95_flush_ms
FROM frames LEFT JOIN cadence USING (gesture) LEFT JOIN costs USING (gesture)
GROUP BY gesture ORDER BY gesture;
