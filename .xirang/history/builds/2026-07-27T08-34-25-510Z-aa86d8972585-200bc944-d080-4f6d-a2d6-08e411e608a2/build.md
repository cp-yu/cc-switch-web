# Xirang Build Authorization

## Scope

- Explore the whole cc-switch repository, including source, tests, configuration, documentation, current Xirang state, and relevant Git history.
- Build one complete Candidate Semantic Model from a clean baseline.

## Authority Order

1. Current user-authorized intent in this build session.
2. Repository governance in `CLAUDE.md` and applicable project instructions.
3. Explicit product contracts in maintained specifications and runtime documentation.
4. Tests and configuration that corroborate externally observable behavior.
5. Source code and Git history as implementation evidence only.

When sources conflict, higher authority wins. Existing implementation does not silently override authorized intent.

## Current Requirements

- Model the whole project rather than a selected subsystem.
- Start from a clean Candidate rather than the current Formal Model.
- Treat the Web runtime as the official release path and the retained Tauri desktop runtime as a compatibility and local-development path.
- Preserve shared core behavior and avoid representing Web and desktop as independent product systems.

## Explicit Exclusions

- Do not modify application code, tests, release artifacts, or the Formal Model during this build.
- Do not infer durable hierarchy, contracts, or relationships solely from filesystem paths, imports, call graphs, passing tests, or implementation existence.
- Do not model transient implementation details, archived change scaffolding, generated outputs, dependencies, sponsorship, advertising, promotional links, or partner material.

## Exception Provenance

### Domain and Capability Hierarchy

- Decision: Model `project → domain → capability`; create new Relationship Kinds when a relationship carries independent semantics.
- Evidence: Maintained specifications state that capabilities belong to domains, while `openspec/project.opsx.relations.yaml` encodes the `contains` edges in the opposite direction.
- Ruling: The user selected the domain-parent hierarchy and authorized new relationship types. The maintained but inverted `contains` edges do not determine hierarchy, and containment is not duplicated as an explicit relationship.
- Affected scope: Element hierarchy, Metamodel, Relationships, and Authored Views.

### Post-Merge Capability Identities

- Decision: Create independent capability Elements for maintained Profiles, S3 synchronization, and Hermes-specific behavior rather than omitting them or folding them into existing capabilities.
- Evidence: The current implementation and user-facing surfaces expose these concepts, while the stable 18-capability OpenSpec inventory predates the upstream merge and does not assign them identities.
- Ruling: The user selected independent capability identities; their exact boundaries and Contracts must be confirmed before model authoring.
- Affected scope: Element inventory, hierarchy, Contracts, Relationships, and Authored Views.

### Profile Capability Boundary

- Decision: Define `cap.providers.profiles` under `dom.providers`.
- Evidence: Profiles are shared entities whose scoped snapshots coordinate the active provider with MCP, Skills, and Prompt state; applying a profile uses provider switching as the principal operation and may alter proxy takeover state.
- Ruling: The user selected the provider-domain identity rather than settings- or workspace-domain ownership.
- Affected scope: Element identity and parent, Contract, dependencies, and Authored Views.

### S3 Synchronization Identity

- Decision: Define `cap.settings.s3-sync` under `dom.settings`.
- Evidence: The maintained implementation exposes AWS S3 and S3-compatible endpoints, connection testing, manual and automatic upload, manifest-based download and restore, and explicit mutual exclusion with WebDAV synchronization.
- Ruling: The user selected the protocol-specific identity rather than a broader object-storage identity. Model its mutual exclusion with `cap.settings.sync` using a new `mutually-exclusive-with` Relationship Kind.
- Affected scope: Element identity and parent, Contract, Metamodel, Relationships, and Authored Views.

### Hermes Capability Boundary

- Decision: Define `cap.workspace.hermes` under `dom.workspace`.
- Evidence: Generic Provider, MCP, Skills, and Session capabilities already cover Hermes where supported; Hermes-specific behavior manages its Agent and User memory files, memory enablement and limits, and local Dashboard access.
- Ruling: The user selected one Hermes Workspace capability with separate Memory and Dashboard Requirements rather than splitting it or duplicating generic provider behavior.
- Affected scope: Element identity and parent, Contract, dependencies, and Authored Views.

### Provisional and Conflicting Documentation

- Decision: Exclude the unarchived i18n change delta and legacy separate Web deployment guidance from the steady-state Candidate.
- Evidence: `openspec/changes/fix-web-release-i18n-bootstrap/` remains change scaffolding rather than a maintained master specification. The separate static/Nginx deployment section in `WEB_MODE.md` conflicts with the higher-authority single-binary release contract in `CLAUDE.md`, `README.md`, and tagged release automation.
- Affected scope: `cap.runtime.web` Contract and runtime Authored Views.
