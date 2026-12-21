use async_trait::async_trait;
use sdkwork_memory_contract::ListSpacesQuery;
use sdkwork_memory_contract::{
    DeleteAllMemoriesRequest, DeleteAllMemoriesResult, ListAdminResourcesQuery, ListAuditLogsQuery,
    ListCandidatesQuery, ListEventsQuery, ListHabitsQuery, ListJobsQuery, ListMemoriesQuery,
    ListMemorySourcesQuery, ListRetrievalTracesQuery, MemoryAppApi, MemoryAppRequestContext,
    MemoryAuditLog, MemoryAuditLogList, MemoryBackendApi, MemoryBackendRequestContext,
    MemoryCandidate, MemoryCandidateList, MemoryEvalRun, MemoryEvalRunList, MemoryEvalRunRequest,
    MemoryEventList, MemoryExportJob, MemoryExportJobList, MemoryExportRequest,
    MemoryExtractionRequest, MemoryForgetJob, MemoryForgetJobList, MemoryForgetRequest,
    MemoryHabit, MemoryHabitList, MemoryHabitRequest, MemoryImplementationProfile,
    MemoryImplementationProfileList, MemoryImplementationProfileRequest, MemoryIndex,
    MemoryIndexList, MemoryIndexRequest, MemoryLearningJob, MemoryLearningJobList,
    MemoryLearningSettings, MemoryLearningSettingsPatch, MemoryMigrationJobRequest, MemoryOpenApi,
    MemoryProviderBinding, MemoryProviderBindingList, MemoryProviderBindingRequest,
    MemoryProviderHealth, MemoryRecordList, MemoryRecordRequest, MemoryRecordSource,
    MemoryRecordSourceList, MemoryRetentionJobRequest, MemoryRetrievalProfile,
    MemoryRetrievalProfileList, MemoryRetrievalProfileRequest, MemoryRetrievalTrace,
    MemoryRetrievalTraceList, MemoryReviewRequest, MemoryServiceError, MemoryServiceResult,
    MemorySpace, MemorySpaceList, MemorySpaceRequest,
};
use sdkwork_memory_plugin_native_sql::{
    ExportCollectedPayload, NativeSqlAuditLogRow, NativeSqlHabitRow, NativeSqlMemorySpaceRow,
    NativeSqlRecordSourceRow, NativeSqlRetrievalTraceSummaryRow,
};
use sdkwork_memory_spi::{
    CreateMemorySpaceCommand, DecayMemoryHabitCommand, ListMemoryCandidatesQuery,
    MemoryCandidateDetail, MemoryCandidateSummary, MemoryDriveExportUploadRequest,
    MemoryScopeContext, MemorySpaceRecord, PromoteMemoryHabitCommand, RejectMemoryCandidateCommand,
    RetrieveMemoryCandidateDetailQuery, UpsertMemoryHabitCommand,
};
use sdkwork_utils_rust::is_blank;

use tracing::info;

use crate::access;
use crate::open_api::OpenMemoryService;
use crate::platform;

const LEARNING_SETTINGS_KEY: &str = "learning_settings";

/// Events purged by a targeted `scope: "memory"` forget.
///
/// `ai_event` rows are memory *inputs*. The canonical baseline links them to
/// `ai_space` only — never to `ai_record` — so deleting one record cannot
/// cascade to events, and it must not: a single event may have produced several
/// records, and the ones the caller did not name stay live. Event purging is a
/// property of the whole-space and whole-user scopes, which partition an entire
/// footprint and are served by the store's `delete_events_in_space` and
/// `delete_events_for_user_*`.
///
/// This is therefore a structural zero, not a placeholder. It is named so the
/// field cannot drift into a bare literal, and
/// `forget_memory_scope_reports_no_purged_events_while_space_scope_does` pins it.
const TARGETED_FORGET_PURGED_EVENTS: u32 = 0;

/// Audit `resource_type` of the pre-scan `forget.request.start` lifecycle row.
///
/// It is deliberately not `"forget_job"`: the id-keyed job reads
/// (`retrieve_governance_job_for_tenant`, `list_governance_jobs_for_tenant`)
/// match on `(uuid, resource_type)` and must keep resolving exactly the one
/// terminal `forget_job` row per request. This row records the running state
/// on the audit surface instead, with `resource_id` still naming the job, so a
/// request that never reaches its terminal row (timeout, crash mid-sweep) is
/// still traceable.
const FORGET_REQUEST_PROGRESS_RESOURCE: &str = "forget_job_progress";

fn default_learning_settings() -> MemoryLearningSettings {
    MemoryLearningSettings {
        auto_promote_candidates: false,
        habit_learning_enabled: true,
        updated_at: platform::current_timestamp(),
    }
}

impl OpenMemoryService {
    pub(crate) fn map_space(row: NativeSqlMemorySpaceRow) -> MemoryServiceResult<MemorySpace> {
        Ok(MemorySpace {
            space_id: platform::non_negative_i64_as_u64(row.space_id, "spaceId")?,
            uuid: Some(row.uuid),
            tenant_id: platform::non_negative_i64_as_u64(row.tenant_id, "tenantId")?,
            organization_id: (row.organization_id > 0)
                .then_some(row.organization_id as u64),
            owner_subject_type: row.owner_subject_type,
            owner_subject_id: row.owner_subject_id,
            space_type: row.space_type,
            display_name: row.display_name,
            default_scope: row.default_scope,
            lifecycle_status: row.lifecycle_status,
            metadata: None,
            created_at: row.created_at,
            updated_at: row.updated_at,
            version: platform::non_negative_i64_as_u64(row.version, "version")?,
        })
    }

    pub(crate) fn map_space_record(row: MemorySpaceRecord) -> MemoryServiceResult<MemorySpace> {
        Ok(MemorySpace {
            space_id: platform::non_negative_i64_as_u64(row.space_id, "spaceId")?,
            uuid: Some(row.uuid),
            tenant_id: platform::non_negative_i64_as_u64(row.tenant_id, "tenantId")?,
            organization_id: row
                .organization_id
                .map(|value| platform::non_negative_i64_as_u64(value, "organizationId"))
                .transpose()?,
            owner_subject_type: row.owner_subject_type,
            owner_subject_id: row.owner_subject_id,
            space_type: row.space_type,
            display_name: row.display_name,
            default_scope: Some(row.default_scope),
            lifecycle_status: row.lifecycle_status,
            metadata: None,
            created_at: row.created_at,
            updated_at: row.updated_at,
            version: platform::non_negative_i64_as_u64(row.version, "version")?,
        })
    }

    async fn resolve_space_list_cursor(
        &self,
        tenant_id: i64,
        organization_id: i64,
        cursor: Option<&str>,
    ) -> MemoryServiceResult<i64> {
        let Some(cursor) = cursor.map(str::trim).filter(|value| !value.is_empty()) else {
            return Ok(0);
        };
        if let Ok(space_id) = cursor.parse::<i64>() {
            return Ok(space_id);
        }
        self.store
            .resolve_space_internal_id_by_uuid(tenant_id, organization_id, cursor)
            .await
            .map_err(Self::map_store_error)?
            .ok_or_else(|| MemoryServiceError::validation("cursor is not a valid space cursor"))
    }

    pub(crate) fn map_candidate(
        row: MemoryCandidateSummary,
    ) -> MemoryServiceResult<MemoryCandidate> {
        Ok(MemoryCandidate {
            candidate_id: platform::parse_required_numeric_id(&row.candidate_id, "candidateId")?,
            space_id: platform::non_negative_i64_as_u64(row.space_id, "spaceId")?,
            candidate_type: row.candidate_type,
            memory_type: OpenMemoryService::memory_type_from_db(&row.memory_type),
            proposed_text: row.proposed_text,
            confidence: row.confidence,
            decision_state: row.decision_state,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }

    pub(crate) fn map_candidate_api_detail(
        row: MemoryCandidateDetail,
    ) -> MemoryServiceResult<MemoryCandidate> {
        Self::map_candidate(MemoryCandidateSummary {
            candidate_id: row.candidate_id,
            space_id: row.space_id,
            candidate_type: row.candidate_type,
            memory_type: row.memory_type,
            proposed_text: row.proposed_text,
            confidence: row.confidence,
            decision_state: row.decision_state,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }

    pub(crate) fn map_trace_summary(
        row: NativeSqlRetrievalTraceSummaryRow,
    ) -> MemoryServiceResult<MemoryRetrievalTrace> {
        Ok(MemoryRetrievalTrace {
            trace_id: platform::parse_required_numeric_id(&row.trace_id, "traceId")?,
            space_id: Some(platform::non_negative_i64_as_u64(row.space_id, "spaceId")?),
            retrieval_profile_id: None,
            actor_id: None,
            query_text: row.query_text,
            query_hash: row.query_hash,
            result_count: row.result_count as i32,
            degraded: row.degraded,
            created_at: row.created_at,
        })
    }

    fn normalize_habit_stage(stage: &str) -> String {
        match stage {
            "promoted" => "confirmed".to_string(),
            "decayed" => "decaying".to_string(),
            "candidate" => "emerging".to_string(),
            other => other.to_string(),
        }
    }

    fn map_habit(row: NativeSqlHabitRow) -> MemoryServiceResult<MemoryHabit> {
        Ok(MemoryHabit {
            habit_id: platform::parse_required_numeric_id(&row.habit_id, "habitId")?,
            space_id: platform::non_negative_i64_as_u64(row.space_id, "spaceId")?,
            user_id: platform::non_negative_i64_as_u64(row.user_id, "userId")?,
            habit_key: row.habit_key,
            habit_type: row.habit_type,
            description: row.description,
            stage: Self::normalize_habit_stage(&row.stage),
            strength: row.strength,
            confidence: row.confidence,
            support_count: row.support_count as i32,
            last_signal_at: row.last_signal_at,
            promoted_memory_id: row
                .promoted_memory_uuid
                .as_deref()
                .and_then(platform::parse_numeric_id),
            decay_after: row.decay_after,
            metadata: row
                .metadata_json
                .as_deref()
                .and_then(|value| serde_json::from_str(value).ok()),
            created_at: row.created_at,
            updated_at: row.updated_at,
            version: u64::try_from(row.version.max(0)).unwrap_or(0),
        })
    }

    pub(crate) fn map_record_source(
        row: NativeSqlRecordSourceRow,
    ) -> MemoryServiceResult<MemoryRecordSource> {
        let source_id = OpenMemoryService::parse_id(&row.source_uuid)
            .ok_or_else(|| MemoryServiceError::storage("source id must be numeric"))?;
        let memory_id = OpenMemoryService::parse_id(&row.memory_uuid)
            .ok_or_else(|| MemoryServiceError::storage("memory id must be numeric"))?;
        let event_id = OpenMemoryService::parse_id(&row.event_uuid)
            .ok_or_else(|| MemoryServiceError::storage("event id must be numeric"))?;

        Ok(MemoryRecordSource {
            source_id,
            memory_id,
            event_id,
            source_role: row.source_role,
            confidence_delta: row.confidence_delta,
            created_at: row.created_at,
        })
    }

    async fn load_habit_row(
        &self,
        tenant_id: i64,
        habit_id: u64,
    ) -> MemoryServiceResult<NativeSqlHabitRow> {
        self.store
            .retrieve_habit_for_tenant(tenant_id, &habit_id.to_string())
            .await
            .map_err(OpenMemoryService::map_store_error)?
            .ok_or_else(|| MemoryServiceError::not_found("habit not found"))
    }

    pub(crate) fn governance_scope(tenant_id: i64, organization_id: i64) -> MemoryScopeContext {
        MemoryScopeContext {
            tenant_id,
            space_id: 1,
            organization_id: (organization_id > 0).then_some(organization_id),
            user_id: None,
        }
    }

    pub(crate) async fn persist_governance_job<T: serde::Serialize>(
        &self,
        tenant_id: i64,
        organization_id: i64,
        actor_id: Option<u64>,
        job_id: u64,
        resource_type: &str,
        action: &str,
        job: &T,
    ) -> MemoryServiceResult<()> {
        Self::persist_governance_job_row(
            self,
            tenant_id,
            organization_id,
            actor_id,
            &job_id.to_string(),
            job_id,
            "accepted",
            resource_type,
            action,
            job,
        )
        .await
    }

    /// Append one governance job audit row with explicit audit identity.
    ///
    /// `ai_audit_log` is append-only and enforces `(tenant_id, uuid)`
    /// uniqueness, so a job's lifecycle rows cannot all carry the job id: the
    /// row an id-keyed read must find keeps `job_id` as its audit uuid, while
    /// earlier lifecycle rows derive a distinct audit uuid (for example
    /// `"{job_id}:start"`) and stay discoverable through the audit surface.
    /// `job_id` still feeds `resource_id` so every row of a job names it.
    async fn persist_governance_job_row<T: serde::Serialize>(
        &self,
        tenant_id: i64,
        organization_id: i64,
        actor_id: Option<u64>,
        audit_id: &str,
        job_id: u64,
        result: &str,
        resource_type: &str,
        action: &str,
        job: &T,
    ) -> MemoryServiceResult<()> {
        let metadata = serde_json::to_string(job).map_err(|error| {
            MemoryServiceError::storage(format!("governance job metadata encode failed: {error}"))
        })?;
        self.store
            .append_audit_with_metadata(
                &Self::governance_scope(tenant_id, organization_id),
                audit_id,
                action,
                resource_type,
                &job_id.to_string(),
                result,
                &metadata,
                actor_id.map(|value| value.to_string()).as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        Ok(())
    }

    pub(crate) async fn load_governance_job<T: serde::de::DeserializeOwned>(
        &self,
        tenant_id: i64,
        organization_id: i64,
        job_id: u64,
        resource_type: &str,
    ) -> MemoryServiceResult<T> {
        let row = self
            .store
            .retrieve_governance_job_for_tenant(
                tenant_id,
                organization_id,
                &job_id.to_string(),
                resource_type,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?
            .ok_or_else(|| MemoryServiceError::not_found("governance job not found"))?;
        let metadata = row
            .metadata_json
            .ok_or_else(|| MemoryServiceError::storage("governance job metadata is missing"))?;
        serde_json::from_str(&metadata).map_err(|error| {
            MemoryServiceError::storage(format!("governance job metadata decode failed: {error}"))
        })
    }

    pub(crate) async fn load_governance_job_for_app<T: serde::de::DeserializeOwned>(
        &self,
        context: &MemoryAppRequestContext,
        tenant_id: i64,
        job_id: u64,
        resource_type: &str,
    ) -> MemoryServiceResult<T> {
        let row = self
            .store
            .retrieve_governance_job_for_tenant(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                &job_id.to_string(),
                resource_type,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?
            .ok_or_else(|| MemoryServiceError::not_found("governance job not found"))?;
        let request_actor = context
            .actor_id
            .map(|value| value.to_string())
            .ok_or_else(|| MemoryServiceError::forbidden("authenticated actor is required"))?;
        if row.actor_id.as_deref() != Some(request_actor.as_str()) {
            crate::domain_metrics::memory_domain_metrics().record_authz_denied();
            return Err(MemoryServiceError::forbidden(
                "governance job is not accessible to this actor",
            ));
        }
        let metadata = row
            .metadata_json
            .ok_or_else(|| MemoryServiceError::storage("governance job metadata is missing"))?;
        serde_json::from_str(&metadata).map_err(|error| {
            MemoryServiceError::storage(format!("governance job metadata decode failed: {error}"))
        })
    }

    async fn filter_export_payload_by_sensitivity(
        &self,
        context: &MemoryAppRequestContext,
        mut payload: ExportCollectedPayload,
    ) -> MemoryServiceResult<ExportCollectedPayload> {
        let open_context = Self::to_open_context(context);
        let mut owner_cache = std::collections::HashMap::new();
        // Resolve owner/sensitivity decisions per space first (the space set
        // is bounded by the export request), then filter both collections in
        // place with retain so filtering never duplicates the payload.
        async fn actor_is_space_owner(
            service: &OpenMemoryService,
            open_context: &sdkwork_memory_contract::MemoryOpenApiRequestContext,
            space_id: u64,
            owner_cache: &mut std::collections::HashMap<u64, bool>,
        ) -> MemoryServiceResult<bool> {
            if let Some(cached) = owner_cache.get(&space_id) {
                return Ok(*cached);
            }
            let is_owner = access::actual_actor_is_space_owner(
                &service.runtime_data_plane,
                open_context,
                space_id,
            )
            .await?;
            owner_cache.insert(space_id, is_owner);
            Ok(is_owner)
        }
        let mut record_allowed = Vec::with_capacity(payload.records.len());
        for record in &payload.records {
            let space_id = record
                .get("spaceId")
                .and_then(|value| value.as_i64())
                .and_then(|value| u64::try_from(value).ok())
                .unwrap_or(0);
            let sensitivity = record
                .get("sensitivityLevel")
                .and_then(|value| value.as_str())
                .unwrap_or("internal");
            let actor_is_owner = Box::pin(actor_is_space_owner(
                self,
                &open_context,
                space_id,
                &mut owner_cache,
            ))
            .await?;
            record_allowed.push(access::actor_may_read_sensitivity(
                &open_context,
                sensitivity,
                actor_is_owner,
            ));
        }
        let mut record_index = 0;
        payload.records.retain(|_| {
            let allowed = record_allowed[record_index];
            record_index += 1;
            allowed
        });
        let mut event_allowed = Vec::with_capacity(payload.events.len());
        for event in &payload.events {
            let space_id = event
                .get("spaceId")
                .and_then(|value| value.as_i64())
                .and_then(|value| u64::try_from(value).ok())
                .unwrap_or(0);
            let actor_is_owner = Box::pin(actor_is_space_owner(
                self,
                &open_context,
                space_id,
                &mut owner_cache,
            ))
            .await?;
            event_allowed.push(actor_is_owner);
        }
        let mut event_index = 0;
        payload.events.retain(|_| {
            let allowed = event_allowed[event_index];
            event_index += 1;
            allowed
        });
        Ok(payload)
    }

    /// Serializes the export exactly once into bytes, aborting through the
    /// size guard the moment the configured cap is crossed.
    fn encode_export_payload(
        format: &str,
        payload: &ExportCollectedPayload,
        max_payload_bytes: usize,
    ) -> MemoryServiceResult<Vec<u8>> {
        let mut writer = ExportSizeGuard {
            bytes: Vec::new(),
            max_bytes: max_payload_bytes,
            limit: max_payload_bytes,
        };
        fn encode_failure(error: String, max_payload_bytes: usize) -> MemoryServiceError {
            if error.contains("export payload byte limit exceeded") {
                MemoryServiceError::validation(format!(
                    "export payload exceeds the configured {max_payload_bytes} byte limit"
                ))
            } else {
                MemoryServiceError::storage(format!("export payload encode failed: {error}"))
            }
        }
        use std::io::Write as _;
        match format {
            "json" => {
                serde_json::to_writer(&mut writer, payload)
                    .map_err(|error| encode_failure(error.to_string(), max_payload_bytes))?;
            }
            "jsonl" => {
                for record in &payload.records {
                    serde_json::to_writer(&mut writer, record)
                        .map_err(|error| encode_failure(error.to_string(), max_payload_bytes))?;
                    writer
                        .write_all(b"\n")
                        .map_err(|error| encode_failure(error.to_string(), max_payload_bytes))?;
                }
                for event in &payload.events {
                    serde_json::to_writer(&mut writer, event)
                        .map_err(|error| encode_failure(error.to_string(), max_payload_bytes))?;
                    writer
                        .write_all(b"\n")
                        .map_err(|error| encode_failure(error.to_string(), max_payload_bytes))?;
                }
            }
            "markdown" => {
                writer
                    .write_all(b"# Memory Export\n\n")
                    .map_err(|error| encode_failure(error.to_string(), max_payload_bytes))?;
                for record in &payload.records {
                    let text = record
                        .get("canonicalText")
                        .and_then(|value| value.as_str())
                        .unwrap_or("");
                    writer
                        .write_all(format!("- {text}\n").as_bytes())
                        .map_err(|error| encode_failure(error.to_string(), max_payload_bytes))?;
                }
            }
            other => {
                return Err(MemoryServiceError::validation(format!(
                    "unsupported export format: {other}"
                )));
            }
        }
        Ok(writer.bytes)
    }

    /// Rejects a malformed forget request before any governance row is
    /// persisted, so a validation failure cannot strand a phantom running job.
    fn validate_forget_request_shape(request: &MemoryForgetRequest) -> MemoryServiceResult<()> {
        match request.scope.as_str() {
            "memory" => {
                let memory_ids = request.memory_ids.as_ref().ok_or_else(|| {
                    MemoryServiceError::validation("memoryIds is required when scope is memory")
                })?;
                if memory_ids.is_empty() {
                    return Err(MemoryServiceError::validation(
                        "memoryIds must not be empty when scope is memory",
                    ));
                }
                let max_memory_ids = platform::MAX_FORGET_MEMORY_IDS;
                if memory_ids.len() > max_memory_ids {
                    return Err(MemoryServiceError::validation(format!(
                        "memoryIds must not exceed {max_memory_ids} entries per forget request"
                    )));
                }
                request.space_id.ok_or_else(|| {
                    MemoryServiceError::validation("spaceId is required when scope is memory")
                })?;
                Ok(())
            }
            "space" => {
                request.space_id.ok_or_else(|| {
                    MemoryServiceError::validation("spaceId is required when scope is space")
                })?;
                Ok(())
            }
            "user" => Ok(()),
            "query" => {
                request.space_id.ok_or_else(|| {
                    MemoryServiceError::validation("spaceId is required when scope is query")
                })?;
                let query = request.query.as_deref().ok_or_else(|| {
                    MemoryServiceError::validation("query is required when scope is query")
                })?;
                if is_blank(Some(query)) {
                    return Err(MemoryServiceError::validation(
                        "query must not be empty when scope is query",
                    ));
                }
                Ok(())
            }
            _ => Err(MemoryServiceError::validation(
                "scope must be one of memory, space, user, or query",
            )),
        }
    }

    async fn assert_habit_actor_access(
        &self,
        context: &MemoryAppRequestContext,
        row: &NativeSqlHabitRow,
    ) -> MemoryServiceResult<()> {
        // Every caller mutates habit state (update/confirm/reject): the write
        // gate applies, not read-level access.
        crate::access::assert_actor_can_access_space_for_write_i64(
            &self.runtime_data_plane,
            &Self::to_open_context(context),
            row.space_id,
        )
        .await
    }
}

#[async_trait]
impl MemoryAppApi for OpenMemoryService {
    async fn list_spaces(
        &self,
        context: MemoryAppRequestContext,
        query: ListSpacesQuery,
    ) -> MemoryServiceResult<MemorySpaceList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let cursor_space_id = self
            .resolve_space_list_cursor(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await?;
        let actor_scope = context.actor_id.map(|value| value.to_string());
        let rows = self
            .store
            .list_spaces_for_tenant(
                tenant_id,
                page_size,
                cursor_space_id,
                actor_scope.as_deref(),
                context.organization_id.map(|value| value as i64).unwrap_or(0),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let items = rows
            .into_iter()
            .take(page_size as usize)
            .map(Self::map_space)
            .collect::<Result<Vec<_>, _>>()?;
        let next_cursor = items.last().and_then(|space| space.uuid.clone());
        Ok(MemorySpaceList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn create_space(
        &self,
        context: MemoryAppRequestContext,
        request: MemorySpaceRequest,
    ) -> MemoryServiceResult<MemorySpace> {
        crate::access::validate_user_space_owner(
            &Self::to_open_context(&context),
            &request.owner_subject_type,
            &request.owner_subject_id,
        )?;
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let space_id = i64::try_from(self.next_id()?)
            .map_err(|_| MemoryServiceError::storage("generated space id out of range"))?;
        let owner_subject_id = request.owner_subject_id.clone();
        let quota_limits =
            crate::tenant_quota::resolve_quota_limits(&self.store, tenant_id).await?;
        let admission = self
            .runtime_data_plane
            .create_space_atomic_with_quota(
                CreateMemorySpaceCommand {
                    tenant_id,
                    space_id,
                    organization_id: context.organization_id.map(|value| value as i64),
                    owner_subject_type: request.owner_subject_type,
                    owner_subject_id: request.owner_subject_id,
                    space_type: request.space_type,
                    display_name: request.display_name,
                    default_scope: request.default_scope.unwrap_or_else(|| "user".to_string()),
                },
                quota_limits.max_spaces_per_user,
            )
            .await?;
        let space =
            crate::tenant_quota::resolve_user_space_quota_admission(&owner_subject_id, admission)?;
        Self::map_space_record(space)
    }

    async fn retrieve_space(
        &self,
        context: MemoryAppRequestContext,
        space_id: u64,
    ) -> MemoryServiceResult<MemorySpace> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        crate::access::assert_actor_can_access_space(
            &self.runtime_data_plane,
            &Self::to_open_context(&context),
            space_id,
        )
        .await?;
        match self
            .store
            .retrieve_space_for_tenant(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                space_id as i64,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?
        {
            Some(row) => Self::map_space(row),
            None => Err(MemoryServiceError::not_found("space not found")),
        }
    }

    async fn update_space(
        &self,
        context: MemoryAppRequestContext,
        space_id: u64,
        request: MemorySpaceRequest,
    ) -> MemoryServiceResult<MemorySpace> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        // Space mutation (rename/default-scope change) requires the write gate.
        crate::access::assert_actor_can_access_space_for_write(
            &self.runtime_data_plane,
            &Self::to_open_context(&context),
            space_id,
        )
        .await?;
        match self
            .store
            .update_space_record(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                space_id as i64,
                Some(&request.display_name),
                request.default_scope.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?
        {
            Some(row) => Self::map_space(row),
            None => Err(MemoryServiceError::not_found("space not found")),
        }
    }

    async fn create_event(
        &self,
        context: MemoryAppRequestContext,
        request: sdkwork_memory_contract::MemoryEventRequest,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryEvent> {
        MemoryOpenApi::create_event(self, Self::to_open_context(&context), request).await
    }

    async fn retrieve_event(
        &self,
        context: MemoryAppRequestContext,
        event_id: u64,
        space_id: u64,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryEvent> {
        MemoryOpenApi::retrieve_event(self, Self::to_open_context(&context), event_id, space_id)
            .await
    }

    async fn list_memories(
        &self,
        context: MemoryAppRequestContext,
        query: ListMemoriesQuery,
    ) -> MemoryServiceResult<MemoryRecordList> {
        MemoryOpenApi::list_memories(self, Self::to_open_context(&context), query).await
    }

    async fn create_memory(
        &self,
        context: MemoryAppRequestContext,
        request: sdkwork_memory_contract::MemoryRecordRequest,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRecord> {
        MemoryOpenApi::create_memory(self, Self::to_open_context(&context), request).await
    }

    async fn retrieve_memory(
        &self,
        context: MemoryAppRequestContext,
        memory_id: u64,
        space_id: u64,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRecord> {
        MemoryOpenApi::retrieve_memory(self, Self::to_open_context(&context), memory_id, space_id)
            .await
    }

    async fn update_memory(
        &self,
        context: MemoryAppRequestContext,
        memory_id: u64,
        space_id: u64,
        patch: sdkwork_memory_contract::MemoryRecordPatch,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRecord> {
        MemoryOpenApi::update_memory(
            self,
            Self::to_open_context(&context),
            memory_id,
            space_id,
            patch,
        )
        .await
    }

    async fn delete_memory(
        &self,
        context: MemoryAppRequestContext,
        memory_id: u64,
        space_id: u64,
    ) -> MemoryServiceResult<()> {
        MemoryOpenApi::delete_memory(self, Self::to_open_context(&context), memory_id, space_id)
            .await
    }

    async fn delete_all_memories(
        &self,
        context: MemoryAppRequestContext,
        request: DeleteAllMemoriesRequest,
    ) -> MemoryServiceResult<DeleteAllMemoriesResult> {
        MemoryOpenApi::delete_all_memories(self, Self::to_open_context(&context), request).await
    }

    async fn list_memory_sources(
        &self,
        context: MemoryAppRequestContext,
        memory_id: u64,
        query: ListMemorySourcesQuery,
    ) -> MemoryServiceResult<MemoryRecordSourceList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let memory_uuid = memory_id.to_string();
        let memory = self
            .store
            .retrieve_record_detail_for_tenant(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                &memory_uuid,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?
            .ok_or_else(|| MemoryServiceError::not_found("memory not found"))?;
        let space_id = u64::try_from(memory.space_id.max(0)).unwrap_or(0);
        crate::access::assert_actor_can_access_space(
            &self.runtime_data_plane,
            &Self::to_open_context(&context),
            space_id,
        )
        .await?;

        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let rows = self
            .store
            .list_record_sources_for_memory(
                tenant_id,
                &memory_uuid,
                page_size,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
                query.q.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let page_rows: Vec<_> = rows.into_iter().take(page_size as usize).collect();
        let next_cursor = page_rows.last().map(|row| row.source_uuid.clone());
        let items = page_rows
            .into_iter()
            .map(Self::map_record_source)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(MemoryRecordSourceList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn create_forget_request(
        &self,
        context: MemoryAppRequestContext,
        request: MemoryForgetRequest,
    ) -> MemoryServiceResult<MemoryForgetJob> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let job_id = self.next_id()?;
        let now = platform::current_timestamp();
        Self::validate_forget_request_shape(&request)?;

        // Persist the running job row BEFORE the destructive sweep: a timeout
        // or crash mid-scan then still leaves a traceable "running" audit row
        // behind, and the request is observable from the moment it is accepted.
        // Audit rows are append-only, so the terminal row below never rewrites
        // this one; it is a distinct audit uuid under a lifecycle-only
        // resource type (see `FORGET_REQUEST_PROGRESS_RESOURCE`).
        let running_job = MemoryForgetJob {
            forget_request_id: job_id,
            state: "running".to_string(),
            result: Some(serde_json::json!({
                "scope": request.scope.clone(),
                "reason": request.reason.clone(),
            })),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        self.persist_governance_job_row(
            tenant_id,
            context.organization_id.map(|value| value as i64).unwrap_or(0),
            context.actor_id,
            &format!("{job_id}:start"),
            job_id,
            "running",
            FORGET_REQUEST_PROGRESS_RESOURCE,
            "forget.request.start",
            &running_job,
        )
        .await?;

        let stats = match request.scope.as_str() {
            "memory" => {
                let memory_ids = request.memory_ids.as_deref().unwrap_or_default();
                let space_id = request.space_id.ok_or_else(|| {
                    MemoryServiceError::validation("spaceId is required when scope is memory")
                })?;
                let scope = MemoryScopeContext {
                    tenant_id,
                    space_id: platform::space_id_i64(space_id)?,
                    organization_id: context.organization_id.map(|value| value as i64),
                    user_id: context.actor_id.map(|value| value as i64),
                };
                // Forget is a destructive physical purge: it requires the same
                // write-role and memory.write capability gate as deletion.
                crate::access::assert_actor_can_access_space_for_write(
                    &self.runtime_data_plane,
                    &Self::to_open_context(&context),
                    space_id,
                )
                .await?;
                let mut deleted_records = 0_u32;
                let mut rejected_candidates = 0_u32;
                for memory_id in memory_ids {
                    let memory_key = memory_id.to_string();
                    if self
                        .store
                        .retrieve_record_detail(&scope, &memory_key)
                        .await
                        .map_err(OpenMemoryService::map_store_error)?
                        .is_none()
                    {
                        continue;
                    }
                    let outcome = self
                        .store
                        .hard_delete_record_with_cleanup(&scope, &memory_key)
                        .await
                        .map_err(OpenMemoryService::map_store_error)?;
                    if outcome.deleted {
                        deleted_records += 1;
                    }
                    rejected_candidates += outcome.rejected_candidates;
                }
                sdkwork_memory_plugin_native_sql::ForgetScopeStats {
                    deleted_records,
                    purged_events: TARGETED_FORGET_PURGED_EVENTS,
                    rejected_candidates,
                }
            }
            "space" => {
                let space_id = request.space_id.ok_or_else(|| {
                    MemoryServiceError::validation("spaceId is required when scope is space")
                })?;
                // Whole-space purge is destructive: enforce the write gate.
                crate::access::assert_actor_can_access_space_for_write(
                    &self.runtime_data_plane,
                    &Self::to_open_context(&context),
                    space_id,
                )
                .await?;
                let scope = MemoryScopeContext {
                    tenant_id,
                    space_id: platform::space_id_i64(space_id)?,
                    organization_id: context.organization_id.map(|value| value as i64),
                    user_id: context.actor_id.map(|value| value as i64),
                };
                self.store
                    .forget_all_records_in_space(&scope)
                    .await
                    .map_err(OpenMemoryService::map_store_error)?
            }
            "user" => {
                let user_id = context.actor_id.ok_or_else(|| {
                    MemoryServiceError::validation(
                        "authenticated user context is required when scope is user",
                    )
                })?;
                let space_id = request.space_id.map(platform::space_id_i64).transpose()?;
                self.store
                    .forget_records_for_user(tenant_id, user_id as i64, space_id)
                    .await
                    .map_err(OpenMemoryService::map_store_error)?
            }
            "query" => {
                let space_id = request.space_id.ok_or_else(|| {
                    MemoryServiceError::validation("spaceId is required when scope is query")
                })?;
                // Query-scoped matches are physically deleted: enforce the write gate.
                access::assert_actor_can_access_space_for_write(
                    &self.runtime_data_plane,
                    &Self::to_open_context(&context),
                    space_id,
                )
                .await?;
                let query = request.query.as_deref().ok_or_else(|| {
                    MemoryServiceError::validation("query is required when scope is query")
                })?;
                let scope = MemoryScopeContext {
                    tenant_id,
                    space_id: platform::space_id_i64(space_id)?,
                    organization_id: context.organization_id.map(|value| value as i64),
                    user_id: context.actor_id.map(|value| value as i64),
                };
                self.store
                    .forget_records_matching_query(&scope, query)
                    .await
                    .map_err(OpenMemoryService::map_store_error)?
            }
            _ => {
                return Err(MemoryServiceError::validation(
                    "scope must be one of memory, space, user, or query",
                ));
            }
        };

        // A sweep that matched nothing is a legal completed outcome — an
        // idempotent replay or a request with no matches — not a failure. Real
        // faults surface through the store error paths above and never reach a
        // terminal row.
        let state = "succeeded";

        let job = MemoryForgetJob {
            forget_request_id: job_id,
            state: state.to_string(),
            result: Some(serde_json::json!({
                "deletedCount": stats.deleted_records,
                "purgedEvents": stats.purged_events,
                "rejectedCandidates": stats.rejected_candidates,
                "scope": request.scope,
                "reason": request.reason,
            })),
            created_at: now.clone(),
            updated_at: now,
        };
        self.persist_governance_job(
            tenant_id,
            context.organization_id.map(|value| value as i64).unwrap_or(0),
            context.actor_id,
            job_id,
            "forget_job",
            "forget.request.create",
            &job,
        )
        .await?;
        info!(
            tenant_id,
            forget_request_id = job_id,
            scope = %request.scope,
            state = %state,
            deleted_records = stats.deleted_records,
            purged_events = stats.purged_events,
            "privacy forget request completed"
        );
        Ok(job)
    }

    async fn list_forget_requests(
        &self,
        context: MemoryAppRequestContext,
        query: ListJobsQuery,
    ) -> MemoryServiceResult<MemoryForgetJobList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let actor_id = context
            .actor_id
            .map(|value| value.to_string())
            .ok_or_else(|| MemoryServiceError::forbidden("authenticated actor is required"))?;
        let page_size = platform::validated_page_size(query.page_size)?;
        let rows = self
            .store
            .list_governance_jobs_for_tenant(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                "forget_job",
                Some(actor_id.as_str()),
                page_size,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let page_rows: Vec<_> = rows.into_iter().take(page_size as usize).collect();
        let next_cursor = page_rows.last().map(|row| row.job_id.clone());
        let items = page_rows
            .into_iter()
            .map(|row| {
                let metadata = row
                    .metadata_json
                    .ok_or_else(|| MemoryServiceError::storage("forget job metadata is missing"))?;
                serde_json::from_str(&metadata).map_err(|error| {
                    MemoryServiceError::storage(format!(
                        "forget job metadata decode failed: {error}"
                    ))
                })
            })
            .collect::<MemoryServiceResult<Vec<_>>>()?;
        Ok(MemoryForgetJobList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn retrieve_forget_request(
        &self,
        context: MemoryAppRequestContext,
        forget_request_id: u64,
    ) -> MemoryServiceResult<MemoryForgetJob> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        Self::load_governance_job_for_app(
            self,
            &context,
            tenant_id,
            forget_request_id,
            "forget_job",
        )
        .await
    }

    async fn create_export_job(
        &self,
        context: MemoryAppRequestContext,
        request: MemoryExportRequest,
    ) -> MemoryServiceResult<MemoryExportJob> {
        if request.space_ids.is_empty() {
            return Err(MemoryServiceError::validation("spaceIds must not be empty"));
        }
        if request.space_ids.len() > platform::MAX_SCOPE_SPACE_IDS {
            return Err(MemoryServiceError::validation(format!(
                "spaceIds must not exceed {} entries per export request",
                platform::MAX_SCOPE_SPACE_IDS
            )));
        }
        // Reject an unsupported format before any payload is collected: the
        // encode step would otherwise refuse it after the full keyset sweep.
        match request.format.as_str() {
            "json" | "jsonl" | "markdown" => {}
            other => {
                return Err(MemoryServiceError::validation(format!(
                    "unsupported export format: {other}"
                )));
            }
        }
        // Hold a process-level permit across collect/encode/upload so the
        // per-run byte caps cannot multiply into unbounded resident memory.
        // The guard borrows the process-lifetime semaphore; dropping it at
        // function end releases the slot.
        let _export_permit = platform::export_permits()
            .acquire()
            .await
            .map_err(|_| MemoryServiceError::storage("export admission semaphore closed"))?;
        let open_context = Self::to_open_context(&context);
        let authorizations = access::authorize_actor_for_spaces_access(
            &self.runtime_data_plane,
            &open_context,
            &request.space_ids,
        )
        .await?;
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let job_id = self.next_id()?;
        let now = platform::current_timestamp();
        let space_ids = request
            .space_ids
            .iter()
            .map(|space_id| platform::space_id_i64(*space_id))
            .collect::<Result<Vec<_>, _>>()?;
        let all_owner = authorizations
            .iter()
            .all(|authorization| authorization.actor_is_space_owner);
        let sensitivity_scope = access::sensitivity_read_scope(&open_context, all_owner);
        let max_payload_bytes = export_payload_byte_limit(request.drive_target_ref.is_some());
        let payload = self
            .store
            .collect_export_payload_for_spaces(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                &space_ids,
                request.include_events.unwrap_or(false),
                sensitivity_scope,
                max_payload_bytes,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let payload = self
            .filter_export_payload_by_sensitivity(&context, payload)
            .await?;
        let exported_records = payload.records.len() as u32;
        let exported_events = payload.events.len() as u32;
        // Single encode pass: the payload serializes once into the byte
        // buffer while the size guard aborts the moment the configured cap
        // is crossed. The previous chain encoded the same payload three
        // times (Value, size probe, final bytes) and held every copy
        // concurrently.
        let export_body =
            Self::encode_export_payload(&request.format, &payload, max_payload_bytes)?;
        let export_payload_size_bytes = export_body.len();
        crate::domain_metrics::memory_domain_metrics()
            .record_export_payload_bytes(export_payload_size_bytes);
        drop(payload);

        if let Some(drive_target_ref) = &request.drive_target_ref {
            let uploader = self.drive_export_uploader.as_ref().ok_or_else(|| {
                MemoryServiceError::validation(
                    "drive export requires configured SDKWork Drive uploader integration",
                )
            })?;
            let export_ref = format!("export-job-{job_id}");
            let upload = uploader
                .upload_export(MemoryDriveExportUploadRequest {
                    tenant_id,
                    organization_id: context
                        .organization_id
                        .and_then(|id| i64::try_from(id).ok()),
                    user_id: context.actor_id.and_then(|id| i64::try_from(id).ok()),
                    export_job_id: job_id,
                    format: request.format.clone(),
                    drive_target_ref: drive_target_ref.clone(),
                    body: export_body,
                    content_type: export_content_type(&request.format),
                    original_file_name: export_file_name(job_id, &request.format),
                })
                .await
                .map_err(|error| {
                    MemoryServiceError::storage(format!("drive export upload failed: {error}"))
                })?;
            let drive_object_ref = upload.drive_object_ref.clone();

            let scope = MemoryScopeContext {
                tenant_id,
                space_id: space_ids[0],
                organization_id: context
                    .organization_id
                    .and_then(|id| i64::try_from(id).ok()),
                user_id: context.actor_id.and_then(|id| i64::try_from(id).ok()),
            };
            self.publish_domain_event(
                &scope,
                "memory.export.drive_upload_completed",
                "export_job",
                &job_id.to_string(),
                serde_json::json!({
                    "exportRef": export_ref,
                    "driveTargetRef": drive_target_ref,
                    "driveObjectRef": drive_object_ref,
                    "driveNodeId": upload.drive_node_id,
                    "checksumSha256Hex": upload.checksum_sha256_hex,
                    "format": request.format,
                    "exportedRecords": exported_records,
                    "exportedEvents": exported_events,
                    "spaceIds": request.space_ids,
                }),
            )
            .await?;

            let job = MemoryExportJob {
                export_job_id: job_id,
                state: "completed".to_string(),
                format: request.format.clone(),
                drive_object_ref: Some(drive_object_ref.clone()),
                result: Some(serde_json::json!({
                    "exportRef": export_ref,
                    "driveTargetRef": drive_target_ref,
                    "driveObjectRef": drive_object_ref,
                    "exportedRecords": exported_records,
                    "exportedEvents": exported_events,
                    "spaceIds": request.space_ids,
                })),
                created_at: now.clone(),
                updated_at: now,
            };
            self.persist_governance_job(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                context.actor_id,
                job_id,
                "export_job",
                "export.job.create",
                &job,
            )
            .await?;
            info!(
                tenant_id,
                export_job_id = job_id,
                exported_records,
                exported_events,
                format = %request.format,
                drive_target_ref = %drive_target_ref,
                drive_object_ref = %drive_object_ref,
                "drive-backed export uploaded through SDKWork Drive"
            );
            return Ok(job);
        }

        // Text formats embed as strings; the json format reparses the single
        // encoded buffer into a structural value.
        let export_payload_value = match request.format.as_str() {
            "json" => serde_json::from_slice::<serde_json::Value>(&export_body)
                .unwrap_or(serde_json::Value::Null),
            _ => serde_json::Value::String(String::from_utf8_lossy(&export_body).into_owned()),
        };
        let job = MemoryExportJob {
            export_job_id: job_id,
            state: "succeeded".to_string(),
            format: request.format.clone(),
            drive_object_ref: None,
            result: Some(serde_json::json!({
                "exportedRecords": exported_records,
                "exportedEvents": exported_events,
                "spaceIds": request.space_ids,
                "exportPayload": export_payload_value,
            })),
            created_at: now.clone(),
            updated_at: now,
        };
        let stored_job = MemoryExportJob {
            result: Some(serde_json::json!({
                "exportedRecords": exported_records,
                "exportedEvents": exported_events,
                "spaceIds": request.space_ids,
                "exportRef": format!("export-job-{job_id}"),
            })),
            ..job.clone()
        };
        self.persist_governance_job(
            tenant_id,
            context.organization_id.map(|value| value as i64).unwrap_or(0),
            context.actor_id,
            job_id,
            "export_job",
            "export.job.create",
            &stored_job,
        )
        .await?;
        info!(
            tenant_id,
            export_job_id = job_id,
            exported_records,
            exported_events,
            format = %request.format,
            "privacy export job completed"
        );
        Ok(job)
    }

    async fn list_export_jobs(
        &self,
        context: MemoryAppRequestContext,
        query: ListJobsQuery,
    ) -> MemoryServiceResult<MemoryExportJobList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let actor_id = context
            .actor_id
            .map(|value| value.to_string())
            .ok_or_else(|| MemoryServiceError::forbidden("authenticated actor is required"))?;
        let page_size = platform::validated_page_size(query.page_size)?;
        let rows = self
            .store
            .list_governance_jobs_for_tenant(
                tenant_id,
                context.organization_id.map(|value| value as i64).unwrap_or(0),
                "export_job",
                Some(actor_id.as_str()),
                page_size,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let page_rows: Vec<_> = rows.into_iter().take(page_size as usize).collect();
        let next_cursor = page_rows.last().map(|row| row.job_id.clone());
        let items = page_rows
            .into_iter()
            .map(|row| {
                let metadata = row
                    .metadata_json
                    .ok_or_else(|| MemoryServiceError::storage("export job metadata is missing"))?;
                serde_json::from_str(&metadata).map_err(|error| {
                    MemoryServiceError::storage(format!(
                        "export job metadata decode failed: {error}"
                    ))
                })
            })
            .collect::<MemoryServiceResult<Vec<_>>>()?;
        Ok(MemoryExportJobList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn retrieve_export_job(
        &self,
        context: MemoryAppRequestContext,
        export_job_id: u64,
    ) -> MemoryServiceResult<MemoryExportJob> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        Self::load_governance_job_for_app(self, &context, tenant_id, export_job_id, "export_job")
            .await
    }

    async fn list_candidates(
        &self,
        context: MemoryAppRequestContext,
        query: ListCandidatesQuery,
    ) -> MemoryServiceResult<MemoryCandidateList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let space_id = crate::access::require_list_space_id(query.space_id)?;
        crate::access::assert_actor_can_access_space(
            &self.runtime_data_plane,
            &Self::to_open_context(&context),
            space_id,
        )
        .await?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let page = self
            .runtime_data_plane
            .list_candidates(ListMemoryCandidatesQuery {
                tenant_id,
                organization_id: context.organization_id.map(|value| value as i64).unwrap_or(0),
                space_id: Some(platform::space_id_i64(space_id)?),
                page_size: page_size as u32,
                cursor: platform::decode_list_cursor(query.cursor.as_deref())?,
            })
            .await?;
        let items = page
            .items
            .into_iter()
            .map(Self::map_candidate)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(MemoryCandidateList {
            items,
            page_info: platform::memory_cursor_page_info(
                page_size,
                page.has_more,
                page.next_cursor,
            ),
        })
    }

    async fn retrieve_candidate(
        &self,
        context: MemoryAppRequestContext,
        candidate_id: u64,
    ) -> MemoryServiceResult<MemoryCandidate> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        match self
            .runtime_data_plane
            .retrieve_candidate_detail(RetrieveMemoryCandidateDetailQuery {
                tenant_id,
                organization_id: context.organization_id.map(|value| value as i64).unwrap_or(0),
                candidate_id: candidate_id.to_string(),
            })
            .await?
        {
            Some(row) => {
                crate::access::assert_actor_can_access_space_i64(
                    &self.runtime_data_plane,
                    &Self::to_open_context(&context),
                    row.space_id,
                )
                .await?;
                Self::map_candidate_api_detail(row)
            }
            None => Err(MemoryServiceError::not_found("candidate not found")),
        }
    }

    async fn create_retrieval(
        &self,
        context: MemoryAppRequestContext,
        request: sdkwork_memory_contract::MemoryRetrievalRequest,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRetrievalResult> {
        MemoryOpenApi::create_retrieval(self, Self::to_open_context(&context), request).await
    }

    async fn retrieve_retrieval(
        &self,
        context: MemoryAppRequestContext,
        retrieval_id: u64,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRetrievalResult> {
        MemoryOpenApi::retrieve_retrieval(self, Self::to_open_context(&context), retrieval_id).await
    }

    async fn create_extraction(
        &self,
        context: MemoryAppRequestContext,
        request: MemoryExtractionRequest,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        MemoryOpenApi::create_extraction(self, Self::to_open_context(&context), request).await
    }

    async fn approve_candidate(
        &self,
        context: MemoryAppRequestContext,
        candidate_id: u64,
        request: MemoryReviewRequest,
    ) -> MemoryServiceResult<MemoryCandidate> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let existing = self
            .runtime_data_plane
            .retrieve_candidate_detail(RetrieveMemoryCandidateDetailQuery {
                tenant_id,
                organization_id: context.organization_id.map(|value| value as i64).unwrap_or(0),
                candidate_id: candidate_id.to_string(),
            })
            .await?
            .ok_or_else(|| MemoryServiceError::not_found("candidate not found"))?;
        // Approval promotes the candidate into a canonical record: it is a write
        // on the space and must pass the write-role and capability gate.
        crate::access::assert_actor_can_access_space_for_write_i64(
            &self.runtime_data_plane,
            &Self::to_open_context(&context),
            existing.space_id,
        )
        .await?;
        MemoryBackendApi::approve_candidate(
            self,
            MemoryBackendRequestContext {
                tenant_id: context.tenant_id,
                organization_id: context.organization_id.unwrap_or(0),
                operator_id: context.actor_id,
            },
            candidate_id,
            request,
        )
        .await
    }

    async fn reject_candidate(
        &self,
        context: MemoryAppRequestContext,
        candidate_id: u64,
        request: MemoryReviewRequest,
    ) -> MemoryServiceResult<MemoryCandidate> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let existing = self
            .runtime_data_plane
            .retrieve_candidate_detail(RetrieveMemoryCandidateDetailQuery {
                tenant_id,
                organization_id: context.organization_id.map(|value| value as i64).unwrap_or(0),
                candidate_id: candidate_id.to_string(),
            })
            .await?
            .ok_or_else(|| MemoryServiceError::not_found("candidate not found"))?;
        // Rejection mutates candidate state on the space: enforce the write gate.
        crate::access::assert_actor_can_access_space_for_write_i64(
            &self.runtime_data_plane,
            &Self::to_open_context(&context),
            existing.space_id,
        )
        .await?;
        MemoryBackendApi::reject_candidate(
            self,
            MemoryBackendRequestContext {
                tenant_id: context.tenant_id,
                organization_id: context.organization_id.unwrap_or(0),
                operator_id: context.actor_id,
            },
            candidate_id,
            request,
        )
        .await
    }

    async fn create_context_pack(
        &self,
        context: MemoryAppRequestContext,
        request: sdkwork_memory_contract::MemoryContextPackRequest,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryContextPack> {
        MemoryOpenApi::create_context_pack(self, Self::to_open_context(&context), request).await
    }

    async fn retrieve_context_pack(
        &self,
        context: MemoryAppRequestContext,
        context_pack_id: u64,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryContextPack> {
        MemoryOpenApi::retrieve_context_pack(self, Self::to_open_context(&context), context_pack_id)
            .await
    }

    async fn create_feedback(
        &self,
        context: MemoryAppRequestContext,
        request: sdkwork_memory_contract::MemoryFeedbackRequest,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryFeedback> {
        MemoryOpenApi::create_feedback(self, Self::to_open_context(&context), request).await
    }

    async fn list_habits(
        &self,
        context: MemoryAppRequestContext,
        query: ListHabitsQuery,
    ) -> MemoryServiceResult<MemoryHabitList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let space_id = crate::access::require_list_space_id(query.space_id)?;
        crate::access::assert_actor_can_access_space(
            &self.runtime_data_plane,
            &Self::to_open_context(&context),
            space_id,
        )
        .await?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let rows = self
            .store
            .list_habits_for_tenant(
                tenant_id,
                Some(space_id as i64),
                query.stage.as_deref(),
                query.q.as_deref(),
                page_size,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let page_rows: Vec<_> = rows.into_iter().take(page_size as usize).collect();
        let next_cursor = page_rows.last().map(|row| row.habit_id.clone());
        let items = page_rows
            .into_iter()
            .map(Self::map_habit)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(MemoryHabitList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn retrieve_habit(
        &self,
        context: MemoryAppRequestContext,
        habit_id: u64,
    ) -> MemoryServiceResult<MemoryHabit> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        match self
            .store
            .retrieve_habit_for_tenant(tenant_id, &habit_id.to_string())
            .await
            .map_err(OpenMemoryService::map_store_error)?
        {
            Some(row) => {
                crate::access::assert_actor_can_access_space_i64(
                    &self.runtime_data_plane,
                    &Self::to_open_context(&context),
                    row.space_id,
                )
                .await?;
                Self::map_habit(row)
            }
            None => Err(MemoryServiceError::not_found("habit not found")),
        }
    }

    async fn update_habit(
        &self,
        context: MemoryAppRequestContext,
        habit_id: u64,
        request: MemoryHabitRequest,
    ) -> MemoryServiceResult<MemoryHabit> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let existing = self.load_habit_row(tenant_id, habit_id).await?;
        self.assert_habit_actor_access(&context, &existing).await?;
        let scope = MemoryScopeContext {
            tenant_id,
            space_id: existing.space_id,
            organization_id: context.organization_id.map(|value| value as i64),
            user_id: context.actor_id.map(|value| value as i64),
        };
        let user_id = existing.user_id;
        self.runtime_data_plane
            .upsert_habit(UpsertMemoryHabitCommand {
                scope,
                habit_id: existing.habit_id.clone(),
                user_id,
                habit_key: existing.habit_key.clone(),
                habit_type: existing.habit_type.clone(),
                description: request.description.unwrap_or(existing.description),
                stage: request.stage.unwrap_or(existing.stage),
                strength: existing.strength,
                confidence: existing.confidence,
                support_count: existing.support_count,
                metadata_json: request
                    .metadata
                    .map(|value| value.to_string())
                    .or(existing.metadata_json),
            })
            .await?;
        self.retrieve_habit(context, habit_id).await
    }

    async fn confirm_habit(
        &self,
        context: MemoryAppRequestContext,
        habit_id: u64,
        _request: MemoryReviewRequest,
    ) -> MemoryServiceResult<MemoryHabit> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let existing = self.load_habit_row(tenant_id, habit_id).await?;
        self.assert_habit_actor_access(&context, &existing).await?;
        let scope = MemoryScopeContext {
            tenant_id,
            space_id: existing.space_id,
            organization_id: context.organization_id.map(|value| value as i64),
            user_id: context.actor_id.map(|value| value as i64),
        };
        self.runtime_data_plane
            .promote_habit(PromoteMemoryHabitCommand {
                scope,
                user_id: existing.user_id,
                habit_key: existing.habit_key.clone(),
                promoted_memory_id: None,
            })
            .await?;
        self.retrieve_habit(context, habit_id).await
    }

    async fn reject_habit(
        &self,
        context: MemoryAppRequestContext,
        habit_id: u64,
        _request: MemoryReviewRequest,
    ) -> MemoryServiceResult<MemoryHabit> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let existing = self.load_habit_row(tenant_id, habit_id).await?;
        self.assert_habit_actor_access(&context, &existing).await?;
        let scope = MemoryScopeContext {
            tenant_id,
            space_id: existing.space_id,
            organization_id: context.organization_id.map(|value| value as i64),
            user_id: context.actor_id.map(|value| value as i64),
        };
        self.runtime_data_plane
            .decay_habit(DecayMemoryHabitCommand {
                scope,
                user_id: existing.user_id,
                habit_key: existing.habit_key.clone(),
                strength_delta: existing.strength.max(0.1),
            })
            .await?;
        self.retrieve_habit(context, habit_id).await
    }

    async fn retrieve_learning_settings(
        &self,
        context: MemoryAppRequestContext,
    ) -> MemoryServiceResult<MemoryLearningSettings> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let organization_id = context
            .organization_id
            .map(|value| value as i64)
            .unwrap_or(0);
        let user_id = context.actor_id.map(|value| value as i64);
        let Some(raw) = self
            .store
            .retrieve_tenant_preference_json(
                tenant_id,
                organization_id,
                user_id,
                LEARNING_SETTINGS_KEY,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?
        else {
            return Ok(default_learning_settings());
        };
        serde_json::from_str(&raw).map_err(|error| {
            MemoryServiceError::storage(format!("learning settings decode failed: {error}"))
        })
    }

    async fn update_learning_settings(
        &self,
        context: MemoryAppRequestContext,
        patch: MemoryLearningSettingsPatch,
    ) -> MemoryServiceResult<MemoryLearningSettings> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let organization_id = context
            .organization_id
            .map(|value| value as i64)
            .unwrap_or(0);
        let user_id = context.actor_id.map(|value| value as i64);
        let mut settings = self.retrieve_learning_settings(context.clone()).await?;
        if let Some(auto_promote_candidates) = patch.auto_promote_candidates {
            settings.auto_promote_candidates = auto_promote_candidates;
        }
        if let Some(habit_learning_enabled) = patch.habit_learning_enabled {
            settings.habit_learning_enabled = habit_learning_enabled;
        }
        settings.updated_at = platform::current_timestamp();
        let encoded = serde_json::to_string(&settings).map_err(|error| {
            MemoryServiceError::storage(format!("learning settings encode failed: {error}"))
        })?;
        let preference_id = i64::try_from(self.next_id()?)
            .map_err(|_| MemoryServiceError::storage("generated preference id out of range"))?;
        self.store
            .upsert_tenant_preference_json(
                preference_id,
                tenant_id,
                organization_id,
                user_id,
                LEARNING_SETTINGS_KEY,
                &encoded,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        Ok(settings)
    }
}

#[async_trait]
impl MemoryBackendApi for OpenMemoryService {
    async fn list_spaces(
        &self,
        context: MemoryBackendRequestContext,
        query: ListSpacesQuery,
    ) -> MemoryServiceResult<MemorySpaceList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let cursor_space_id = self
            .resolve_space_list_cursor(
                tenant_id,
                context.organization_id as i64,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await?;
        let rows = self
            .store
            .list_spaces_for_tenant(
                tenant_id,
                page_size,
                cursor_space_id,
                None,
                context.organization_id as i64,
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let items = rows
            .into_iter()
            .take(page_size as usize)
            .map(Self::map_space)
            .collect::<Result<Vec<_>, _>>()?;
        let next_cursor = items.last().and_then(|space| space.uuid.clone());
        Ok(MemorySpaceList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn retrieve_space(
        &self,
        context: MemoryBackendRequestContext,
        space_id: u64,
    ) -> MemoryServiceResult<MemorySpace> {
        MemoryAppApi::retrieve_space(
            self,
            MemoryAppRequestContext {
                tenant_id: context.tenant_id,
                actor_id: context.operator_id,
                organization_id: Some(context.organization_id),
                session_id: None,
            },
            space_id,
        )
        .await
    }

    async fn update_space(
        &self,
        context: MemoryBackendRequestContext,
        space_id: u64,
        request: MemorySpaceRequest,
    ) -> MemoryServiceResult<MemorySpace> {
        MemoryAppApi::update_space(
            self,
            MemoryAppRequestContext {
                tenant_id: context.tenant_id,
                actor_id: context.operator_id,
                organization_id: Some(context.organization_id),
                session_id: None,
            },
            space_id,
            request,
        )
        .await
    }

    async fn list_memories(
        &self,
        context: MemoryBackendRequestContext,
        query: ListMemoriesQuery,
    ) -> MemoryServiceResult<MemoryRecordList> {
        MemoryOpenApi::list_memories(self, Self::to_open_context_backend(&context), query).await
    }

    async fn retrieve_memory(
        &self,
        context: MemoryBackendRequestContext,
        memory_id: u64,
        space_id: u64,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRecord> {
        MemoryOpenApi::retrieve_memory(
            self,
            Self::to_open_context_backend(&context),
            memory_id,
            space_id,
        )
        .await
    }

    async fn update_memory(
        &self,
        context: MemoryBackendRequestContext,
        memory_id: u64,
        space_id: u64,
        patch: sdkwork_memory_contract::MemoryRecordPatch,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRecord> {
        MemoryOpenApi::update_memory(
            self,
            Self::to_open_context_backend(&context),
            memory_id,
            space_id,
            patch,
        )
        .await
    }

    async fn list_events(
        &self,
        context: MemoryBackendRequestContext,
        query: ListEventsQuery,
    ) -> MemoryServiceResult<MemoryEventList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let rows = self
            .store
            .list_open_api_events_for_tenant(
                tenant_id,
                context.organization_id as i64,
                query.space_id.map(|value| value as i64),
                page_size,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let page_rows: Vec<_> = rows.into_iter().take(page_size as usize).collect();
        let next_cursor = page_rows.last().map(|row| row.event_id.clone());
        let items = page_rows
            .into_iter()
            .map(OpenMemoryService::map_event)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(MemoryEventList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn retrieve_event(
        &self,
        context: MemoryBackendRequestContext,
        event_id: u64,
        space_id: u64,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryEvent> {
        MemoryOpenApi::retrieve_event(
            self,
            Self::to_open_context_backend(&context),
            event_id,
            space_id,
        )
        .await
    }

    async fn list_candidates(
        &self,
        context: MemoryBackendRequestContext,
        query: ListCandidatesQuery,
    ) -> MemoryServiceResult<MemoryCandidateList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let page = self
            .runtime_data_plane
            .list_candidates(ListMemoryCandidatesQuery {
                tenant_id,
                organization_id: context.organization_id as i64,
                space_id: query.space_id.map(platform::space_id_i64).transpose()?,
                page_size: page_size as u32,
                cursor: platform::decode_list_cursor(query.cursor.as_deref())?,
            })
            .await?;
        let items = page
            .items
            .into_iter()
            .map(Self::map_candidate)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(MemoryCandidateList {
            items,
            page_info: platform::memory_cursor_page_info(
                page_size,
                page.has_more,
                page.next_cursor,
            ),
        })
    }

    async fn approve_candidate(
        &self,
        context: MemoryBackendRequestContext,
        candidate_id: u64,
        request: MemoryReviewRequest,
    ) -> MemoryServiceResult<MemoryCandidate> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let existing = self
            .runtime_data_plane
            .retrieve_candidate_detail(RetrieveMemoryCandidateDetailQuery {
                tenant_id,
                organization_id: context.organization_id as i64,
                candidate_id: candidate_id.to_string(),
            })
            .await?
            .ok_or_else(|| MemoryServiceError::not_found("candidate not found"))?;
        let scope = MemoryScopeContext {
            tenant_id,
            space_id: existing.space_id,
            organization_id: Some(context.organization_id as i64),
            user_id: context.operator_id.map(|value| value as i64),
        };
        let candidate = self
            .approve_candidate_with_promotion(
                tenant_id,
                scope.clone(),
                candidate_id,
                context.operator_id,
            )
            .await?;
        // The operator's review note is destructive-operation evidence: it
        // belongs in the persisted audit trail (same rule as the index
        // rebuild job), on its own candidate-keyed row so the promotion audit
        // record stays purely mechanical.
        if request.reason.is_some() || request.reviewer_note.is_some() {
            let review = serde_json::json!({
                "candidateId": candidate_id,
                "reason": request.reason,
                "reviewerNote": request.reviewer_note,
            });
            let metadata = serde_json::to_string(&review).map_err(|error| {
                MemoryServiceError::storage(format!(
                    "candidate review metadata encode failed: {error}"
                ))
            })?;
            let audit_id = self.next_id()?;
            self.store
                .append_audit_with_metadata(
                    &scope,
                    &audit_id.to_string(),
                    "memory.candidate.approved",
                    "memory_candidate",
                    &candidate_id.to_string(),
                    "accepted",
                    &metadata,
                    context
                        .operator_id
                        .map(|value| value.to_string())
                        .as_deref(),
                )
                .await
                .map_err(OpenMemoryService::map_store_error)?;
        }
        Ok(candidate)
    }

    async fn reject_candidate(
        &self,
        context: MemoryBackendRequestContext,
        candidate_id: u64,
        request: MemoryReviewRequest,
    ) -> MemoryServiceResult<MemoryCandidate> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let existing = self
            .runtime_data_plane
            .retrieve_candidate_detail(RetrieveMemoryCandidateDetailQuery {
                tenant_id,
                organization_id: context.organization_id as i64,
                candidate_id: candidate_id.to_string(),
            })
            .await?
            .ok_or_else(|| {
                sdkwork_memory_contract::MemoryServiceError::not_found("candidate not found")
            })?;
        let scope = MemoryScopeContext {
            tenant_id,
            space_id: existing.space_id,
            organization_id: Some(context.organization_id as i64),
            user_id: context.operator_id.map(|value| value as i64),
        };
        // The typed review reason (falling back to the free-form reviewer
        // note) is the decision evidence the candidate row persists.
        let decision_reason = request.reason.or(request.reviewer_note);
        self.runtime_data_plane
            .reject_candidate(RejectMemoryCandidateCommand {
                scope,
                candidate_id: candidate_id.to_string(),
                decision_reason,
                decided_by: context.operator_id.map(|value| value as i64),
            })
            .await?;
        match self
            .runtime_data_plane
            .retrieve_candidate_detail(RetrieveMemoryCandidateDetailQuery {
                tenant_id,
                organization_id: context.organization_id as i64,
                candidate_id: candidate_id.to_string(),
            })
            .await?
        {
            Some(row) => Self::map_candidate_api_detail(row),
            None => Err(MemoryServiceError::not_found("candidate not found")),
        }
    }

    async fn retrieve_provider_health(
        &self,
        context: MemoryBackendRequestContext,
    ) -> MemoryServiceResult<MemoryProviderHealth> {
        MemoryOpenApi::retrieve_provider_health(self, Self::to_open_context_backend(&context)).await
    }

    async fn list_retrieval_traces(
        &self,
        context: MemoryBackendRequestContext,
        query: ListRetrievalTracesQuery,
    ) -> MemoryServiceResult<MemoryRetrievalTraceList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let rows = self
            .store
            .list_retrieval_traces_for_tenant(
                tenant_id,
                context.organization_id as i64,
                query.space_id.map(|value| value as i64),
                page_size,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let page_rows: Vec<_> = rows.into_iter().take(page_size as usize).collect();
        let next_cursor = page_rows.last().map(|row| row.trace_id.clone());
        let items = page_rows
            .into_iter()
            .map(Self::map_trace_summary)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(MemoryRetrievalTraceList {
            items,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn retrieve_retrieval_trace(
        &self,
        context: MemoryBackendRequestContext,
        trace_id: u64,
    ) -> MemoryServiceResult<MemoryRetrievalTrace> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let trace = self
            .store
            .retrieve_retrieval_trace_for_tenant(
                tenant_id,
                context.organization_id as i64,
                &trace_id.to_string(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?
            .ok_or_else(|| MemoryServiceError::not_found("retrieval trace not found"))?;
        // Surface the stored row values: the trace's own creation timestamp and
        // its recorded space, not read-time placeholders.
        Ok(MemoryRetrievalTrace {
            trace_id,
            space_id: trace
                .space_id
                .map(|value| platform::non_negative_i64_as_u64(value, "spaceId"))
                .transpose()?,
            retrieval_profile_id: None,
            actor_id: trace.actor_id,
            query_text: trace.query_text,
            query_hash: trace.query_hash,
            result_count: trace.result_count as i32,
            degraded: trace.degraded,
            created_at: trace.created_at,
        })
    }

    async fn list_audit_logs(
        &self,
        context: MemoryBackendRequestContext,
        query: ListAuditLogsQuery,
    ) -> MemoryServiceResult<MemoryAuditLogList> {
        let tenant_id = platform::tenant_id_i64(context.tenant_id)?;
        let page_size = crate::platform::validated_page_size(query.page_size)?;
        let rows = self
            .store
            .list_audit_logs_for_tenant(
                tenant_id,
                context.organization_id as i64,
                query.action.as_deref(),
                page_size,
                platform::decode_list_cursor(query.cursor.as_deref())?.as_deref(),
            )
            .await
            .map_err(OpenMemoryService::map_store_error)?;
        let has_more = rows.len() > page_size as usize;
        let page_rows: Vec<_> = rows.into_iter().take(page_size as usize).collect();
        let next_cursor = page_rows.last().map(|row| row.audit_id.clone());
        Ok(MemoryAuditLogList {
            items: page_rows
                .into_iter()
                .map(map_audit_log)
                .collect::<MemoryServiceResult<Vec<_>>>()?,
            page_info: platform::memory_cursor_page_info(page_size, has_more, next_cursor),
        })
    }

    async fn supersede_memory(
        &self,
        context: MemoryBackendRequestContext,
        memory_id: u64,
        request: MemoryRecordRequest,
    ) -> MemoryServiceResult<sdkwork_memory_contract::MemoryRecord> {
        self.backend_supersede_memory(context, memory_id, request)
            .await
    }

    async fn create_extraction_job(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryExtractionRequest,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_create_extraction_job(context, request).await
    }

    async fn list_extraction_jobs(
        &self,
        context: MemoryBackendRequestContext,
        query: ListJobsQuery,
    ) -> MemoryServiceResult<MemoryLearningJobList> {
        self.backend_list_extraction_jobs(context, query).await
    }

    async fn retrieve_extraction_job(
        &self,
        context: MemoryBackendRequestContext,
        job_id: u64,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_retrieve_extraction_job(context, job_id).await
    }

    async fn create_consolidation_job(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryExtractionRequest,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_create_consolidation_job(context, request)
            .await
    }

    async fn list_consolidation_jobs(
        &self,
        context: MemoryBackendRequestContext,
        query: ListJobsQuery,
    ) -> MemoryServiceResult<MemoryLearningJobList> {
        self.backend_list_governance_learning_jobs(context, query, "consolidation_job")
            .await
    }

    async fn retrieve_consolidation_job(
        &self,
        context: MemoryBackendRequestContext,
        job_id: u64,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_retrieve_consolidation_job(context, job_id)
            .await
    }

    async fn list_indexes(
        &self,
        context: MemoryBackendRequestContext,
        query: ListAdminResourcesQuery,
    ) -> MemoryServiceResult<MemoryIndexList> {
        self.backend_list_indexes(context, query).await
    }

    async fn create_index(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryIndexRequest,
    ) -> MemoryServiceResult<MemoryIndex> {
        self.backend_create_index(context, request).await
    }

    async fn retrieve_index(
        &self,
        context: MemoryBackendRequestContext,
        index_id: u64,
    ) -> MemoryServiceResult<MemoryIndex> {
        self.backend_retrieve_index(context, index_id).await
    }

    async fn update_index(
        &self,
        context: MemoryBackendRequestContext,
        index_id: u64,
        request: MemoryIndexRequest,
    ) -> MemoryServiceResult<MemoryIndex> {
        self.backend_update_index(context, index_id, request).await
    }

    async fn rebuild_index(
        &self,
        context: MemoryBackendRequestContext,
        index_id: u64,
        request: MemoryReviewRequest,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_rebuild_index(context, index_id, request).await
    }

    async fn list_retrieval_profiles(
        &self,
        context: MemoryBackendRequestContext,
        query: ListAdminResourcesQuery,
    ) -> MemoryServiceResult<MemoryRetrievalProfileList> {
        self.backend_list_retrieval_profiles(context, query).await
    }

    async fn create_retrieval_profile(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryRetrievalProfileRequest,
    ) -> MemoryServiceResult<MemoryRetrievalProfile> {
        self.backend_create_retrieval_profile(context, request)
            .await
    }

    async fn retrieve_retrieval_profile(
        &self,
        context: MemoryBackendRequestContext,
        profile_id: u64,
    ) -> MemoryServiceResult<MemoryRetrievalProfile> {
        self.backend_retrieve_retrieval_profile(context, profile_id)
            .await
    }

    async fn update_retrieval_profile(
        &self,
        context: MemoryBackendRequestContext,
        profile_id: u64,
        request: MemoryRetrievalProfileRequest,
    ) -> MemoryServiceResult<MemoryRetrievalProfile> {
        self.backend_update_retrieval_profile(context, profile_id, request)
            .await
    }

    async fn list_implementation_profiles(
        &self,
        context: MemoryBackendRequestContext,
        query: ListAdminResourcesQuery,
    ) -> MemoryServiceResult<MemoryImplementationProfileList> {
        self.backend_list_implementation_profiles(context, query)
            .await
    }

    async fn create_implementation_profile(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryImplementationProfileRequest,
    ) -> MemoryServiceResult<MemoryImplementationProfile> {
        self.backend_create_implementation_profile(context, request)
            .await
    }

    async fn retrieve_implementation_profile(
        &self,
        context: MemoryBackendRequestContext,
        profile_id: u64,
    ) -> MemoryServiceResult<MemoryImplementationProfile> {
        self.backend_retrieve_implementation_profile(context, profile_id)
            .await
    }

    async fn update_implementation_profile(
        &self,
        context: MemoryBackendRequestContext,
        profile_id: u64,
        request: MemoryImplementationProfileRequest,
    ) -> MemoryServiceResult<MemoryImplementationProfile> {
        self.backend_update_implementation_profile(context, profile_id, request)
            .await
    }

    async fn list_provider_bindings(
        &self,
        context: MemoryBackendRequestContext,
        query: ListAdminResourcesQuery,
    ) -> MemoryServiceResult<MemoryProviderBindingList> {
        self.backend_list_provider_bindings(context, query).await
    }

    async fn create_provider_binding(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryProviderBindingRequest,
    ) -> MemoryServiceResult<MemoryProviderBinding> {
        self.backend_create_provider_binding(context, request).await
    }

    async fn update_provider_binding(
        &self,
        context: MemoryBackendRequestContext,
        binding_id: u64,
        request: MemoryProviderBindingRequest,
    ) -> MemoryServiceResult<MemoryProviderBinding> {
        self.backend_update_provider_binding(context, binding_id, request)
            .await
    }

    async fn list_eval_runs(
        &self,
        context: MemoryBackendRequestContext,
        query: ListAdminResourcesQuery,
    ) -> MemoryServiceResult<MemoryEvalRunList> {
        self.backend_list_eval_runs(context, query).await
    }

    async fn create_eval_run(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryEvalRunRequest,
    ) -> MemoryServiceResult<MemoryEvalRun> {
        self.backend_create_eval_run(context, request).await
    }

    async fn retrieve_eval_run(
        &self,
        context: MemoryBackendRequestContext,
        eval_run_id: u64,
    ) -> MemoryServiceResult<MemoryEvalRun> {
        self.backend_retrieve_eval_run(context, eval_run_id).await
    }

    async fn create_retention_job(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryRetentionJobRequest,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_create_retention_job(context, request).await
    }

    async fn list_retention_jobs(
        &self,
        context: MemoryBackendRequestContext,
        query: ListJobsQuery,
    ) -> MemoryServiceResult<MemoryLearningJobList> {
        self.backend_list_governance_learning_jobs(context, query, "retention_job")
            .await
    }

    async fn retrieve_retention_job(
        &self,
        context: MemoryBackendRequestContext,
        retention_job_id: u64,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_retrieve_retention_job(context, retention_job_id)
            .await
    }

    async fn create_migration_job(
        &self,
        context: MemoryBackendRequestContext,
        request: MemoryMigrationJobRequest,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_create_migration_job(context, request).await
    }

    async fn list_migration_jobs(
        &self,
        context: MemoryBackendRequestContext,
        query: ListJobsQuery,
    ) -> MemoryServiceResult<MemoryLearningJobList> {
        self.backend_list_governance_learning_jobs(context, query, "migration_job")
            .await
    }

    async fn retrieve_migration_job(
        &self,
        context: MemoryBackendRequestContext,
        migration_job_id: u64,
    ) -> MemoryServiceResult<MemoryLearningJob> {
        self.backend_retrieve_migration_job(context, migration_job_id)
            .await
    }
}

fn map_audit_log(row: NativeSqlAuditLogRow) -> MemoryServiceResult<MemoryAuditLog> {
    Ok(MemoryAuditLog {
        audit_log_id: platform::parse_required_numeric_id(&row.audit_id, "auditLogId")?,
        actor_type: row.actor_type,
        actor_id: row.actor_id,
        action: row.action,
        resource_type: row.resource_type,
        resource_id: Some(row.resource_id),
        trace_id: row.trace_id,
        result: row.result,
        reason: row.reason,
        metadata: row
            .metadata_json
            .as_deref()
            .and_then(|value| serde_json::from_str(value).ok()),
        created_at: row.created_at,
    })
}

const ABSOLUTE_MAX_EXPORT_BYTES: usize = 256 * 1024 * 1024;

/// Inline exports are encoded in and streamed from the API process itself, so
/// their configured cap is additionally clamped to this tighter absolute
/// ceiling regardless of the environment value; only drive uploads may use the
/// full 256 MiB budget.
const INLINE_ABSOLUTE_MAX_EXPORT_BYTES: usize = 32 * 1024 * 1024;

fn export_payload_byte_limit(drive_export: bool) -> usize {
    let (key, default, absolute_max) = if drive_export {
        (
            "SDKWORK_MEMORY_DRIVE_EXPORT_MAX_BYTES",
            64 * 1024 * 1024,
            ABSOLUTE_MAX_EXPORT_BYTES,
        )
    } else {
        (
            "SDKWORK_MEMORY_INLINE_EXPORT_MAX_BYTES",
            4 * 1024 * 1024,
            INLINE_ABSOLUTE_MAX_EXPORT_BYTES,
        )
    };
    std::env::var(key)
        .ok()
        .and_then(|value| sdkwork_utils_rust::parse_int(&value))
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(default)
        .clamp(1_024, absolute_max)
}

struct ExportSizeGuard {
    bytes: Vec<u8>,
    max_bytes: usize,
    #[allow(dead_code)]
    limit: usize,
}

impl std::io::Write for ExportSizeGuard {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len().saturating_add(buffer.len()) > self.max_bytes {
            return Err(std::io::Error::other("export payload byte limit exceeded"));
        }
        self.bytes.extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn export_content_type(format: &str) -> String {
    match format.trim().to_ascii_lowercase().as_str() {
        "json" => "application/json".to_string(),
        "jsonl" => "application/x-ndjson".to_string(),
        "markdown" => "text/markdown".to_string(),
        other => format!("application/{other}"),
    }
}

fn export_file_name(job_id: u64, format: &str) -> String {
    let normalized = format.trim().to_ascii_lowercase();
    let extension = match normalized.as_str() {
        "json" => "json",
        "jsonl" => "jsonl",
        "markdown" => "md",
        other => other,
    };
    format!("memory-export-{job_id}.{extension}")
}
