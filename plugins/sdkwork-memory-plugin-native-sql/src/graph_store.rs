//! Graph entity and edge store methods for commercial memory management.

use crate::sqlx_compat as sqlx;
use sdkwork_memory_spi::{
    CreateGraphEdgeCommand, CreateGraphEntityCommand, DeleteGraphEdgeCommand, EntityMemoryLink,
    GraphEdgeRecord, GraphEntityRecord, ListGraphEdgesQuery, ListGraphEntitiesQuery,
    MemoryGraphPort, MemoryMutationJournal, MemoryScopeContext, MemorySensitivityReadScope,
    RetrieveGraphEdgeQuery, RetrieveGraphEntityQuery, UpdateGraphEdgeCommand,
    UpdateGraphEntityCommand,
};
use sdkwork_utils_rust::MAX_LIST_PAGE_SIZE;
use sqlx::Row;

use crate::store::{now_text, NativeSqlMemoryStore, NativeSqlStoreError};

/// Upper bound on the joined rows one entity-link lookup may return.
///
/// Entity boosting consumes the pairs as best-effort ranking evidence, so a
/// memory with an extreme edge count is truncated rather than allowed to widen
/// the join without bound; the `ORDER BY e.id` keeps the truncation stable
/// across calls.
pub const MAX_ENTITY_LINK_RESULTS: i64 = 1000;

#[derive(Debug, Clone)]
pub struct NativeSqlEntityRow {
    pub id: i64,
    pub uuid: String,
    pub tenant_id: i64,
    pub space_id: i64,
    pub entity_type: String,
    pub canonical_name: String,
    pub aliases_json: Option<String>,
    pub attributes_json: Option<String>,
    pub sensitivity_level: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub version: i64,
}

#[derive(Debug, Clone)]
pub struct NativeSqlEdgeRow {
    pub id: i64,
    pub uuid: String,
    pub tenant_id: i64,
    pub space_id: i64,
    pub source_entity_id: i64,
    pub target_entity_id: i64,
    pub source_entity_uuid: String,
    pub target_entity_uuid: String,
    pub relation_type: String,
    pub source_memory_uuid: Option<String>,
    pub weight: Option<f64>,
    pub status: String,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub metadata_json: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub version: i64,
}

/// One entity-to-memory provenance link, flattened for retrieval ranking:
/// each edge endpoint contributes its own (entity name, provenance memory)
/// pair. `entity_name` is the canonical name; matching happens on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeSqlEntityMemoryLink {
    pub entity_name: String,
    pub memory_id: String,
}

pub struct InsertEntityCommand<'a> {
    pub id: i64,
    pub uuid: &'a str,
    pub tenant_id: i64,
    pub space_id: i64,
    pub entity_type: &'a str,
    pub canonical_name: &'a str,
    pub aliases_json: Option<&'a str>,
    pub attributes_json: Option<&'a str>,
    pub sensitivity_level: &'a str,
}

pub struct UpdateEntityCommand<'a> {
    pub canonical_name: Option<&'a str>,
    pub aliases_json: Option<&'a str>,
    pub attributes_json: Option<&'a str>,
    pub sensitivity_level: Option<&'a str>,
    pub status: Option<&'a str>,
}

pub struct InsertEdgeCommand<'a> {
    pub id: i64,
    pub uuid: &'a str,
    pub tenant_id: i64,
    pub space_id: i64,
    pub source_entity_id: i64,
    pub target_entity_id: i64,
    pub relation_type: &'a str,
    /// Internal `ai_record.id` of the canonical memory evidencing this edge;
    /// persisted into `ai_edge.source_memory_id` so deleting that memory can
    /// clear exactly the edges it supported.
    pub source_record_id: Option<i64>,
    pub weight: Option<f64>,
    pub valid_from: Option<&'a str>,
    pub valid_to: Option<&'a str>,
    pub metadata_json: Option<&'a str>,
}

pub struct UpdateEdgeCommand<'a> {
    pub relation_type: Option<&'a str>,
    pub weight: Option<f64>,
    pub status: Option<&'a str>,
    pub valid_from: Option<&'a str>,
    pub valid_to: Option<&'a str>,
    pub metadata_json: Option<&'a str>,
}

impl NativeSqlMemoryStore {
    pub async fn insert_entity_with_journal(
        &self,
        cmd: InsertEntityCommand<'_>,
        scope: &MemoryScopeContext,
        journal: &MemoryMutationJournal,
    ) -> Result<(), NativeSqlStoreError> {
        validate_graph_journal(cmd.uuid, scope, cmd.tenant_id, Some(cmd.space_id), journal)?;
        let now = now_text();
        let mut tx = self.begin_tx().await?;
        sqlx::query(
            r#"
            INSERT INTO ai_entity (
              id, uuid, tenant_id, organization_id, space_id, entity_type, canonical_name,
              aliases_json, attributes_json, sensitivity_level, status,
              created_at, updated_at, version
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, 1)
            "#,
        )
        .bind(cmd.id)
        .bind(cmd.uuid)
        .bind(cmd.tenant_id)
        .bind(scope.organization_id.unwrap_or(0))
        .bind(cmd.space_id)
        .bind(cmd.entity_type)
        .bind(cmd.canonical_name)
        .bind(cmd.aliases_json)
        .bind(cmd.attributes_json)
        .bind(cmd.sensitivity_level)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        crate::canonical_data::append_journal_on_tx(self, &mut tx, scope, journal).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn update_entity_with_journal(
        &self,
        tenant_id: i64,
        entity_uuid: &str,
        cmd: UpdateEntityCommand<'_>,
        scope: &MemoryScopeContext,
        journal: &MemoryMutationJournal,
    ) -> Result<bool, NativeSqlStoreError> {
        validate_graph_journal(entity_uuid, scope, tenant_id, None, journal)?;
        let now = now_text();
        let mut tx = self.begin_tx().await?;
        let result = sqlx::query(
            r#"
            UPDATE ai_entity
            SET canonical_name = COALESCE(?, canonical_name),
                aliases_json = COALESCE(?, aliases_json),
                attributes_json = COALESCE(?, attributes_json),
                sensitivity_level = COALESCE(?, sensitivity_level),
                status = COALESCE(?, status),
                updated_at = ?,
                version = version + 1
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(cmd.canonical_name)
        .bind(cmd.aliases_json)
        .bind(cmd.attributes_json)
        .bind(cmd.sensitivity_level)
        .bind(cmd.status)
        .bind(&now)
        .bind(tenant_id)
        .bind(scope.organization_id.unwrap_or(0))
        .bind(entity_uuid)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() > 0 {
            crate::canonical_data::append_journal_on_tx(self, &mut tx, scope, journal).await?;
        }
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn insert_edge_with_journal(
        &self,
        cmd: InsertEdgeCommand<'_>,
        scope: &MemoryScopeContext,
        journal: &MemoryMutationJournal,
    ) -> Result<(), NativeSqlStoreError> {
        validate_graph_journal(cmd.uuid, scope, cmd.tenant_id, Some(cmd.space_id), journal)?;
        let now = now_text();
        let mut tx = self.begin_tx().await?;
        sqlx::query(
            r#"
            INSERT INTO ai_edge (
              id, uuid, tenant_id, organization_id, space_id, source_entity_id, target_entity_id,
              relation_type, source_memory_id, weight, status, valid_from,
              valid_to, metadata_json,
              created_at, updated_at, version
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, ?, ?, ?, 1)
            "#,
        )
        .bind(cmd.id)
        .bind(cmd.uuid)
        .bind(cmd.tenant_id)
        .bind(scope.organization_id.unwrap_or(0))
        .bind(cmd.space_id)
        .bind(cmd.source_entity_id)
        .bind(cmd.target_entity_id)
        .bind(cmd.relation_type)
        .bind(cmd.source_record_id)
        .bind(cmd.weight)
        .bind(cmd.valid_from)
        .bind(cmd.valid_to)
        .bind(cmd.metadata_json)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        crate::canonical_data::append_journal_on_tx(self, &mut tx, scope, journal).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn update_edge_with_journal(
        &self,
        tenant_id: i64,
        edge_uuid: &str,
        cmd: UpdateEdgeCommand<'_>,
        scope: &MemoryScopeContext,
        journal: &MemoryMutationJournal,
    ) -> Result<bool, NativeSqlStoreError> {
        validate_graph_journal(edge_uuid, scope, tenant_id, None, journal)?;
        let now = now_text();
        let mut tx = self.begin_tx().await?;
        let result = sqlx::query(
            r#"
            UPDATE ai_edge
            SET relation_type = COALESCE(?, relation_type),
                weight = COALESCE(?, weight),
                status = COALESCE(?, status),
                valid_from = COALESCE(?, valid_from),
                valid_to = COALESCE(?, valid_to),
                metadata_json = COALESCE(?, metadata_json),
                updated_at = ?,
                version = version + 1
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(cmd.relation_type)
        .bind(cmd.weight)
        .bind(cmd.status)
        .bind(cmd.valid_from)
        .bind(cmd.valid_to)
        .bind(cmd.metadata_json)
        .bind(&now)
        .bind(tenant_id)
        .bind(scope.organization_id.unwrap_or(0))
        .bind(edge_uuid)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() > 0 {
            crate::canonical_data::append_journal_on_tx(self, &mut tx, scope, journal).await?;
        }
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_edge_with_journal(
        &self,
        tenant_id: i64,
        edge_uuid: &str,
        scope: &MemoryScopeContext,
        journal: &MemoryMutationJournal,
    ) -> Result<bool, NativeSqlStoreError> {
        validate_graph_journal(edge_uuid, scope, tenant_id, None, journal)?;
        let now = now_text();
        let mut tx = self.begin_tx().await?;
        let result = sqlx::query(
            r#"
            UPDATE ai_edge
            SET status = 'deleted', updated_at = ?, version = version + 1
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(&now)
        .bind(tenant_id)
        .bind(scope.organization_id.unwrap_or(0))
        .bind(edge_uuid)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() > 0 {
            crate::canonical_data::append_journal_on_tx(self, &mut tx, scope, journal).await?;
        }
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn resolve_entity_internal_id(
        &self,
        tenant_id: i64,
        organization_id: i64,
        entity_uuid: &str,
    ) -> Result<i64, NativeSqlStoreError> {
        self.resolve_entity_internal_id_in_space(tenant_id, organization_id, entity_uuid, None)
            .await
    }

    pub async fn resolve_entity_internal_id_in_space(
        &self,
        tenant_id: i64,
        organization_id: i64,
        entity_uuid: &str,
        expected_space_id: Option<i64>,
    ) -> Result<i64, NativeSqlStoreError> {
        let row = sqlx::query(
            r#"
            SELECT id, space_id
            FROM ai_entity
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(entity_uuid)
        .fetch_optional(self.pool())
        .await?;

        let Some(row) = row else {
            return Err(NativeSqlStoreError::InvariantViolation {
                message: format!("entity {entity_uuid} not found"),
            });
        };
        let entity_space_id: i64 = row.get("space_id");
        if let Some(expected) = expected_space_id {
            if entity_space_id != expected {
                return Err(NativeSqlStoreError::InvariantViolation {
                    message: format!("entity {entity_uuid} does not belong to space {expected}"),
                });
            }
        }
        Ok(row.get("id"))
    }

    pub async fn insert_entity(
        &self,
        organization_id: i64,
        cmd: InsertEntityCommand<'_>,
    ) -> Result<(), NativeSqlStoreError> {
        let now = now_text();
        sqlx::query(
            r#"
            INSERT INTO ai_entity (
              id, uuid, tenant_id, organization_id, space_id, entity_type, canonical_name,
              aliases_json, attributes_json, sensitivity_level, status,
              created_at, updated_at, version
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, 1)
            "#,
        )
        .bind(cmd.id)
        .bind(cmd.uuid)
        .bind(cmd.tenant_id)
        .bind(organization_id)
        .bind(cmd.space_id)
        .bind(cmd.entity_type)
        .bind(cmd.canonical_name)
        .bind(cmd.aliases_json)
        .bind(cmd.attributes_json)
        .bind(cmd.sensitivity_level)
        .bind(&now)
        .bind(&now)
        .execute(self.pool())
        .await?;
        Ok(())
    }

    pub async fn retrieve_entity(
        &self,
        tenant_id: i64,
        organization_id: i64,
        entity_uuid: &str,
    ) -> Result<Option<NativeSqlEntityRow>, NativeSqlStoreError> {
        let row = sqlx::query(
            r#"
            SELECT id, uuid, tenant_id, space_id, entity_type, canonical_name,
                   aliases_json, attributes_json, sensitivity_level, status,
                   created_at, updated_at, version
            FROM ai_entity
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(entity_uuid)
        .fetch_optional(self.pool())
        .await?;
        Ok(row.map(map_entity_row))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn list_entities(
        &self,
        tenant_id: i64,
        organization_id: i64,
        space_id: Option<i64>,
        entity_type: Option<&str>,
        status: Option<&str>,
        cursor: Option<&str>,
        page_size: i32,
        sensitivity_read_scope: i32,
    ) -> Result<Vec<NativeSqlEntityRow>, NativeSqlStoreError> {
        let limit = page_size.clamp(1, MAX_LIST_PAGE_SIZE) + 1;
        let cursor = cursor.unwrap_or("");
        let status_filter = status.unwrap_or("active");
        let sensitivity_read_scope = sensitivity_read_scope.clamp(
            crate::store::SENSITIVITY_READ_PUBLIC,
            crate::store::SENSITIVITY_READ_OWNER,
        );
        let sensitivity_sql = crate::store::sensitivity_level_filter_sql("e");
        let sql = format!(
            r#"
            SELECT id, uuid, tenant_id, space_id, entity_type, canonical_name,
                   aliases_json, attributes_json, sensitivity_level, status,
                   created_at, updated_at, version
            FROM ai_entity e
            WHERE tenant_id = ?
              AND organization_id = ?
              AND status <> 'deleted'
              AND (? IS NULL OR space_id = ?)
              AND (? IS NULL OR entity_type = ?)
              AND (? = 'all' OR status = ?)
              AND (
                ? = ''
                OR (e.created_at, e.id) < (
                  SELECT e2.created_at, e2.id
                  FROM ai_entity e2
                  WHERE e2.tenant_id = e.tenant_id AND e2.organization_id = e.organization_id
                    AND e2.uuid = ?
                )
              )
              {sensitivity_sql}
            ORDER BY e.created_at DESC, e.id DESC
            LIMIT ?
            "#
        );
        let rows = sqlx::query(&sql)
            .bind(tenant_id)
            .bind(organization_id)
            .bind(space_id)
            .bind(space_id)
            .bind(entity_type)
            .bind(entity_type)
            .bind(status_filter)
            .bind(status_filter)
            .bind(cursor)
            .bind(cursor)
            .bind(sensitivity_read_scope)
            .bind(sensitivity_read_scope)
            .bind(limit)
            .fetch_all(self.pool())
            .await?;
        Ok(rows.into_iter().map(map_entity_row).collect())
    }

    pub async fn update_entity(
        &self,
        tenant_id: i64,
        organization_id: i64,
        entity_uuid: &str,
        cmd: UpdateEntityCommand<'_>,
    ) -> Result<bool, NativeSqlStoreError> {
        let now = now_text();
        let result = sqlx::query(
            r#"
            UPDATE ai_entity
            SET canonical_name = COALESCE(?, canonical_name),
                aliases_json = COALESCE(?, aliases_json),
                attributes_json = COALESCE(?, attributes_json),
                sensitivity_level = COALESCE(?, sensitivity_level),
                status = COALESCE(?, status),
                updated_at = ?,
                version = version + 1
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(cmd.canonical_name)
        .bind(cmd.aliases_json)
        .bind(cmd.attributes_json)
        .bind(cmd.sensitivity_level)
        .bind(cmd.status)
        .bind(&now)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(entity_uuid)
        .execute(self.pool())
        .await?;
        Ok(result.rows_affected() > 0)
    }

    /// Entity-link pairs narrowed to the given memory ids. The id list comes
    /// from the retrieval candidate pool, so the join stays bounded by the
    /// pool instead of scanning every edge in the space; placeholders are
    /// bound parameters, never interpolated values.
    ///
    /// The join is additionally capped at [`MAX_ENTITY_LINK_RESULTS`] rows so a
    /// memory with an extreme edge count cannot widen the query unboundedly.
    /// Entity boosting is best-effort ranking evidence: truncating the link
    /// list only shrinks the boost contribution and never changes which
    /// memories are candidates, so over-limit truncation is safe.
    pub async fn list_entity_memory_links_for_memories(
        &self,
        tenant_id: i64,
        space_id: i64,
        memory_ids: &[String],
    ) -> Result<Vec<NativeSqlEntityMemoryLink>, NativeSqlStoreError> {
        if memory_ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["?"; memory_ids.len()].join(", ");
        let sql = format!(
            r#"
            SELECT src.canonical_name AS src_name,
                   tgt.canonical_name AS tgt_name,
                   r.uuid             AS memory_uuid
            FROM ai_edge e
            JOIN ai_entity src
              ON src.id = e.source_entity_id AND src.tenant_id = e.tenant_id
            JOIN ai_entity tgt
              ON tgt.id = e.target_entity_id AND tgt.tenant_id = e.tenant_id
            JOIN ai_record r
              ON r.tenant_id = e.tenant_id
             AND r.id = e.source_memory_id
             AND r.uuid IN ({placeholders})
            WHERE e.tenant_id = ? AND e.space_id = ? AND e.status <> 'deleted'
            ORDER BY e.id ASC
            LIMIT {MAX_ENTITY_LINK_RESULTS}
            "#
        );
        let mut query = sqlx::query(&sql);
        for memory_id in memory_ids {
            query = query.bind(memory_id);
        }
        query = query.bind(tenant_id).bind(space_id);
        let rows = query.fetch_all(self.pool()).await?;
        Ok(Self::entity_links_from_rows(rows))
    }

    fn entity_links_from_rows(rows: Vec<sqlx::any::AnyRow>) -> Vec<NativeSqlEntityMemoryLink> {
        let mut links = Vec::with_capacity(rows.len() * 2);
        for row in rows {
            let memory_id: String = row.get("memory_uuid");
            links.push(NativeSqlEntityMemoryLink {
                entity_name: row.get("src_name"),
                memory_id: memory_id.clone(),
            });
            links.push(NativeSqlEntityMemoryLink {
                entity_name: row.get("tgt_name"),
                memory_id,
            });
        }
        links
    }

    pub async fn insert_edge(
        &self,
        organization_id: i64,
        cmd: InsertEdgeCommand<'_>,
    ) -> Result<(), NativeSqlStoreError> {
        let now = now_text();
        sqlx::query(
            r#"
            INSERT INTO ai_edge (
              id, uuid, tenant_id, organization_id, space_id, source_entity_id, target_entity_id,
              relation_type, source_memory_id, weight, status, valid_from,
              valid_to, metadata_json,
              created_at, updated_at, version
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, ?, ?, ?, 1)
            "#,
        )
        .bind(cmd.id)
        .bind(cmd.uuid)
        .bind(cmd.tenant_id)
        .bind(organization_id)
        .bind(cmd.space_id)
        .bind(cmd.source_entity_id)
        .bind(cmd.target_entity_id)
        .bind(cmd.relation_type)
        .bind(cmd.source_record_id)
        .bind(cmd.weight)
        .bind(cmd.valid_from)
        .bind(cmd.valid_to)
        .bind(cmd.metadata_json)
        .bind(&now)
        .bind(&now)
        .execute(self.pool())
        .await?;
        Ok(())
    }

    pub async fn retrieve_edge(
        &self,
        tenant_id: i64,
        organization_id: i64,
        edge_uuid: &str,
    ) -> Result<Option<NativeSqlEdgeRow>, NativeSqlStoreError> {
        let row = sqlx::query(
            r#"
            SELECT
              edge.id,
              edge.uuid,
              edge.tenant_id,
              edge.space_id,
              edge.source_entity_id,
              edge.target_entity_id,
              source_entity.uuid AS source_entity_uuid,
              target_entity.uuid AS target_entity_uuid,
              edge.relation_type,
              provenance.uuid AS source_memory_uuid,
              edge.weight,
              edge.status,
              edge.valid_from,
              edge.valid_to,
              edge.metadata_json,
              edge.created_at,
              edge.updated_at,
              edge.version
            FROM ai_edge edge
            JOIN ai_entity source_entity
              ON source_entity.id = edge.source_entity_id
             AND source_entity.tenant_id = edge.tenant_id
            JOIN ai_entity target_entity
              ON target_entity.id = edge.target_entity_id
             AND target_entity.tenant_id = edge.tenant_id
            LEFT JOIN ai_record provenance
              ON provenance.id = edge.source_memory_id
             AND provenance.tenant_id = edge.tenant_id
            WHERE edge.tenant_id = ? AND edge.organization_id = ? AND edge.uuid = ?
              AND edge.status <> 'deleted'
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(edge_uuid)
        .fetch_optional(self.pool())
        .await?;
        Ok(row.map(map_edge_row))
    }

    pub async fn list_edges(
        &self,
        tenant_id: i64,
        organization_id: i64,
        space_id: Option<i64>,
        relation_type: Option<&str>,
        source_entity_uuid: Option<&str>,
        cursor: Option<&str>,
        page_size: i32,
    ) -> Result<Vec<NativeSqlEdgeRow>, NativeSqlStoreError> {
        let limit = page_size.clamp(1, MAX_LIST_PAGE_SIZE) + 1;
        let cursor = cursor.unwrap_or("");
        let rows = sqlx::query(
            r#"
            SELECT
              edge.id,
              edge.uuid,
              edge.tenant_id,
              edge.space_id,
              edge.source_entity_id,
              edge.target_entity_id,
              source_entity.uuid AS source_entity_uuid,
              target_entity.uuid AS target_entity_uuid,
              edge.relation_type,
              provenance.uuid AS source_memory_uuid,
              edge.weight,
              edge.status,
              edge.valid_from,
              edge.valid_to,
              edge.metadata_json,
              edge.created_at,
              edge.updated_at,
              edge.version
            FROM ai_edge edge
            JOIN ai_entity source_entity
              ON source_entity.id = edge.source_entity_id
             AND source_entity.tenant_id = edge.tenant_id
            JOIN ai_entity target_entity
              ON target_entity.id = edge.target_entity_id
             AND target_entity.tenant_id = edge.tenant_id
            LEFT JOIN ai_record provenance
              ON provenance.id = edge.source_memory_id
             AND provenance.tenant_id = edge.tenant_id
            WHERE edge.tenant_id = ?
              AND edge.organization_id = ?
              AND edge.status <> 'deleted'
              AND (? IS NULL OR edge.space_id = ?)
              AND (? IS NULL OR edge.relation_type = ?)
              AND (? IS NULL OR source_entity.uuid = ?)
              AND (
                ? = ''
                OR (edge.created_at, edge.id) < (
                  SELECT cursor_edge.created_at, cursor_edge.id
                  FROM ai_edge cursor_edge
                  WHERE cursor_edge.tenant_id = edge.tenant_id
                    AND cursor_edge.organization_id = edge.organization_id
                    AND cursor_edge.uuid = ?
                )
              )
            ORDER BY edge.created_at DESC, edge.id DESC
            LIMIT ?
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(space_id)
        .bind(space_id)
        .bind(relation_type)
        .bind(relation_type)
        .bind(source_entity_uuid)
        .bind(source_entity_uuid)
        .bind(cursor)
        .bind(cursor)
        .bind(limit)
        .fetch_all(self.pool())
        .await?;
        Ok(rows.into_iter().map(map_edge_row).collect())
    }

    pub async fn update_edge(
        &self,
        tenant_id: i64,
        organization_id: i64,
        edge_uuid: &str,
        cmd: UpdateEdgeCommand<'_>,
    ) -> Result<bool, NativeSqlStoreError> {
        let now = now_text();
        let result = sqlx::query(
            r#"
            UPDATE ai_edge
            SET relation_type = COALESCE(?, relation_type),
                weight = COALESCE(?, weight),
                status = COALESCE(?, status),
                valid_from = COALESCE(?, valid_from),
                valid_to = COALESCE(?, valid_to),
                metadata_json = COALESCE(?, metadata_json),
                updated_at = ?,
                version = version + 1
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(cmd.relation_type)
        .bind(cmd.weight)
        .bind(cmd.status)
        .bind(cmd.valid_from)
        .bind(cmd.valid_to)
        .bind(cmd.metadata_json)
        .bind(&now)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(edge_uuid)
        .execute(self.pool())
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_edge(
        &self,
        tenant_id: i64,
        organization_id: i64,
        edge_uuid: &str,
    ) -> Result<bool, NativeSqlStoreError> {
        let now = now_text();
        let result = sqlx::query(
            r#"
            UPDATE ai_edge
            SET status = 'deleted', updated_at = ?, version = version + 1
            WHERE tenant_id = ? AND organization_id = ? AND uuid = ? AND status <> 'deleted'
            "#,
        )
        .bind(&now)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(edge_uuid)
        .execute(self.pool())
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn count_entities_for_tenant(
        &self,
        tenant_id: i64,
    ) -> Result<i64, NativeSqlStoreError> {
        let row = sqlx::query(
            r#"
            SELECT COUNT(*) AS total
            FROM ai_entity
            WHERE tenant_id = ? AND status <> 'deleted'
            "#,
        )
        .bind(tenant_id)
        .fetch_one(self.pool())
        .await?;
        Ok(row.get("total"))
    }

    pub async fn count_edges_for_tenant(&self, tenant_id: i64) -> Result<i64, NativeSqlStoreError> {
        let row = sqlx::query(
            r#"
            SELECT COUNT(*) AS total
            FROM ai_edge
            WHERE tenant_id = ? AND status <> 'deleted'
            "#,
        )
        .bind(tenant_id)
        .fetch_one(self.pool())
        .await?;
        Ok(row.get("total"))
    }
}

fn validate_graph_journal(
    resource_id: &str,
    scope: &MemoryScopeContext,
    tenant_id: i64,
    space_id: Option<i64>,
    journal: &MemoryMutationJournal,
) -> Result<(), NativeSqlStoreError> {
    if scope.tenant_id != tenant_id
        || space_id.is_some_and(|space_id| scope.space_id != space_id)
        || journal.aggregate_id != resource_id
        || journal.audit_resource_id != resource_id
    {
        return Err(NativeSqlStoreError::InvariantViolation {
            message: "graph mutation journal scope and resource must match the business row"
                .to_string(),
        });
    }
    Ok(())
}

fn map_entity_row(row: sqlx::any::AnyRow) -> NativeSqlEntityRow {
    NativeSqlEntityRow {
        id: row.get("id"),
        uuid: row.get("uuid"),
        tenant_id: row.get("tenant_id"),
        space_id: row.get("space_id"),
        entity_type: row.get("entity_type"),
        canonical_name: row.get("canonical_name"),
        aliases_json: row.get("aliases_json"),
        attributes_json: row.get("attributes_json"),
        sensitivity_level: row.get("sensitivity_level"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}

fn map_edge_row(row: sqlx::any::AnyRow) -> NativeSqlEdgeRow {
    NativeSqlEdgeRow {
        id: row.get("id"),
        uuid: row.get("uuid"),
        tenant_id: row.get("tenant_id"),
        space_id: row.get("space_id"),
        source_entity_id: row.get("source_entity_id"),
        target_entity_id: row.get("target_entity_id"),
        source_entity_uuid: row.get("source_entity_uuid"),
        target_entity_uuid: row.get("target_entity_uuid"),
        relation_type: row.get("relation_type"),
        source_memory_uuid: row.try_get("source_memory_uuid").ok(),
        weight: row.get("weight"),
        status: row.get("status"),
        valid_from: row.get("valid_from"),
        valid_to: row.get("valid_to"),
        metadata_json: row.get("metadata_json"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}

/// Map the SPI read-scope enum onto the store numeric sensitivity tiers.
fn sensitivity_scope_to_i32(scope: MemorySensitivityReadScope) -> i32 {
    match scope {
        MemorySensitivityReadScope::Public => crate::store::SENSITIVITY_READ_PUBLIC,
        MemorySensitivityReadScope::Elevated => crate::store::SENSITIVITY_READ_ELEVATED,
        MemorySensitivityReadScope::Owner => crate::store::SENSITIVITY_READ_OWNER,
    }
}

fn graph_entity_record(row: NativeSqlEntityRow) -> GraphEntityRecord {
    GraphEntityRecord {
        tenant_id: row.tenant_id,
        space_id: row.space_id,
        entity_id: row.uuid,
        entity_type: row.entity_type,
        canonical_name: row.canonical_name,
        aliases_json: row.aliases_json,
        attributes_json: row.attributes_json,
        sensitivity_level: row.sensitivity_level,
        status: row.status,
        created_at: row.created_at,
        updated_at: row.updated_at,
        version: row.version,
    }
}

fn graph_edge_record(row: NativeSqlEdgeRow) -> GraphEdgeRecord {
    GraphEdgeRecord {
        tenant_id: row.tenant_id,
        space_id: row.space_id,
        edge_id: row.uuid,
        source_entity_id: row.source_entity_uuid,
        target_entity_id: row.target_entity_uuid,
        relation_type: row.relation_type,
        source_memory_id: row.source_memory_uuid,
        weight: row.weight,
        status: row.status,
        valid_from: row.valid_from,
        valid_to: row.valid_to,
        metadata_json: row.metadata_json,
        created_at: row.created_at,
        updated_at: row.updated_at,
        version: row.version,
    }
}

#[async_trait::async_trait]
impl MemoryGraphPort for NativeSqlMemoryStore {
    async fn create_entity(
        &self,
        command: CreateGraphEntityCommand,
    ) -> sdkwork_memory_spi::MemorySpiResult<()> {
        let journal = command.journal;
        self.insert_entity_with_journal(
            InsertEntityCommand {
                id: self
                    .next_row_id()
                    .map_err(|err| crate::store::port_error("MemoryGraphPort", err))?,
                uuid: &command.entity_id,
                tenant_id: command.scope.tenant_id,
                space_id: command.scope.space_id,
                entity_type: &command.entity_type,
                canonical_name: &command.canonical_name,
                aliases_json: command.aliases_json.as_deref(),
                attributes_json: command.attributes_json.as_deref(),
                sensitivity_level: &command.sensitivity_level,
            },
            &command.scope,
            &journal,
        )
        .await
        .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn update_entity(
        &self,
        command: UpdateGraphEntityCommand,
    ) -> sdkwork_memory_spi::MemorySpiResult<bool> {
        let journal = command.journal;
        self.update_entity_with_journal(
            command.scope.tenant_id,
            &command.entity_id,
            UpdateEntityCommand {
                canonical_name: command.canonical_name.as_deref(),
                aliases_json: command.aliases_json.as_deref(),
                attributes_json: command.attributes_json.as_deref(),
                sensitivity_level: command.sensitivity_level.as_deref(),
                status: command.status.as_deref(),
            },
            &command.scope,
            &journal,
        )
        .await
        .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn retrieve_entity(
        &self,
        query: RetrieveGraphEntityQuery,
    ) -> sdkwork_memory_spi::MemorySpiResult<Option<GraphEntityRecord>> {
        self.retrieve_entity(query.tenant_id, query.organization_id, &query.entity_id)
            .await
            .map(|row| row.map(graph_entity_record))
            .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn list_entities(
        &self,
        query: ListGraphEntitiesQuery,
    ) -> sdkwork_memory_spi::MemorySpiResult<Vec<GraphEntityRecord>> {
        self.list_entities(
            query.tenant_id,
            query.organization_id,
            query.space_id,
            query.entity_type.as_deref(),
            query.status.as_deref(),
            query.cursor.as_deref(),
            query.page_size,
            sensitivity_scope_to_i32(query.sensitivity_read_scope),
        )
        .await
        .map(|rows| rows.into_iter().map(graph_entity_record).collect())
        .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn count_entities_for_tenant(
        &self,
        tenant_id: i64,
    ) -> sdkwork_memory_spi::MemorySpiResult<i64> {
        self.count_entities_for_tenant(tenant_id)
            .await
            .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn create_edge(
        &self,
        command: CreateGraphEdgeCommand,
    ) -> sdkwork_memory_spi::MemorySpiResult<()> {
        let scope = command.scope.clone();
        let source_entity_id = self
            .resolve_entity_internal_id_in_space(
                command.scope.tenant_id,
                command.scope.organization_id.unwrap_or(0),
                &command.source_entity_id,
                Some(command.scope.space_id),
            )
            .await
            .map_err(|err| crate::store::port_error("MemoryGraphPort", err))?;
        let target_entity_id = self
            .resolve_entity_internal_id_in_space(
                command.scope.tenant_id,
                command.scope.organization_id.unwrap_or(0),
                &command.target_entity_id,
                Some(command.scope.space_id),
            )
            .await
            .map_err(|err| crate::store::port_error("MemoryGraphPort", err))?;
        let source_record_id = match command.source_memory_id.as_deref() {
            None => None,
            Some(memory_uuid) => Some(
                self.lookup_record_row_id(&scope, memory_uuid)
                    .await
                    .map_err(|err| crate::store::port_error("MemoryGraphPort", err))?
                    .ok_or_else(|| {
                        crate::store::port_error(
                            "MemoryGraphPort",
                            NativeSqlStoreError::InvariantViolation {
                                message: format!("provenance memory {memory_uuid} not found"),
                            },
                        )
                    })?,
            ),
        };
        let journal = command.journal;
        self.insert_edge_with_journal(
            InsertEdgeCommand {
                id: self
                    .next_row_id()
                    .map_err(|err| crate::store::port_error("MemoryGraphPort", err))?,
                uuid: &command.edge_id,
                tenant_id: command.scope.tenant_id,
                space_id: command.scope.space_id,
                source_entity_id,
                target_entity_id,
                relation_type: &command.relation_type,
                source_record_id,
                weight: command.weight,
                valid_from: command.valid_from.as_deref(),
                valid_to: command.valid_to.as_deref(),
                metadata_json: command.metadata_json.as_deref(),
            },
            &scope,
            &journal,
        )
        .await
        .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn update_edge(
        &self,
        command: UpdateGraphEdgeCommand,
    ) -> sdkwork_memory_spi::MemorySpiResult<bool> {
        let journal = command.journal;
        self.update_edge_with_journal(
            command.scope.tenant_id,
            &command.edge_id,
            UpdateEdgeCommand {
                relation_type: command.relation_type.as_deref(),
                weight: command.weight,
                status: command.status.as_deref(),
                valid_from: command.valid_from.as_deref(),
                valid_to: command.valid_to.as_deref(),
                metadata_json: command.metadata_json.as_deref(),
            },
            &command.scope,
            &journal,
        )
        .await
        .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn delete_edge(
        &self,
        command: DeleteGraphEdgeCommand,
    ) -> sdkwork_memory_spi::MemorySpiResult<()> {
        let journal = command.journal;
        self.delete_edge_with_journal(
            command.scope.tenant_id,
            &command.edge_id,
            &command.scope,
            &journal,
        )
        .await
        .map(|_deleted| ())
        .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn retrieve_edge(
        &self,
        query: RetrieveGraphEdgeQuery,
    ) -> sdkwork_memory_spi::MemorySpiResult<Option<GraphEdgeRecord>> {
        self.retrieve_edge(query.tenant_id, query.organization_id, &query.edge_id)
            .await
            .map(|row| row.map(graph_edge_record))
            .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn list_edges(
        &self,
        query: ListGraphEdgesQuery,
    ) -> sdkwork_memory_spi::MemorySpiResult<Vec<GraphEdgeRecord>> {
        self.list_edges(
            query.tenant_id,
            query.organization_id,
            query.space_id,
            query.relation_type.as_deref(),
            query.source_entity_id.as_deref(),
            query.cursor.as_deref(),
            query.page_size,
        )
        .await
        .map(|rows| rows.into_iter().map(graph_edge_record).collect())
        .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn count_edges_for_tenant(
        &self,
        tenant_id: i64,
    ) -> sdkwork_memory_spi::MemorySpiResult<i64> {
        self.count_edges_for_tenant(tenant_id)
            .await
            .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }

    async fn entity_memory_links(
        &self,
        scope: MemoryScopeContext,
        memory_ids: &[String],
    ) -> sdkwork_memory_spi::MemorySpiResult<Vec<EntityMemoryLink>> {
        self.list_entity_memory_links_for_memories(scope.tenant_id, scope.space_id, memory_ids)
            .await
            .map(|links| {
                links
                    .into_iter()
                    .map(|link| EntityMemoryLink {
                        entity_name: link.entity_name,
                        memory_id: link.memory_id,
                    })
                    .collect()
            })
            .map_err(|err| crate::store::port_error("MemoryGraphPort", err))
    }
}
