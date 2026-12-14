-- Report both elapsed trace slices and scheduled CPU time. Slices can nest.
WITH app_threads AS (
  SELECT utid, is_main_thread AS ui, t.name AS thread
  FROM thread t JOIN process p USING (upid)
  WHERE p.name IN ('com.example.reply', 'dev.daybrite.reply')
    AND (is_main_thread OR t.name = 'RenderThread')
), cpu AS (
  SELECT sum(CASE WHEN ui THEN s.dur END) / 1e6 AS main_ms,
         sum(CASE WHEN NOT ui THEN s.dur END) / 1e6 AS render_ms
    FROM sched s JOIN app_threads USING (utid)
   WHERE s.dur > 0
), events AS (
  SELECT s.name AS name, s.dur / 1e6 AS ms
    FROM slice s JOIN thread_track tt ON s.track_id = tt.id
    JOIN app_threads USING (utid)
   WHERE s.dur > 0
)
SELECT round(main_ms, 1) AS main_cpu_ms, round(render_ms, 1) AS render_cpu_ms,
       count(*) FILTER (WHERE name GLOB 'DrawFrame*') AS draws,
       round(percentile(ms, 95) FILTER (WHERE name GLOB 'Choreographer#doFrame*'), 2) AS do_frame_p95,
       round(percentile(ms, 95) FILTER (WHERE name = 'postAndWait'), 2) AS wait_p95,
       round(percentile(ms, 95) FILTER (WHERE name = 'Record View#draw()'), 2) AS record_p95,
       round(percentile(ms, 95) FILTER (WHERE name = 'animation'), 2) AS anim_p95,
       round(percentile(ms, 95) FILTER (WHERE name = 'dequeueBuffer'), 2) AS dequeue_p95,
       round(percentile(ms, 95) FILTER (WHERE name = 'flush commands'), 2) AS flush_p95,
       round(max(ms) FILTER (WHERE name GLOB 'DrawFrame*'), 2) AS draw_max
FROM events CROSS JOIN cpu;
