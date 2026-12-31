# SDKWork Memory App API SDK

This is the SDK family root for the `sdkwork-memory-app-api` OpenAPI authority.

- SDK family: `sdkwork-memory-app-sdk`
- API authority: `sdkwork-memory-app-api`
- API prefix: `/app/v3/api`
- Owner: `sdkwork-memory`
- Standard profile: `sdkwork-v3`
- Authority OpenAPI: `openapi/memory-app-api.openapi.json`
- Declared generated client: `SdkworkMemoryAppClient`

Generated transport output, when materialized, belongs under:

- `sdkwork-memory-app-sdk-typescript/generated/server-openapi`

Generated files must not be hand-edited. Fix OpenAPI, route manifests, generator input, or approved composed facades, then regenerate with the canonical SDKWork generator.

Credential mode:

- Open API SDKs use an API key credential provider for protected operations.
- App and backend SDKs use SDKWork dual-token credential injection.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=c2ed2662d68d821b9b61836f8d7c8f041344820c79d5d46b74176b28c75d7578 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Memory App API SDK |
| SDK family | `sdkwork-memory-app-sdk` |
| SDK owner | `sdkwork-memory` |
| API authority | `sdkwork-memory-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkMemoryAppClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `memory.spaces` | `list` | `GET /app/v3/api/memory/spaces` | dual-token | `memory.spaces.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.spaces` | `create` | `POST /app/v3/api/memory/spaces` | dual-token | `memory.spaces.create` | - |
| `memory.spaces` | `retrieve` | `GET /app/v3/api/memory/spaces/{spaceId}` | dual-token | `memory.spaces.retrieve` | - |
| `memory.spaces` | `update` | `PATCH /app/v3/api/memory/spaces/{spaceId}` | dual-token | `memory.spaces.update` | - |
| `memory.events` | `create` | `POST /app/v3/api/memory/events` | dual-token | `memory.events.create` | - |
| `memory.events` | `retrieve` | `GET /app/v3/api/memory/events/{eventId}` | dual-token | `memory.events.retrieve` | - |
| `memory.memories` | `list` | `GET /app/v3/api/memory/memories` | dual-token | `memory.memories.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.memories` | `create` | `POST /app/v3/api/memory/memories` | dual-token | `memory.memories.create` | - |
| `memory.memories` | `retrieve` | `GET /app/v3/api/memory/memories/{memoryId}` | dual-token | `memory.memories.retrieve` | - |
| `memory.memories` | `update` | `PATCH /app/v3/api/memory/memories/{memoryId}` | dual-token | `memory.memories.update` | - |
| `memory.memories` | `delete` | `DELETE /app/v3/api/memory/memories/{memoryId}` | dual-token | `memory.memories.delete` | - |
| `memory.memories` | `deleteAll` | `POST /app/v3/api/memory/memories/delete_all` | dual-token | `memory.memories.deleteAll` | - |
| `memory.memories.sources` | `list` | `GET /app/v3/api/memory/memories/{memoryId}/sources` | dual-token | `memory.memories.sources.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.forgetRequests` | `list` | `GET /app/v3/api/memory/forget_requests` | dual-token | `memory.forgetRequests.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.forgetRequests` | `create` | `POST /app/v3/api/memory/forget_requests` | dual-token | `memory.forgetRequests.create` | - |
| `memory.forgetRequests` | `retrieve` | `GET /app/v3/api/memory/forget_requests/{forgetRequestId}` | dual-token | `memory.forgetRequests.retrieve` | - |
| `memory.extractions` | `create` | `POST /app/v3/api/memory/extractions` | dual-token | `memory.extractions.create` | - |
| `memory.candidates` | `list` | `GET /app/v3/api/memory/candidates` | dual-token | `memory.candidates.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.candidates` | `retrieve` | `GET /app/v3/api/memory/candidates/{candidateId}` | dual-token | `memory.candidates.retrieve` | - |
| `memory.candidates` | `approve` | `POST /app/v3/api/memory/candidates/{candidateId}/approve` | dual-token | `memory.candidates.approve` | - |
| `memory.candidates` | `reject` | `POST /app/v3/api/memory/candidates/{candidateId}/reject` | dual-token | `memory.candidates.reject` | - |
| `memory.habits` | `list` | `GET /app/v3/api/memory/habits` | dual-token | `memory.habits.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.habits` | `retrieve` | `GET /app/v3/api/memory/habits/{habitId}` | dual-token | `memory.habits.retrieve` | - |
| `memory.habits` | `update` | `PATCH /app/v3/api/memory/habits/{habitId}` | dual-token | `memory.habits.update` | - |
| `memory.habits` | `confirm` | `POST /app/v3/api/memory/habits/{habitId}/confirm` | dual-token | `memory.habits.confirm` | - |
| `memory.habits` | `reject` | `POST /app/v3/api/memory/habits/{habitId}/reject` | dual-token | `memory.habits.reject` | - |
| `memory.retrievals` | `create` | `POST /app/v3/api/memory/retrievals` | dual-token | `memory.retrievals.create` | - |
| `memory.retrievals` | `retrieve` | `GET /app/v3/api/memory/retrievals/{retrievalId}` | dual-token | `memory.retrievals.retrieve` | - |
| `memory.contextPacks` | `create` | `POST /app/v3/api/memory/context_packs` | dual-token | `memory.contextPacks.create` | - |
| `memory.contextPacks` | `retrieve` | `GET /app/v3/api/memory/context_packs/{contextPackId}` | dual-token | `memory.contextPacks.retrieve` | - |
| `memory.feedback` | `create` | `POST /app/v3/api/memory/feedback` | dual-token | `memory.feedback.create` | - |
| `memory.exportJobs` | `list` | `GET /app/v3/api/memory/export_jobs` | dual-token | `memory.exportJobs.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.exportJobs` | `create` | `POST /app/v3/api/memory/export_jobs` | dual-token | `memory.exportJobs.create` | - |
| `memory.exportJobs` | `retrieve` | `GET /app/v3/api/memory/export_jobs/{exportJobId}` | dual-token | `memory.exportJobs.retrieve` | - |
| `memory.learningSettings` | `retrieve` | `GET /app/v3/api/memory/learning_settings` | dual-token | `memory.learningSettings.retrieve` | - |
| `memory.learningSettings` | `update` | `PATCH /app/v3/api/memory/learning_settings` | dual-token | `memory.learningSettings.update` | - |
| `memory.entities` | `list` | `GET /app/v3/api/memory/entities` | dual-token | `memory.entities.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.entities` | `create` | `POST /app/v3/api/memory/entities` | dual-token | `memory.entities.create` | - |
| `memory.entities` | `retrieve` | `GET /app/v3/api/memory/entities/{entityId}` | dual-token | `memory.entities.retrieve` | - |
| `memory.entities` | `update` | `PATCH /app/v3/api/memory/entities/{entityId}` | dual-token | `memory.entities.update` | - |
| `memory.policyAssignments` | `list` | `GET /app/v3/api/memory/policy_assignments` | dual-token | `memory.policyAssignments.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.policyAssignments` | `create` | `POST /app/v3/api/memory/policy_assignments` | dual-token | `memory.policyAssignments.create` | - |
| `memory.policyAssignments` | `update` | `PATCH /app/v3/api/memory/policy_assignments/{policyAssignmentId}` | dual-token | `memory.policyAssignments.update` | - |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/memory-app-sdk` | `npm install @sdkwork/memory-app-sdk` | `sdkwork-memory-app-sdk-typescript` | materialized |
| Rust | `sdkwork-memory-app-sdk` | `cargo add sdkwork-memory-app-sdk` | `sdkwork-memory-app-sdk-rust` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-identity-and-session-capability | `sdkwork-iam-app-api` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-iam-app-sdk; java: com.sdkwork:sdkwork-iam-app-sdk; python: sdkwork-iam-app-sdk; rust: sdkwork-iam-app-sdk; typescript: @sdkwo... |
| `sdkwork-drive-app-sdk` | drive-memory-export-import-capability | `sdkwork-drive.app` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-drive-app-sdk; java: com.sdkwork:sdkwork-drive-app-sdk; python: sdkwork-drive-app-sdk; rust: sdkwork-drive-app-sdk; typescript... |
| `sdkwork-knowledgebase-app-sdk` | knowledgebase-context-composition-capability | `sdkwork-knowledgebase.app` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-knowledgebase-app-sdk; java: com.sdkwork:sdkwork-knowledgebase-app-sdk; python: sdkwork-knowledgebase-app-sdk; rust: sdkwork-k... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [memory-app-sdk-integration/SKILL.md](skills/memory-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-memory-app-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-memory-app-sdk-rust/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
