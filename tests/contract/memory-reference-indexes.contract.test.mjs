#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(path.join(ROOT, 'database/ddl/baseline/postgres/0001_memory_baseline.sql'), 'utf8');
const up = readFileSync(path.join(ROOT, 'database/migrations/postgres/0007_memory_reference_indexes.up.sql'), 'utf8');
const down = readFileSync(path.join(ROOT, 'database/migrations/postgres/0007_memory_reference_indexes.down.sql'), 'utf8');
const expected = ["idx_ai_event_space_id","idx_ai_record_space_id","idx_ai_record_supersedes_memory_id","idx_ai_record_superseded_by_memory_id","idx_ai_record_source_memory_id","idx_ai_record_source_event_id","idx_ai_candidate_space_id","idx_ai_candidate_target_memory_id","idx_ai_habit_space_id","idx_ai_habit_promoted_memory_id","idx_ai_retrieval_hit_retrieval_trace_id","idx_ai_retrieval_hit_memory_id","idx_ai_context_pack_retrieval_trace_id","idx_ai_learning_job_space_id","idx_ai_entity_space_id","idx_ai_edge_space_id","idx_ai_edge_source_entity_id","idx_ai_edge_target_entity_id","idx_ai_edge_source_memory_id","idx_ai_subject_default_space_id","idx_ai_memory_binding_space_id","idx_ai_memory_binding_source_subject_id","idx_ai_memory_binding_source_entity_id","idx_ai_memory_binding_source_memory_id","idx_ai_memory_binding_target_subject_id","idx_ai_memory_binding_target_entity_id","idx_ai_memory_binding_target_memory_id","idx_ai_memory_binding_target_space_id","idx_ai_memory_binding_retrieval_profile_id","idx_ai_capability_binding_retrieval_profile_id","idx_ai_capability_binding_implementation_profile_id","idx_ai_policy_assignment_policy_id","idx_ai_commercial_readiness_snapshot_implementation_profile_id"];
for (const name of expected) {
  assert.ok(name.length <= 63, `index name too long: ${name}`);
  assert.ok(baseline.includes(`CREATE INDEX IF NOT EXISTS ${name}`), `baseline missing ${name}`);
  assert.ok(up.includes(`CREATE INDEX CONCURRENTLY IF NOT EXISTS ${name}`), `up missing ${name}`);
  assert.ok(down.includes(`DROP INDEX CONCURRENTLY IF EXISTS ${name}`), `down missing ${name}`);
}
process.stdout.write('memory-reference-indexes.contract.test.mjs passed (' + expected.length + ' indexes)\n');
