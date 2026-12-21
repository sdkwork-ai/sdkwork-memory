//! TENANT (organization scope 0) vs ORGANIZATION (positive scope) regression
//! for the memory backend read/audit/job paths. Every assertion drives the
//! real SQLite store through the same predicates the backend-admin service
//! uses; the tenant boundary is always bound together with the resolved
//! organization lane.

use sdkwork_memory_plugin_native_sql::{
    InsertEdgeCommand, InsertEntityCommand, InsertLearningJobCommand,
    InsertPolicyAssignmentCommand, InsertPolicyCommand, InsertSubjectCommand,
    NativeSqlAppendOutboxEventCommand, NativeSqlCreateSpaceCommand, NativeSqlMemoryStore,
    SENSITIVITY_READ_OWNER,
};
use sdkwork_memory_spi::{
    AppendMemoryRetrievalTraceCommand, CreateCanonicalMemoryCommand, CreateMemoryCandidateCommand,
    MemoryCandidateStorePort, MemoryGovernanceAccessPort, MemoryMutationJournal,
    MemoryOutboxStorePort, MemoryRecordStorePort, MemoryScopeContext,
    ResolveMemorySpaceGovernanceQuery, RetrieveMemoryOutboxQuery,
};

const TENANT: i64 = 100_001;
const TENANT_SPACE: i64 = 10;
const ORG_A_SPACE: i64 = 20;
const ORG_B_SPACE: i64 = 30;

fn scope(tenant_id: i64, space_id: i64, organization_id: i64) -> MemoryScopeContext {
    MemoryScopeContext {
        tenant_id,
        space_id,
        organization_id: Some(organization_id),
        user_id: None,
    }
}

fn journal(memory_id: &str, suffix: &str) -> MemoryMutationJournal {
    MemoryMutationJournal {
        outbox_id: format!("outbox-{suffix}"),
        aggregate_type: "memory_record".to_string(),
        aggregate_id: memory_id.to_string(),
        event_type: format!("memory.record.{suffix}"),
        event_version: "1.0".to_string(),
        payload_json: format!(r#"{{"memoryId":"{memory_id}"}}"#),
        audit_id: format!("audit-{suffix}"),
        audit_action: format!("memory.record.{suffix}"),
        audit_resource_type: "memory_record".to_string(),
        audit_resource_id: memory_id.to_string(),
        audit_result: "accepted".to_string(),
    }
}

async fn seed_space(store: &NativeSqlMemoryStore, space_id: i64, organization_id: i64) {
    store
        .create_space_record(
            TENANT,
            space_id,
            &NativeSqlCreateSpaceCommand {
                organization_id: Some(organization_id),
                owner_subject_type: "organization".to_string(),
                owner_subject_id: format!("org-{organization_id}"),
                space_type: "team".to_string(),
                display_name: format!("Space {space_id}"),
                default_scope: "organization".to_string(),
            },
        )
        .await
        .expect("seed scoped space");
}

async fn seed_record(store: &NativeSqlMemoryStore, scope: &MemoryScopeContext, memory_id: &str) {
    MemoryRecordStorePort::create_canonical_atomic(
        store,
        CreateCanonicalMemoryCommand {
            scope: scope.clone(),
            memory_id: memory_id.to_string(),
            scope_label: "organization".to_string(),
            memory_type: "semantic".to_string(),
            subject: Some("deploy".to_string()),
            predicate: Some("prefers".to_string()),
            object_text: format!("text-{memory_id}"),
            canonical_text: format!("text-{memory_id}"),
            sensitivity_level: "internal".to_string(),
            journal: journal(memory_id, memory_id),
            expires_at: None,
            metadata_json: None,
        },
    )
    .await
    .expect("seed canonical record");
}

#[tokio::test]
async fn spaces_are_listed_and_retrieved_only_in_their_resolved_organization_lane() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");
    seed_space(&store, TENANT_SPACE, 0).await;
    seed_space(&store, ORG_A_SPACE, 200_001).await;
    seed_space(&store, ORG_B_SPACE, 200_002).await;

    let tenant_lane = store
        .list_spaces_for_tenant(TENANT, 50, 0, None, 0)
        .await
        .expect("tenant lane list");
    assert_eq!(
        tenant_lane.iter().map(|row| row.space_id).collect::<Vec<_>>(),
        vec![TENANT_SPACE]
    );
    let org_a_lane = store
        .list_spaces_for_tenant(TENANT, 50, 0, None, 200_001)
        .await
        .expect("org A lane list");
    assert_eq!(
        org_a_lane.iter().map(|row| row.space_id).collect::<Vec<_>>(),
        vec![ORG_A_SPACE]
    );

    assert!(store
        .retrieve_space_for_tenant(TENANT, 200_001, TENANT_SPACE)
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_space_for_tenant(TENANT, 200_001, ORG_B_SPACE)
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_space_for_tenant(TENANT, 200_001, ORG_A_SPACE)
        .await
        .unwrap()
        .is_some());

    // Cursor resolution is bound to the same lane.
    let org_a_cursor = store
        .resolve_space_internal_id_by_uuid(TENANT, 200_001, "space-20")
        .await
        .unwrap();
    assert_eq!(org_a_cursor, Some(ORG_A_SPACE));
    assert!(store
        .resolve_space_internal_id_by_uuid(TENANT, 200_002, "space-20")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn record_lists_and_details_never_cross_the_resolved_organization_lane() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");
    seed_space(&store, TENANT_SPACE, 0).await;
    seed_space(&store, ORG_A_SPACE, 200_001).await;
    seed_space(&store, ORG_B_SPACE, 200_002).await;
    let tenant_scope = scope(TENANT, TENANT_SPACE, 0);
    let org_a_scope = scope(TENANT, ORG_A_SPACE, 200_001);
    let org_b_scope = scope(TENANT, ORG_B_SPACE, 200_002);
    seed_record(&store, &tenant_scope, "rec-tenant").await;
    seed_record(&store, &org_a_scope, "rec-org-a").await;
    seed_record(&store, &org_b_scope, "rec-org-b").await;

    let tenant_rows = store
        .list_record_details_for_tenant(TENANT, 0, None, 50, None, 2, true)
        .await
        .expect("tenant records");
    assert_eq!(
        tenant_rows.iter().map(|row| row.memory_id.as_str()).collect::<Vec<_>>(),
        vec!["rec-tenant"]
    );
    let org_a_rows = store
        .list_record_details_for_tenant(TENANT, 200_001, None, 50, None, 2, true)
        .await
        .expect("org A records");
    assert_eq!(
        org_a_rows.iter().map(|row| row.memory_id.as_str()).collect::<Vec<_>>(),
        vec!["rec-org-a"]
    );
    let org_b_rows = store
        .list_record_details_for_tenant(TENANT, 200_002, None, 50, None, 2, true)
        .await
        .expect("org B records");
    assert_eq!(
        org_b_rows.iter().map(|row| row.memory_id.as_str()).collect::<Vec<_>>(),
        vec!["rec-org-b"]
    );

    assert!(store
        .retrieve_record_detail_for_tenant(TENANT, 200_001, "rec-org-b")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_record_detail_for_tenant(TENANT, 0, "rec-org-a")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_record_detail_for_tenant(TENANT, 200_001, "rec-org-a")
        .await
        .unwrap()
        .is_some());

    // Space-scoped reads also bind the organization of the scope.
    let mismatched = scope(TENANT, ORG_A_SPACE, 200_002);
    assert!(store
        .list_record_details(&mismatched, None, 50, None, 2, true)
        .await
        .unwrap()
        .is_empty());
    assert!(store
        .retrieve_record_detail(&mismatched, "rec-org-a")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn events_candidates_audits_and_traces_are_scoped_to_the_resolved_organization() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");
    seed_space(&store, TENANT_SPACE, 0).await;
    seed_space(&store, ORG_A_SPACE, 200_001).await;
    seed_space(&store, ORG_B_SPACE, 200_002).await;
    let tenant_scope = scope(TENANT, TENANT_SPACE, 0);
    let org_a_scope = scope(TENANT, ORG_A_SPACE, 200_001);
    let org_b_scope = scope(TENANT, ORG_B_SPACE, 200_002);

    for (current, event_id) in [
        (&tenant_scope, "evt-tenant"),
        (&org_a_scope, "evt-org-a"),
        (&org_b_scope, "evt-org-b"),
    ] {
        store
            .append_open_api_event(
                current,
                event_id,
                "memory.event.appended",
                "api",
                "2026-01-01T00:00:00.000Z",
                &serde_json::json!({ "text": event_id }),
                "internal",
            )
            .await
            .expect("append event");
        MemoryCandidateStorePort::create(
            &store,
            CreateMemoryCandidateCommand {
                scope: current.clone(),
                candidate_id: format!("cand-{event_id}"),
                candidate_type: "observation".to_string(),
                memory_type: "semantic".to_string(),
                proposed_text: format!("proposal-{event_id}"),
                proposed_payload_json: None,
                evidence_json: None,
                confidence: 0.8,
                learning_job_uuid: None,
            },
        )
        .await
        .expect("create candidate");
        store
            .append_audit(
                current,
                &format!("audit-{event_id}"),
                "memory.record.created",
                "memory_record",
                event_id,
                "accepted",
            )
            .await
            .expect("append audit");
        store
            .append_retrieval_trace(&AppendMemoryRetrievalTraceCommand {
                scope: current.clone(),
                trace_id: format!("trace-{event_id}"),
                actor_id: Some("actor-1".to_string()),
                query_text: Some("deploy".to_string()),
                query_hash: format!("hash-{event_id}"),
                retrievers_json: Some("[\"native_sql\"]".to_string()),
                latency_ms: Some(5),
                degraded: false,
                metadata_json: None,
                hits: Vec::new(),
                context_pack: None,
            })
            .await
            .expect("append trace");
    }

    let org_a_events = store
        .list_open_api_events_for_tenant(TENANT, 200_001, None, 50, None)
        .await
        .expect("org A events");
    assert_eq!(
        org_a_events.iter().map(|row| row.event_id.as_str()).collect::<Vec<_>>(),
        vec!["evt-org-a"]
    );
    let tenant_events = store
        .list_open_api_events_for_tenant(TENANT, 0, None, 50, None)
        .await
        .expect("tenant events");
    assert_eq!(
        tenant_events.iter().map(|row| row.event_id.as_str()).collect::<Vec<_>>(),
        vec!["evt-tenant"]
    );
    assert!(store
        .retrieve_open_api_event(&scope(TENANT, ORG_A_SPACE, 200_002), "evt-org-a")
        .await
        .unwrap()
        .is_none());

    let org_a_candidates = store
        .list_candidates_for_tenant(TENANT, 200_001, None, 50, None)
        .await
        .expect("org A candidates");
    assert_eq!(
        org_a_candidates
            .iter()
            .map(|row| row.candidate_id.as_str())
            .collect::<Vec<_>>(),
        vec!["cand-evt-org-a"]
    );
    assert!(store
        .retrieve_candidate_detail_for_tenant(TENANT, 200_002, "cand-evt-org-a")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_candidate_detail_for_tenant(TENANT, 200_001, "cand-evt-org-a")
        .await
        .unwrap()
        .is_some());

    let org_a_audits = store
        .list_audit_logs_for_tenant(TENANT, 200_001, Some("memory.record.created"), 50, None)
        .await
        .expect("org A audits");
    assert_eq!(
        org_a_audits.iter().map(|row| row.resource_id.as_str()).collect::<Vec<_>>(),
        vec!["evt-org-a"]
    );
    assert!(store
        .retrieve_audit(&scope(TENANT, ORG_A_SPACE, 200_002), "audit-evt-org-a")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_audit(&scope(TENANT, ORG_A_SPACE, 200_001), "audit-evt-org-a")
        .await
        .unwrap()
        .is_some());

    let org_a_traces = store
        .list_retrieval_traces_for_tenant(TENANT, 200_001, None, 50, None)
        .await
        .expect("org A traces");
    assert_eq!(
        org_a_traces.iter().map(|row| row.trace_id.as_str()).collect::<Vec<_>>(),
        vec!["trace-evt-org-a"]
    );
    assert!(store
        .retrieve_retrieval_trace_for_tenant(TENANT, 200_002, "trace-evt-org-a")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_retrieval_trace_for_tenant(TENANT, 200_001, "trace-evt-org-a")
        .await
        .unwrap()
        .is_some());
}

#[tokio::test]
async fn governance_snapshot_and_learning_jobs_bind_the_resolved_organization() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");
    seed_space(&store, ORG_A_SPACE, 200_001).await;
    let query = ResolveMemorySpaceGovernanceQuery {
        scope: scope(TENANT, ORG_A_SPACE, 200_001),
        actor: None,
        capability_code: None,
        fact_limit: 10,
    };
    let facts = store
        .resolve_space_governance(query)
        .await
        .expect("governance facts");
    assert_eq!(facts.space.as_ref().map(|space| space.space_id), Some(ORG_A_SPACE));

    let mismatched = ResolveMemorySpaceGovernanceQuery {
        scope: scope(TENANT, ORG_A_SPACE, 200_002),
        actor: None,
        capability_code: None,
        fact_limit: 10,
    };
    let mismatched_facts = store
        .resolve_space_governance(mismatched)
        .await
        .expect("governance facts");
    assert!(mismatched_facts.space.is_none());

    store
        .insert_learning_job(InsertLearningJobCommand {
            tenant_id: TENANT,
            organization_id: 200_001,
            job_uuid: "job-org-a",
            space_id: Some(ORG_A_SPACE),
            job_type: "extraction",
            state: "queued",
            priority: 0,
            idempotency_key: None,
            input_json: None,
        })
        .await
        .expect("insert learning job");
    assert!(store
        .retrieve_learning_job_for_tenant(TENANT, 200_001, "job-org-a")
        .await
        .unwrap()
        .is_some());
    assert!(store
        .retrieve_learning_job_for_tenant(TENANT, 200_002, "job-org-a")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_learning_job_for_tenant(TENANT, 0, "job-org-a")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn audit_and_outbox_records_stay_inside_the_organization_scope() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");
    seed_space(&store, ORG_A_SPACE, 200_001).await;
    let org_a_scope = scope(TENANT, ORG_A_SPACE, 200_001);
    let other_scope = scope(TENANT, ORG_A_SPACE, 200_002);
    let audit = store
        .append_audit(
            &org_a_scope,
            "audit-scoped",
            "memory.record.created",
            "memory_record",
            "rec-1",
            "accepted",
        )
        .await
        .expect("append audit");
    assert_eq!(audit.audit_id, "audit-scoped");
    assert!(store
        .retrieve_audit(&other_scope, "audit-scoped")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_audit(&org_a_scope, "audit-scoped")
        .await
        .unwrap()
        .is_some());

    store
        .append_outbox_event(NativeSqlAppendOutboxEventCommand {
            scope: &org_a_scope,
            outbox_id: "outbox-scoped",
            aggregate_type: "memory_record",
            aggregate_id: "rec-1",
            event_type: "memory.record.created",
            event_version: "1.0",
            payload_json: "{}",
        })
        .await
        .expect("append outbox");
    assert!(MemoryOutboxStorePort::retrieve(
        &store,
        RetrieveMemoryOutboxQuery {
            scope: other_scope.clone(),
            outbox_id: "outbox-scoped".to_string(),
        },
    )
        .await
        .unwrap()
        .is_none());
    assert!(MemoryOutboxStorePort::retrieve(
        &store,
        RetrieveMemoryOutboxQuery {
            scope: org_a_scope,
            outbox_id: "outbox-scoped".to_string(),
        },
    )
        .await
        .unwrap()
        .is_some());
}

#[tokio::test]
async fn commercial_subjects_bindings_and_capabilities_stay_in_the_resolved_scope() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");
    seed_space(&store, ORG_A_SPACE, 200_001).await;
    seed_space(&store, ORG_B_SPACE, 200_002).await;
    for (id, uuid, org, space) in [
        (9001_i64, "subject-a", 200_001_i64, ORG_A_SPACE),
        (9002_i64, "subject-b", 200_002_i64, ORG_B_SPACE),
    ] {
        store
            .insert_subject(InsertSubjectCommand {
                id,
                uuid,
                tenant_id: TENANT,
                organization_id: Some(org),
                subject_type: "user",
                subject_ref: uuid,
                display_name: uuid,
                default_space_id: Some(space),
                metadata_json: None,
            })
            .await
            .expect("insert subject");
    }
    assert!(store
        .retrieve_subject(TENANT, 200_001, "subject-a")
        .await
        .unwrap()
        .is_some());
    assert!(store
        .retrieve_subject(TENANT, 200_002, "subject-a")
        .await
        .unwrap()
        .is_none());
    let listed = store
        .list_subjects(TENANT, 200_001, None, None, None, 50)
        .await
        .unwrap();
    assert_eq!(
        listed.iter().map(|row| row.uuid.as_str()).collect::<Vec<_>>(),
        vec!["subject-a"]
    );

    store
        .insert_binding(
            9101,
            "binding-a",
            TENANT,
            200_001,
            Some(ORG_A_SPACE),
            "access",
            "viewer",
            Some(9001),
            None,
            Some(ORG_A_SPACE),
            None,
            None,
            None,
            None,
        )
        .await
        .expect("insert binding");
    assert!(store
        .retrieve_binding(TENANT, 200_001, "binding-a")
        .await
        .unwrap()
        .is_some());
    assert!(store
        .retrieve_binding(TENANT, 200_002, "binding-a")
        .await
        .unwrap()
        .is_none());
    let bindings = store
        .list_bindings(TENANT, 200_001, None, None, None, None, None, None, 50)
        .await
        .unwrap();
    assert_eq!(bindings.len(), 1);

    for (id, uuid, org, space) in [
        (9201_i64, "cap-a", 200_001_i64, ORG_A_SPACE),
        (9202_i64, "cap-b", 200_002_i64, ORG_B_SPACE),
    ] {
        store
            .insert_capability_binding(
                id,
                uuid,
                TENANT,
                org,
                "memory.read",
                "space",
                space,
                "allow",
                10,
                None,
                None,
                None,
            )
            .await
            .expect("insert capability binding");
    }
    let org_a_caps = store
        .list_capability_bindings(TENANT, 200_001, None, None, None, None, None, 50)
        .await
        .unwrap();
    assert_eq!(
        org_a_caps
            .iter()
            .map(|row| row.uuid.as_str())
            .collect::<Vec<_>>(),
        vec!["cap-a"]
    );
    let resolved = store
        .resolve_capabilities_for_target(TENANT, 200_001, "space", ORG_A_SPACE, 50, None)
        .await
        .unwrap();
    assert_eq!(
        resolved.iter().map(|row| row.uuid.as_str()).collect::<Vec<_>>(),
        vec!["cap-a"]
    );
    assert!(store
        .resolve_capabilities_for_target(TENANT, 200_002, "space", ORG_A_SPACE, 50, None)
        .await
        .unwrap()
        .is_empty());
    assert!(store
        .retrieve_capability_binding(TENANT, 200_002, "cap-a")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .delete_capability_binding(TENANT, 200_002, "cap-a")
        .await
        .unwrap()
        == false);
    assert!(store
        .delete_capability_binding(TENANT, 200_001, "cap-a")
        .await
        .unwrap());
}

#[tokio::test]
async fn policy_usage_and_preferences_stay_in_the_resolved_scope() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");

    for (id, uuid, org) in [
        (9301_i64, "policy-a", 200_001_i64),
        (9302_i64, "policy-b", 200_002_i64),
    ] {
        store
            .insert_policy(
                org,
                InsertPolicyCommand {
                    id,
                    uuid,
                    tenant_id: TENANT,
                    policy_type: "memory.retention",
                    scope: "space",
                    scope_ref: Some("1"),
                    policy_json: r#"{"days":30}"#,
                },
            )
            .await
            .expect("insert policy");
    }
    assert!(store
        .retrieve_policy(TENANT, 200_001, "policy-a")
        .await
        .unwrap()
        .is_some());
    assert!(store
        .retrieve_policy(TENANT, 200_002, "policy-a")
        .await
        .unwrap()
        .is_none());
    let policies = store
        .list_policies(TENANT, 200_001, None, None, None, 50)
        .await
        .unwrap();
    assert_eq!(
        policies
            .iter()
            .map(|row| row.uuid.as_str())
            .collect::<Vec<_>>(),
        vec!["policy-a"]
    );
    let policy_id = store
        .resolve_policy_internal_id(TENANT, 200_001, "policy-a")
        .await
        .unwrap();
    assert_eq!(policy_id, 9301);
    assert!(store
        .resolve_policy_internal_id(TENANT, 200_002, "policy-a")
        .await
        .is_err());

    store
        .insert_policy_assignment(
            200_001,
            InsertPolicyAssignmentCommand {
                id: 9401,
                uuid: "assignment-a",
                tenant_id: TENANT,
                policy_id,
                target_type: "space",
                target_id: ORG_A_SPACE,
                priority: 10,
                inheritance_mode: "inherit",
                valid_from: None,
                valid_to: None,
            },
        )
        .await
        .expect("insert policy assignment");
    assert!(store
        .retrieve_policy_assignment(TENANT, 200_001, "assignment-a")
        .await
        .unwrap()
        .is_some());
    assert!(store
        .retrieve_policy_assignment(TENANT, 200_002, "assignment-a")
        .await
        .unwrap()
        .is_none());
    assert_eq!(
        store
            .list_policy_assignments(TENANT, 200_001, None, None, None, None, 50)
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(store
        .list_policy_assignments(TENANT, 200_002, None, None, None, None, 50)
        .await
        .unwrap()
        .is_empty());

    store
        .bump_usage_daily(TENANT, 200_001, "record.create", 2)
        .await
        .unwrap();
    store
        .bump_usage_daily(TENANT, 200_001, "record.create", 3)
        .await
        .unwrap();
    store
        .bump_usage_daily(TENANT, 200_002, "record.create", 5)
        .await
        .unwrap();
    let usage_a = store
        .list_usage_daily_for_tenant(TENANT, 200_001, None, 50)
        .await
        .unwrap();
    assert_eq!(usage_a.len(), 1);
    assert_eq!(usage_a[0].delta, 5);
    let usage_b = store
        .list_usage_daily_for_tenant(TENANT, 200_002, None, 50)
        .await
        .unwrap();
    assert_eq!(usage_b.len(), 1);
    assert_eq!(usage_b[0].delta, 5);
    assert!(store
        .list_usage_daily_for_tenant(TENANT, 0, None, 50)
        .await
        .unwrap()
        .is_empty());

    store
        .upsert_tenant_preference_json(9501, TENANT, 200_001, None, "learning.settings", r#"{"x":1}"#)
        .await
        .unwrap();
    assert_eq!(
        store
            .retrieve_tenant_preference_json(TENANT, 200_001, None, "learning.settings")
            .await
            .unwrap()
            .as_deref(),
        Some(r#"{"x":1}"#)
    );
    assert!(store
        .retrieve_tenant_preference_json(TENANT, 200_002, None, "learning.settings")
        .await
        .unwrap()
        .is_none());
    assert!(store
        .retrieve_tenant_preference_json(TENANT, 0, None, "learning.settings")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn graph_entities_and_edges_stay_in_the_resolved_scope() {
    let store = NativeSqlMemoryStore::new_in_memory_sqlite()
        .await
        .expect("sqlite store");
    seed_space(&store, ORG_A_SPACE, 200_001).await;
    seed_space(&store, ORG_B_SPACE, 200_002).await;
    for (id, uuid, org, space) in [
        (9601_i64, "entity-a1", 200_001_i64, ORG_A_SPACE),
        (9602_i64, "entity-b1", 200_002_i64, ORG_B_SPACE),
        (9603_i64, "entity-a2", 200_001_i64, ORG_A_SPACE),
        (9604_i64, "entity-b2", 200_002_i64, ORG_B_SPACE),
    ] {
        store
            .insert_entity(
                org,
                InsertEntityCommand {
                    id,
                    uuid,
                    tenant_id: TENANT,
                    space_id: space,
                    entity_type: "concept",
                    canonical_name: uuid,
                    aliases_json: None,
                    attributes_json: None,
                    sensitivity_level: "internal",
                },
            )
            .await
            .expect("insert entity");
    }
    assert!(store
        .retrieve_entity(TENANT, 200_001, "entity-a1")
        .await
        .unwrap()
        .is_some());
    assert!(store
        .retrieve_entity(TENANT, 200_002, "entity-a1")
        .await
        .unwrap()
        .is_none());
    assert_eq!(
        store
            .resolve_entity_internal_id(TENANT, 200_001, "entity-a1")
            .await
            .unwrap(),
        9601
    );
    assert!(store
        .resolve_entity_internal_id(TENANT, 200_002, "entity-a1")
        .await
        .is_err());
    let entities = store
        .list_entities(
            TENANT,
            200_001,
            None,
            None,
            None,
            None,
            50,
            SENSITIVITY_READ_OWNER,
        )
        .await
        .unwrap();
    assert_eq!(
        entities
            .iter()
            .map(|row| row.uuid.as_str())
            .collect::<Vec<_>>(),
        vec!["entity-a2", "entity-a1"]
    );

    for (id, uuid, org, space, source, target) in [
        (9701_i64, "edge-a", 200_001_i64, ORG_A_SPACE, 9601_i64, 9603_i64),
        (9702_i64, "edge-b", 200_002_i64, ORG_B_SPACE, 9602_i64, 9604_i64),
    ] {
        store
            .insert_edge(
                org,
                InsertEdgeCommand {
                    id,
                    uuid,
                    tenant_id: TENANT,
                    space_id: space,
                    source_entity_id: source,
                    target_entity_id: target,
                    relation_type: "related_to",
                    source_record_id: None,
                    weight: None,
                    valid_from: None,
                    valid_to: None,
                    metadata_json: None,
                },
            )
            .await
            .expect("insert edge");
    }
    assert!(store
        .retrieve_edge(TENANT, 200_001, "edge-a")
        .await
        .unwrap()
        .is_some());
    assert!(store
        .retrieve_edge(TENANT, 200_002, "edge-a")
        .await
        .unwrap()
        .is_none());
    let edges = store
        .list_edges(TENANT, 200_001, None, None, None, None, 50)
        .await
        .unwrap();
    assert_eq!(
        edges
            .iter()
            .map(|row| row.uuid.as_str())
            .collect::<Vec<_>>(),
        vec!["edge-a"]
    );
    assert!(store
        .list_edges(TENANT, 200_002, None, None, None, None, 50)
        .await
        .unwrap()
        .iter()
        .all(|row| row.uuid == "edge-b"));
}
