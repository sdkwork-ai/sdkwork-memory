# SDKWork Memory Open API SDK

This is the SDK family root for the `sdkwork-memory-open-api` OpenAPI authority.

- SDK family: `sdkwork-memory-sdk`
- API authority: `sdkwork-memory-open-api`
- API prefix: `/mem/v3/api`
- Owner: `sdkwork-memory`
- Standard profile: `sdkwork-v3`
- Authority OpenAPI: `openapi/memory-open-api.openapi.json`
- Declared generated client: `SdkworkMemoryOpenClient`

Generated transport output, when materialized, belongs under:

- `sdkwork-memory-sdk-typescript/generated/server-openapi`

Generated files must not be hand-edited. Fix OpenAPI, route manifests, generator input, or approved composed facades, then regenerate with the canonical SDKWork generator.

Credential mode:

- Open API SDKs use an API key credential provider for protected operations.
- App and backend SDKs use SDKWork dual-token credential injection.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=10e4dcf72bcdcd3a613f0314607650271eed006f415ac2a0910af2cba19de0c9 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Memory Open API SDK |
| SDK family | `sdkwork-memory-sdk` |
| SDK owner | `sdkwork-memory` |
| API authority | `sdkwork-memory-open-api` |
| Surface | `open-api` |
| API prefix | `/mem/v3/api` |
| Protocol | `http-openapi` |
| Auth | api-key |
| Primary client | `SdkworkMemoryOpenClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `memory.capabilities` | `retrieve` | `GET /mem/v3/api/memory/capabilities` | api-key | `memory.capabilities.retrieve` | - |
| `memory.events` | `create` | `POST /mem/v3/api/memory/events` | api-key | `memory.events.create` | - |
| `memory.events` | `retrieve` | `GET /mem/v3/api/memory/events/{eventId}` | api-key | `memory.events.retrieve` | - |
| `memory.memories` | `list` | `GET /mem/v3/api/memory/memories` | api-key | `memory.memories.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.memories` | `create` | `POST /mem/v3/api/memory/memories` | api-key | `memory.memories.create` | - |
| `memory.memories` | `retrieve` | `GET /mem/v3/api/memory/memories/{memoryId}` | api-key | `memory.memories.retrieve` | - |
| `memory.memories` | `update` | `PATCH /mem/v3/api/memory/memories/{memoryId}` | api-key | `memory.memories.update` | - |
| `memory.memories` | `delete` | `DELETE /mem/v3/api/memory/memories/{memoryId}` | api-key | `memory.memories.delete` | - |
| `memory.memories` | `deleteAll` | `POST /mem/v3/api/memory/memories/delete_all` | api-key | `memory.memories.deleteAll` | - |
| `memory.retrievals` | `create` | `POST /mem/v3/api/memory/retrievals` | api-key | `memory.retrievals.create` | - |
| `memory.retrievals` | `retrieve` | `GET /mem/v3/api/memory/retrievals/{retrievalId}` | api-key | `memory.retrievals.retrieve` | - |
| `memory.contextPacks` | `create` | `POST /mem/v3/api/memory/context_packs` | api-key | `memory.contextPacks.create` | - |
| `memory.contextPacks` | `retrieve` | `GET /mem/v3/api/memory/context_packs/{contextPackId}` | api-key | `memory.contextPacks.retrieve` | - |
| `memory.feedback` | `create` | `POST /mem/v3/api/memory/feedback` | api-key | `memory.feedback.create` | - |
| `memory.extractions` | `create` | `POST /mem/v3/api/memory/extractions` | api-key | `memory.extractions.create` | - |
| `memory.candidates` | `list` | `GET /mem/v3/api/memory/candidates` | api-key | `memory.candidates.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.candidates` | `retrieve` | `GET /mem/v3/api/memory/candidates/{candidateId}` | api-key | `memory.candidates.retrieve` | - |
| `memory.providerHealth` | `retrieve` | `GET /mem/v3/api/memory/provider_health` | api-key | `memory.providerHealth.retrieve` | - |
| `memory.entities` | `list` | `GET /mem/v3/api/memory/entities` | api-key | `memory.entities.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.entities` | `create` | `POST /mem/v3/api/memory/entities` | api-key | `memory.entities.create` | - |
| `memory.entities` | `retrieve` | `GET /mem/v3/api/memory/entities/{entityId}` | api-key | `memory.entities.retrieve` | - |
| `memory.entities` | `update` | `PATCH /mem/v3/api/memory/entities/{entityId}` | api-key | `memory.entities.update` | - |
| `memory.edges` | `list` | `GET /mem/v3/api/memory/edges` | api-key | `memory.edges.list` | Lists in pagination mode `cursor` over uuid ascending (default sort). Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD ... |
| `memory.edges` | `create` | `POST /mem/v3/api/memory/edges` | api-key | `memory.edges.create` | - |
| `memory.edges` | `retrieve` | `GET /mem/v3/api/memory/edges/{edgeId}` | api-key | `memory.edges.retrieve` | - |
| `memory.edges` | `update` | `PATCH /mem/v3/api/memory/edges/{edgeId}` | api-key | `memory.edges.update` | - |
| `memory.edges` | `delete` | `DELETE /mem/v3/api/memory/edges/{edgeId}` | api-key | `memory.edges.delete` | - |
| `memory.mem0` | `ping` | `GET /v1/ping/` | api-key | `memory.mem0.ping` | - |
| `memory.mem0.memory` | `add` | `POST /v3/memories/add/` | api-key | `memory.mem0.memory.add` | - |
| `memory.mem0.memory` | `search` | `POST /v3/memories/search/` | api-key | `memory.mem0.memory.search` | - |
| `memory.mem0.memory` | `list` | `POST /v3/memories/` | api-key | `memory.mem0.memory.list` | - |
| `memory.mem0.memory` | `removeAll` | `DELETE /v1/memories/` | api-key | `memory.mem0.memory.removeAll` | - |
| `memory.mem0.memory` | `retrieve` | `GET /v1/memories/{memory_id}/` | api-key | `memory.mem0.memory.retrieve` | - |
| `memory.mem0.memory` | `update` | `PUT /v1/memories/{memory_id}/` | api-key | `memory.mem0.memory.update` | - |
| `memory.mem0.memory` | `remove` | `DELETE /v1/memories/{memory_id}/` | api-key | `memory.mem0.memory.remove` | - |
| `memory.mem0.memory` | `history` | `GET /v1/memories/{memory_id}/history/` | api-key | `memory.mem0.memory.history` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.mem0.entity` | `list` | `GET /v1/entities/` | api-key | `memory.mem0.entity.list` | Lists in pagination mode `cursor` over a keyset-stable order. Default page size 20; maximum 200. Maximum practical volume class P1 (interactive CRUD and list... |
| `memory.mem0.feedback` | `create` | `POST /v1/feedback/` | api-key | `memory.mem0.feedback.create` | - |
| `memory.mem0.memory` | `batchUpdate` | `PUT /v1/batch/` | api-key | `memory.mem0.memory.batchUpdate` | - |
| `memory.mem0.memory` | `batchDelete` | `DELETE /v1/batch/` | api-key | `memory.mem0.memory.batchDelete` | - |
| `memory.mem0.entity` | `delete` | `DELETE /v2/entities/{entity_type}/{entity_id}/` | api-key | `memory.mem0.entity.delete` | - |
| `memory.mem0.entity` | `profile` | `GET /v2/entities/{entity_type}/{entity_id}/profile/` | api-key | `memory.mem0.entity.profile` | - |
| `memory.mem0.profile.job` | `create` | `POST /v2/profiles/jobs/` | api-key | `memory.mem0.profile.job.create` | - |
| `memory.mem0.profile.job` | `retrieve` | `GET /v2/profiles/jobs/{job_id}/` | api-key | `memory.mem0.profile.job.retrieve` | - |
| `memory.mem0.profile.settings` | `retrieve` | `GET /v2/profiles/settings/` | api-key | `memory.mem0.profile.settings.retrieve` | - |
| `memory.mem0.profile.settings` | `update` | `POST /v2/profiles/settings/` | api-key | `memory.mem0.profile.settings.update` | - |
| `memory.mem0.entity` | `remove` | `DELETE /v1/entities/{entity_type}/{entity_id}/` | api-key | `memory.mem0.entity.remove` | - |
| `memory.mem0.export` | `create` | `POST /v1/exports/` | api-key | `memory.mem0.export.create` | - |
| `memory.mem0.export` | `retrieve` | `POST /v1/exports/get/` | api-key | `memory.mem0.export.retrieve` | - |
| `memory.mem0.summary` | `create` | `POST /v1/summary/` | api-key | `memory.mem0.summary.create` | - |
| `memory.mem0.webhook` | `list` | `GET /api/v1/webhooks/projects/{project_id}/` | api-key | `memory.mem0.webhook.list` | - |
| `memory.mem0.webhook` | `create` | `POST /api/v1/webhooks/projects/{project_id}/` | api-key | `memory.mem0.webhook.create` | - |
| `memory.mem0.webhook` | `update` | `PUT /api/v1/webhooks/{webhook_id}/` | api-key | `memory.mem0.webhook.update` | - |
| `memory.mem0.webhook` | `remove` | `DELETE /api/v1/webhooks/{webhook_id}/` | api-key | `memory.mem0.webhook.remove` | - |
| `memory.mem0.project` | `retrieve` | `GET /api/v1/orgs/organizations/{org_id}/projects/{project_id}/` | api-key | `memory.mem0.project.retrieve` | - |
| `memory.mem0.project` | `update` | `PATCH /api/v1/orgs/organizations/{org_id}/projects/{project_id}/` | api-key | `memory.mem0.project.update` | - |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/memory-sdk` | `npm install @sdkwork/memory-sdk` | `sdkwork-memory-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [memory-sdk-integration/SKILL.md](skills/memory-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-memory-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
