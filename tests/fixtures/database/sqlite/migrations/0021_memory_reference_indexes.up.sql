-- Reference/foreign-key supporting indexes for SQLite parity of PostgreSQL
-- migration 0007_memory_reference_indexes.

CREATE INDEX IF NOT EXISTS idx_ai_event_space_id
  ON ai_event (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_record_space_id
  ON ai_record (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_record_supersedes_memory_id
  ON ai_record (supersedes_memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_record_superseded_by_memory_id
  ON ai_record (superseded_by_memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_record_source_memory_id
  ON ai_record_source (memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_record_source_event_id
  ON ai_record_source (event_id);

CREATE INDEX IF NOT EXISTS idx_ai_candidate_space_id
  ON ai_candidate (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_candidate_target_memory_id
  ON ai_candidate (target_memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_habit_space_id
  ON ai_habit (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_habit_promoted_memory_id
  ON ai_habit (promoted_memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_retrieval_hit_retrieval_trace_id
  ON ai_retrieval_hit (retrieval_trace_id);

CREATE INDEX IF NOT EXISTS idx_ai_retrieval_hit_memory_id
  ON ai_retrieval_hit (memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_context_pack_retrieval_trace_id
  ON ai_context_pack (retrieval_trace_id);

CREATE INDEX IF NOT EXISTS idx_ai_learning_job_space_id
  ON ai_learning_job (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_entity_space_id
  ON ai_entity (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_edge_space_id
  ON ai_edge (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_edge_source_entity_id
  ON ai_edge (source_entity_id);

CREATE INDEX IF NOT EXISTS idx_ai_edge_target_entity_id
  ON ai_edge (target_entity_id);

CREATE INDEX IF NOT EXISTS idx_ai_edge_source_memory_id
  ON ai_edge (source_memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_subject_default_space_id
  ON ai_subject (default_space_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_space_id
  ON ai_memory_binding (space_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_source_subject_id
  ON ai_memory_binding (source_subject_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_source_entity_id
  ON ai_memory_binding (source_entity_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_source_memory_id
  ON ai_memory_binding (source_memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_target_subject_id
  ON ai_memory_binding (target_subject_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_target_entity_id
  ON ai_memory_binding (target_entity_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_target_memory_id
  ON ai_memory_binding (target_memory_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_target_space_id
  ON ai_memory_binding (target_space_id);

CREATE INDEX IF NOT EXISTS idx_ai_memory_binding_retrieval_profile_id
  ON ai_memory_binding (retrieval_profile_id);

CREATE INDEX IF NOT EXISTS idx_ai_capability_binding_retrieval_profile_id
  ON ai_capability_binding (retrieval_profile_id);

CREATE INDEX IF NOT EXISTS idx_ai_capability_binding_implementation_profile_id
  ON ai_capability_binding (implementation_profile_id);

CREATE INDEX IF NOT EXISTS idx_ai_policy_assignment_policy_id
  ON ai_policy_assignment (policy_id);

CREATE INDEX IF NOT EXISTS idx_ai_commercial_readiness_snapshot_implementation_profile_id
  ON ai_commercial_readiness_snapshot (implementation_profile_id);

