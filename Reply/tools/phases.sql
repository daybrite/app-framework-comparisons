-- Perfetto v59.1. Count app frames by start time for the four isolated
-- flings in one trial. Include 1.4 s after release or until the next touch.
WITH events AS (
  SELECT t.upid, s.ts, s.name
  FROM slice s JOIN thread_track tt ON tt.id = s.track_id
  JOIN thread t USING (utid) JOIN process p USING (upid)
  WHERE p.name IN ('com.example.reply', 'dev.daybrite.reply') AND t.is_main_thread
    AND s.name GLOB 'dispatchInputEvent MotionEvent ACTION_*'
), ups AS (
  SELECT e.upid, e.ts AS release,
         (SELECT max(ts) FROM events d WHERE d.upid = e.upid
            AND d.ts <= e.ts AND d.name LIKE '% ACTION_DOWN %') AS down,
         (SELECT min(ts) FROM events d WHERE d.upid = e.upid
            AND d.ts > e.ts AND d.name LIKE '% ACTION_DOWN %') AS next_touch
  FROM events e WHERE e.name LIKE '% ACTION_UP %'
), app AS (
  SELECT CASE WHEN a.ts < u.release THEN '1_touch'
              WHEN a.ts < u.release + 500000000 THEN '2_fast'
              WHEN a.ts < u.release + 1000000000 THEN '3_slow'
              ELSE '4_end' END AS stage,
         a.jank_type LIKE '%App Deadline Missed%' AS miss, a.ts, u.release
  FROM actual_frame_timeline_slice a JOIN ups u USING (upid)
  WHERE a.ts >= u.down AND a.ts < u.release + 1400000000
    AND (u.next_touch IS NULL OR a.ts < u.next_touch) AND a.dur > 0
)
SELECT stage, count(*) AS frames, sum(miss) AS missed,
       round(max((ts - release) / 1e6), 1) AS end_ms
FROM app GROUP BY stage ORDER BY stage;
