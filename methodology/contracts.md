# Contract Layer (Phase 5)

Every major subsystem gets explicit input/output contracts. Internal implementations may change freely; **public contracts may not change without an explicit, versioned migration path.** This is what lets trackers, planners, or models be swapped without breaking the system.

**Contents:** Defining contracts · Polyglot enforcement · What a contract must document · Contract versioning & evolution

---

## Define stable contracts at subsystem boundaries

Typical boundaries (adapt to the domain):

```
Sensor input  → SensorFrame
Perception    → PerceptionOutput
Planner       → DesiredTrajectory / PlannerOutput
Controller    → ControlCommand
Storage       → PersistedRecord
API           → Request / Response schema
Model         → ModelPrediction
Training      → TrainingSample
Telemetry     → TelemetryPacket
```

A contract specifies the *shape and meaning* of what crosses the boundary — not the implementation behind it.

---

## Enforcement is language-specific

Use the strongest mechanism the language offers. The type system is your cheapest, most reliable contract enforcement — lean on it before adding runtime checks.

| Language | Contract mechanism |
|---|---|
| Python | `@dataclass` / `pydantic` models / `Protocol` interfaces / `TypedDict`; runtime validation at boundaries; enforce with tests + `mypy` |
| Rust | structs + enums + traits — **the type system is the contract**; `serde` for serialized schemas; invalid states made unrepresentable; contract tests for serialized formats |
| C++ | structs/classes + concepts (C++20) or interface base classes; schema libs (protobuf/flatbuffers) for wire formats; static asserts; contract tests on serialized output |
| Wire/IPC | protobuf / flatbuffers / JSON Schema / Cap'n Proto — version the schema explicitly (below) |

Python example:

```python
from dataclasses import dataclass
from typing import Any

@dataclass
class PerceptionOutput:
    timestamp: float
    detections: list[dict[str, Any]]
    tracks: list[dict[str, Any]]
    confidence: float
    debug: dict[str, Any]
```

Rust example (the struct *is* the contract):

```rust
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PerceptionOutput {
    pub timestamp_s: f64,
    pub detections: Vec<Detection>,
    pub tracks: Vec<Track>,
    pub confidence: f32,
}
```

---

## Every contract must document

- **Units and coordinate frames** (m vs mm, body vs world, radians vs degrees) — a silent unit/frame change is one of the most dangerous AI edits.
- **Timing assumptions** (rate, latency budget, ordering, staleness tolerance).
- **Ownership** — who owns this contract and approves changes.
- **Nullability / optionality** — which fields may be absent and what that means.

Record these in `MODULE_CONTRACTS.md` (template in `templates.md`). Public contracts must be documented; contract tests must enforce them.

---

## Contract versioning and evolution

`DO_NOT_CHANGE` does not mean "never change" — it means "not without a path." When a public schema, protocol, or telemetry/wire format genuinely must change:

- **Version it.** Carry an explicit schema/format version (field, header, or message type). Especially mandatory for telemetry packets, IPC/mesh protocols, persisted records, and model output formats — anything another process, device, or stored artifact depends on.
- **Define a compatibility window.** State whether old and new must interoperate, and for how long (e.g., reader accepts vN and vN-1 during rollout).
- **Deprecate, don't yank.** Mark the old field/format deprecated, keep it readable through the window, then remove in a named release.
- **Write a migration note** for persisted data and on-the-wire consumers; reference it from the relevant ADR (`templates.md`).
- **Gate it behind review.** A contract change is a Gate-7 "production promotion" event, not a casual patch — it requires the owner's approval and updated contract tests + docs.

> Default to additive, backward-compatible changes. A breaking contract change without a version bump and migration note is a release-blocking defect.
