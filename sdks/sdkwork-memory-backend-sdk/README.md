# SDKWork Memory Backend API SDK

This is the SDK family root for the `sdkwork-memory-backend-api` OpenAPI authority.

- SDK family: `sdkwork-memory-backend-sdk`
- API authority: `sdkwork-memory-backend-api`
- API prefix: `/backend/v3/api`
- Owner: `sdkwork-memory`
- Standard profile: `sdkwork-v3`
- Authority OpenAPI: `openapi/memory-backend-api.openapi.json`
- Declared generated client: `SdkworkMemoryBackendClient`

Generated transport output, when materialized, belongs under:

- `sdkwork-memory-backend-sdk-typescript/generated/server-openapi`

Generated files must not be hand-edited. Fix OpenAPI, route manifests, generator input, or approved composed facades, then regenerate with the canonical SDKWork generator.

Credential mode:

- Open API SDKs use an API key credential provider for protected operations.
- App and backend SDKs use SDKWork dual-token credential injection.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=4e7df7b5bd88a33bd16526c8c4d9d9e0b0aea795f01fa5caa42001cc7225ec14 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Memory Backend API SDK |
| SDK family | `sdkwork-memory-backend-sdk` |
| SDK owner | `sdkwork-memory` |
| API authority | `sdkwork-memory-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkMemoryBackendClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `memory.spaces` | `list` | `GET /backend/v3/api/memory/spaces` | dual-token | `memory.spaces.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.spaces` | `retrieve` | `GET /backend/v3/api/memory/spaces/{spaceId}` | dual-token | `memory.spaces.retrieve` | - |
| `memory.spaces` | `update` | `PATCH /backend/v3/api/memory/spaces/{spaceId}` | dual-token | `memory.spaces.update` | - |
| `memory.memories` | `list` | `GET /backend/v3/api/memory/memories` | dual-token | `memory.memories.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.memories` | `retrieve` | `GET /backend/v3/api/memory/memories/{memoryId}` | dual-token | `memory.memories.retrieve` | - |
| `memory.memories` | `update` | `PATCH /backend/v3/api/memory/memories/{memoryId}` | dual-token | `memory.memories.update` | - |
| `memory.memories` | `supersede` | `POST /backend/v3/api/memory/memories/{memoryId}/supersede` | dual-token | `memory.memories.supersede` | - |
| `memory.events` | `list` | `GET /backend/v3/api/memory/events` | dual-token | `memory.events.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.events` | `retrieve` | `GET /backend/v3/api/memory/events/{eventId}` | dual-token | `memory.events.retrieve` | - |
| `memory.candidates` | `list` | `GET /backend/v3/api/memory/candidates` | dual-token | `memory.candidates.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.candidates` | `approve` | `POST /backend/v3/api/memory/candidates/{candidateId}/approve` | dual-token | `memory.candidates.approve` | - |
| `memory.candidates` | `reject` | `POST /backend/v3/api/memory/candidates/{candidateId}/reject` | dual-token | `memory.candidates.reject` | - |
| `memory.extractionJobs` | `list` | `GET /backend/v3/api/memory/extraction_jobs` | dual-token | `memory.extractionJobs.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.extractionJobs` | `create` | `POST /backend/v3/api/memory/extraction_jobs` | dual-token | `memory.extractionJobs.create` | - |
| `memory.extractionJobs` | `retrieve` | `GET /backend/v3/api/memory/extraction_jobs/{jobId}` | dual-token | `memory.extractionJobs.retrieve` | - |
| `memory.consolidationJobs` | `list` | `GET /backend/v3/api/memory/consolidation_jobs` | dual-token | `memory.consolidationJobs.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.consolidationJobs` | `create` | `POST /backend/v3/api/memory/consolidation_jobs` | dual-token | `memory.consolidationJobs.create` | - |
| `memory.consolidationJobs` | `retrieve` | `GET /backend/v3/api/memory/consolidation_jobs/{jobId}` | dual-token | `memory.consolidationJobs.retrieve` | - |
| `memory.indexes` | `list` | `GET /backend/v3/api/memory/indexes` | dual-token | `memory.indexes.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.indexes` | `create` | `POST /backend/v3/api/memory/indexes` | dual-token | `memory.indexes.create` | - |
| `memory.indexes` | `retrieve` | `GET /backend/v3/api/memory/indexes/{indexId}` | dual-token | `memory.indexes.retrieve` | - |
| `memory.indexes` | `update` | `PATCH /backend/v3/api/memory/indexes/{indexId}` | dual-token | `memory.indexes.update` | - |
| `memory.indexes` | `rebuild` | `POST /backend/v3/api/memory/indexes/{indexId}/rebuild` | dual-token | `memory.indexes.rebuild` | - |
| `memory.retrievalProfiles` | `list` | `GET /backend/v3/api/memory/retrieval_profiles` | dual-token | `memory.retrievalProfiles.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.retrievalProfiles` | `create` | `POST /backend/v3/api/memory/retrieval_profiles` | dual-token | `memory.retrievalProfiles.create` | - |
| `memory.retrievalProfiles` | `retrieve` | `GET /backend/v3/api/memory/retrieval_profiles/{profileId}` | dual-token | `memory.retrievalProfiles.retrieve` | - |
| `memory.retrievalProfiles` | `update` | `PATCH /backend/v3/api/memory/retrieval_profiles/{profileId}` | dual-token | `memory.retrievalProfiles.update` | - |
| `memory.implementationProfiles` | `list` | `GET /backend/v3/api/memory/implementation_profiles` | dual-token | `memory.implementationProfiles.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.implementationProfiles` | `create` | `POST /backend/v3/api/memory/implementation_profiles` | dual-token | `memory.implementationProfiles.create` | - |
| `memory.implementationProfiles` | `retrieve` | `GET /backend/v3/api/memory/implementation_profiles/{implementationProfileId}` | dual-token | `memory.implementationProfiles.retrieve` | - |
| `memory.implementationProfiles` | `update` | `PATCH /backend/v3/api/memory/implementation_profiles/{implementationProfileId}` | dual-token | `memory.implementationProfiles.update` | - |
| `memory.providerBindings` | `list` | `GET /backend/v3/api/memory/provider_bindings` | dual-token | `memory.providerBindings.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.providerBindings` | `create` | `POST /backend/v3/api/memory/provider_bindings` | dual-token | `memory.providerBindings.create` | - |
| `memory.providerBindings` | `update` | `PATCH /backend/v3/api/memory/provider_bindings/{providerBindingId}` | dual-token | `memory.providerBindings.update` | - |
| `memory.providerHealth` | `retrieve` | `GET /backend/v3/api/memory/provider_health` | dual-token | `memory.providerHealth.retrieve` | - |
| `memory.evalRuns` | `list` | `GET /backend/v3/api/memory/eval_runs` | dual-token | `memory.evalRuns.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.evalRuns` | `create` | `POST /backend/v3/api/memory/eval_runs` | dual-token | `memory.evalRuns.create` | - |
| `memory.evalRuns` | `retrieve` | `GET /backend/v3/api/memory/eval_runs/{evalRunId}` | dual-token | `memory.evalRuns.retrieve` | - |
| `memory.retrievalTraces` | `list` | `GET /backend/v3/api/memory/retrieval_traces` | dual-token | `memory.retrievalTraces.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.retrievalTraces` | `retrieve` | `GET /backend/v3/api/memory/retrieval_traces/{traceId}` | dual-token | `memory.retrievalTraces.retrieve` | - |
| `memory.auditLogs` | `list` | `GET /backend/v3/api/memory/audit_logs` | dual-token | `memory.auditLogs.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.retentionJobs` | `list` | `GET /backend/v3/api/memory/retention_jobs` | dual-token | `memory.retentionJobs.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.retentionJobs` | `create` | `POST /backend/v3/api/memory/retention_jobs` | dual-token | `memory.retentionJobs.create` | - |
| `memory.retentionJobs` | `retrieve` | `GET /backend/v3/api/memory/retention_jobs/{retentionJobId}` | dual-token | `memory.retentionJobs.retrieve` | - |
| `memory.migrationJobs` | `list` | `GET /backend/v3/api/memory/migration_jobs` | dual-token | `memory.migrationJobs.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.migrationJobs` | `create` | `POST /backend/v3/api/memory/migration_jobs` | dual-token | `memory.migrationJobs.create` | - |
| `memory.migrationJobs` | `retrieve` | `GET /backend/v3/api/memory/migration_jobs/{migrationJobId}` | dual-token | `memory.migrationJobs.retrieve` | - |
| `memory.subjects` | `list` | `GET /backend/v3/api/memory/subjects` | dual-token | `memory.subjects.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.subjects` | `create` | `POST /backend/v3/api/memory/subjects` | dual-token | `memory.subjects.create` | - |
| `memory.subjects` | `retrieve` | `GET /backend/v3/api/memory/subjects/{subjectId}` | dual-token | `memory.subjects.retrieve` | - |
| `memory.subjects` | `update` | `PATCH /backend/v3/api/memory/subjects/{subjectId}` | dual-token | `memory.subjects.update` | - |
| `memory.subjects` | `delete` | `DELETE /backend/v3/api/memory/subjects/{subjectId}` | dual-token | `memory.subjects.delete` | - |
| `memory.bindings` | `list` | `GET /backend/v3/api/memory/bindings` | dual-token | `memory.bindings.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.bindings` | `create` | `POST /backend/v3/api/memory/bindings` | dual-token | `memory.bindings.create` | - |
| `memory.bindings` | `retrieve` | `GET /backend/v3/api/memory/bindings/{bindingId}` | dual-token | `memory.bindings.retrieve` | - |
| `memory.bindings` | `delete` | `DELETE /backend/v3/api/memory/bindings/{bindingId}` | dual-token | `memory.bindings.delete` | - |
| `memory.capabilityBindings` | `list` | `GET /backend/v3/api/memory/capability_bindings` | dual-token | `memory.capabilityBindings.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.capabilityBindings` | `create` | `POST /backend/v3/api/memory/capability_bindings` | dual-token | `memory.capabilityBindings.create` | - |
| `memory.capabilityBindings` | `retrieve` | `GET /backend/v3/api/memory/capability_bindings/{capabilityBindingId}` | dual-token | `memory.capabilityBindings.retrieve` | - |
| `memory.capabilityBindings` | `delete` | `DELETE /backend/v3/api/memory/capability_bindings/{capabilityBindingId}` | dual-token | `memory.capabilityBindings.delete` | - |
| `memory.capabilities` | `resolve` | `POST /backend/v3/api/memory/capabilities/resolve` | dual-token | `memory.capabilities.resolve` | Resolves the capability bindings effective for a target. The resolved set is paged in pagination mode `cursor` (PAGINATION_SPEC section 3): pass `data.pageIn... |
| `memory.entities` | `list` | `GET /backend/v3/api/memory/entities` | dual-token | `memory.entities.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.entities` | `create` | `POST /backend/v3/api/memory/entities` | dual-token | `memory.entities.create` | - |
| `memory.entities` | `retrieve` | `GET /backend/v3/api/memory/entities/{entityId}` | dual-token | `memory.entities.retrieve` | - |
| `memory.entities` | `update` | `PATCH /backend/v3/api/memory/entities/{entityId}` | dual-token | `memory.entities.update` | - |
| `memory.edges` | `list` | `GET /backend/v3/api/memory/edges` | dual-token | `memory.edges.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.edges` | `create` | `POST /backend/v3/api/memory/edges` | dual-token | `memory.edges.create` | - |
| `memory.edges` | `retrieve` | `GET /backend/v3/api/memory/edges/{edgeId}` | dual-token | `memory.edges.retrieve` | - |
| `memory.edges` | `update` | `PATCH /backend/v3/api/memory/edges/{edgeId}` | dual-token | `memory.edges.update` | - |
| `memory.edges` | `delete` | `DELETE /backend/v3/api/memory/edges/{edgeId}` | dual-token | `memory.edges.delete` | - |
| `memory.policies` | `list` | `GET /backend/v3/api/memory/policies` | dual-token | `memory.policies.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.policies` | `create` | `POST /backend/v3/api/memory/policies` | dual-token | `memory.policies.create` | - |
| `memory.policies` | `retrieve` | `GET /backend/v3/api/memory/policies/{policyId}` | dual-token | `memory.policies.retrieve` | - |
| `memory.policies` | `update` | `PATCH /backend/v3/api/memory/policies/{policyId}` | dual-token | `memory.policies.update` | - |
| `memory.policies` | `delete` | `DELETE /backend/v3/api/memory/policies/{policyId}` | dual-token | `memory.policies.delete` | - |
| `memory.policyAssignments` | `list` | `GET /backend/v3/api/memory/policy_assignments` | dual-token | `memory.policyAssignments.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.policyAssignments` | `create` | `POST /backend/v3/api/memory/policy_assignments` | dual-token | `memory.policyAssignments.create` | - |
| `memory.policyAssignments` | `retrieve` | `GET /backend/v3/api/memory/policy_assignments/{policyAssignmentId}` | dual-token | `memory.policyAssignments.retrieve` | - |
| `memory.policyAssignments` | `update` | `PATCH /backend/v3/api/memory/policy_assignments/{policyAssignmentId}` | dual-token | `memory.policyAssignments.update` | - |
| `memory.policyAssignments` | `delete` | `DELETE /backend/v3/api/memory/policy_assignments/{policyAssignmentId}` | dual-token | `memory.policyAssignments.delete` | - |
| `memory.commercialReadiness` | `retrieve` | `GET /backend/v3/api/memory/commercial_readiness` | dual-token | `memory.commercialReadiness.retrieve` | - |
| `memory.commercialReadiness` | `rebuild` | `POST /backend/v3/api/memory/commercial_readiness/rebuild` | dual-token | `memory.commercialReadiness.rebuild` | - |
| `memory.usage` | `list` | `GET /backend/v3/api/memory/usage` | dual-token | `memory.usage.list` | Lists in pagination mode `cursor` over day, metric ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactiv... |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/memory-backend-sdk` | `npm install @sdkwork/memory-backend-sdk` | `sdkwork-memory-backend-sdk-typescript` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-management-capability | `sdkwork-iam-backend-api` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-iam-backend-sdk; java: com.sdkwork:sdkwork-iam-backend-sdk; python: sdkwork-iam-backend-sdk; rust: sdkwork-iam-backend-sdk; ty... |
| `sdkwork-drive-backend-sdk` | drive-backend-memory-export-and-retention-capability | `sdkwork-drive.backend` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-drive-backend-sdk; java: com.sdkwork:sdkwork-drive-backend-sdk; python: sdkwork-drive-backend-sdk; rust: sdkwork-drive-backend... |
| `sdkwork-knowledgebase-backend-sdk` | knowledgebase-backend-index-and-eval-capability | `sdkwork-knowledgebase.backend` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-knowledgebase-backend-sdk; java: com.sdkwork:sdkwork-knowledgebase-backend-sdk; python: sdkwork-knowledgebase-backend-sdk; rus... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [memory-backend-sdk-integration/SKILL.md](skills/memory-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-memory-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
