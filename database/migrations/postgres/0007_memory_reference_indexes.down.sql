-- sdkwork:migration
-- id: 0007_memory_reference_indexes
-- engine: postgres
-- module: memory
-- purpose: Revert the reference/tenant supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_ai_event_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_record_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_record_supersedes_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_record_superseded_by_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_record_source_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_record_source_event_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_candidate_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_candidate_target_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_habit_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_habit_promoted_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_retrieval_hit_retrieval_trace_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_retrieval_hit_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_context_pack_retrieval_trace_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_learning_job_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_entity_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_edge_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_edge_source_entity_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_edge_target_entity_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_edge_source_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_subject_default_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_source_subject_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_source_entity_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_source_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_target_subject_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_target_entity_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_target_memory_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_target_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_memory_binding_retrieval_profile_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_capability_binding_retrieval_profile_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_capability_binding_implementation_profile_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_policy_assignment_policy_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_commercial_readiness_snapshot_implementation_profile_id;
