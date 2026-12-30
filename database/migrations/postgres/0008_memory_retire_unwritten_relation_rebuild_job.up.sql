-- sdkwork:migration
-- id: 0008_memory_retire_unwritten_relation_rebuild_job
-- engine: postgres
-- module: sdkwork-memory
-- purpose: Retire ai_relation_rebuild_job. No runtime reader or writer
--   enqueued or consumed relation rebuild jobs; projection rebuilds run
--   synchronously through the existing learning-job and implementation
--   migration paths.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS ai_relation_rebuild_job;

COMMIT;
