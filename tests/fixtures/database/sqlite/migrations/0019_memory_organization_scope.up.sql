-- Organization scope lane for every memory business table (SQLite parity
-- of PostgreSQL migration 0006_memory_organization_scope): TENANT logins
-- bind sentinel 0, ORGANIZATION logins bind the verified organization id.
ALTER TABLE ai_event ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_record ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_record_source ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_candidate ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_habit ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_retrieval_trace ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_retrieval_hit ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_context_pack ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_index ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_retrieval_profile ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_implementation_profile ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_provider_binding ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_eval_run ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_audit_log ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_outbox_event ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_tenant_preference ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_learning_job ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_entity ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_edge ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_policy ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_memory_binding ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_capability_binding ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_policy_assignment ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_relation_rebuild_job ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_commercial_readiness_snapshot ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_feedback ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;
ALTER TABLE ai_usage_daily ADD COLUMN organization_id INTEGER NOT NULL DEFAULT 0;

-- Backfill existing rows from their owning space lane (tenant sentinel stays 0).
UPDATE ai_event SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_event.space_id AND s.tenant_id = ai_event.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_event.space_id AND s.tenant_id = ai_event.tenant_id AND s.organization_id <> 0);
UPDATE ai_record SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_record.space_id AND s.tenant_id = ai_record.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_record.space_id AND s.tenant_id = ai_record.tenant_id AND s.organization_id <> 0);
UPDATE ai_candidate SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_candidate.space_id AND s.tenant_id = ai_candidate.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_candidate.space_id AND s.tenant_id = ai_candidate.tenant_id AND s.organization_id <> 0);
UPDATE ai_habit SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_habit.space_id AND s.tenant_id = ai_habit.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_habit.space_id AND s.tenant_id = ai_habit.tenant_id AND s.organization_id <> 0);
UPDATE ai_retrieval_trace SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_retrieval_trace.space_id AND s.tenant_id = ai_retrieval_trace.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_retrieval_trace.space_id AND s.tenant_id = ai_retrieval_trace.tenant_id AND s.organization_id <> 0);
UPDATE ai_index SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_index.space_id AND s.tenant_id = ai_index.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_index.space_id AND s.tenant_id = ai_index.tenant_id AND s.organization_id <> 0);
UPDATE ai_retrieval_profile SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_retrieval_profile.space_id AND s.tenant_id = ai_retrieval_profile.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_retrieval_profile.space_id AND s.tenant_id = ai_retrieval_profile.tenant_id AND s.organization_id <> 0);
UPDATE ai_learning_job SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_learning_job.space_id AND s.tenant_id = ai_learning_job.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_learning_job.space_id AND s.tenant_id = ai_learning_job.tenant_id AND s.organization_id <> 0);
UPDATE ai_entity SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_entity.space_id AND s.tenant_id = ai_entity.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_entity.space_id AND s.tenant_id = ai_entity.tenant_id AND s.organization_id <> 0);
UPDATE ai_edge SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_edge.space_id AND s.tenant_id = ai_edge.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_edge.space_id AND s.tenant_id = ai_edge.tenant_id AND s.organization_id <> 0);
UPDATE ai_memory_binding SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_memory_binding.space_id AND s.tenant_id = ai_memory_binding.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_memory_binding.space_id AND s.tenant_id = ai_memory_binding.tenant_id AND s.organization_id <> 0);
UPDATE ai_feedback SET organization_id = COALESCE((SELECT s.organization_id FROM ai_space s WHERE s.id = ai_feedback.space_id AND s.tenant_id = ai_feedback.tenant_id), 0) WHERE organization_id = 0 AND EXISTS (SELECT 1 FROM ai_space s WHERE s.id = ai_feedback.space_id AND s.tenant_id = ai_feedback.tenant_id AND s.organization_id <> 0);
UPDATE ai_record_source SET organization_id = COALESCE((SELECT r.organization_id FROM ai_record r WHERE r.id = ai_record_source.memory_id AND r.tenant_id = ai_record_source.tenant_id), 0) WHERE organization_id = 0;
UPDATE ai_context_pack SET organization_id = COALESCE((SELECT t.organization_id FROM ai_retrieval_trace t WHERE t.id = ai_context_pack.retrieval_trace_id AND t.tenant_id = ai_context_pack.tenant_id), 0) WHERE organization_id = 0;
UPDATE ai_retrieval_hit SET organization_id = COALESCE((SELECT r.organization_id FROM ai_record r WHERE r.id = ai_retrieval_hit.memory_id AND r.tenant_id = ai_retrieval_hit.tenant_id), (SELECT t.organization_id FROM ai_retrieval_trace t WHERE t.id = ai_retrieval_hit.retrieval_trace_id AND t.tenant_id = ai_retrieval_hit.tenant_id), 0) WHERE organization_id = 0;

-- Preferences are an organization-lane resource too.
DROP INDEX IF EXISTS uk_ai_tenant_preference_scope;
CREATE UNIQUE INDEX IF NOT EXISTS uk_ai_tenant_preference_scope
  ON ai_tenant_preference (tenant_id, organization_id, user_id, preference_key);

-- Usage facts are aggregated per organization lane too.
DROP INDEX IF EXISTS uk_ai_usage_daily_day_metric;
CREATE UNIQUE INDEX IF NOT EXISTS uk_ai_usage_daily_day_metric
  ON ai_usage_daily (tenant_id, organization_id, day, metric);
