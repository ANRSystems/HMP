# Behavior Capture Layer (Phase 3)

Before changing structure, capture what the system actually does — and separate what it *really* does from what it only *claims* to do. This is the layer most specific to AI-generated code.

**Contents:** Stub/Fabrication Audit (do this first) · Characterization Tests · Record-Replay for hardware/sim/real-time · Performance & Resource Budgets

---

## Step 0: Stub / fabrication audit (the AI-specific step)

The defining failure mode of LLM-generated code is not messiness — it's **plausible fakery**: code that compiles, runs, and returns reasonable-looking values while the behavior it advertises is stubbed, hardcoded, mocked, or simply absent. If you "preserve behavior" without finding these first, you lock in fiction.

This is distinct from `experiments/`. Fabrications hide **inside production candidates**, often behind confident comments and clean signatures.

Inventory and tag every instance before writing characterization tests:

- **Hardcoded returns dressed as computation** — a function that "computes" something but returns a constant or a trivially-derived value.
- **Mocked/placeholder logic** — `pass`, `return None`, `unimplemented!()`, `throw new Error("TODO")`, `return []`, sleeps standing in for work.
- **Capability-claiming comments** — docstrings/comments asserting more than the body implements ("runs VIO", "fuses IMU + vision") over a stub.
- **Silent fallbacks** — `try/except` or `Result` handling that swallows failure and returns a plausible default, masking that the real path never runs.
- **Magic constants** — thresholds, calibration values, or "tuned" parameters that were never derived from anything.
- **Fake integration** — code that looks like it calls an external service/model/hardware but is wired to a canned response.

Produce a short `BEHAVIOR_AUDIT.md` (or a section of `REPO_AUDIT.md`) classifying each finding:

| Location | Claimed behavior | Reality | Classification |
|---|---|---|---|
| `perception/vio.py:run()` | visual-inertial odometry | returns last IMU pose, no vision | **stub — do not test as real** |
| `planner/cost.py` | tuned cost weights | hardcoded, undocumented origin | **magic constant — flag** |
| `fusion/fuse()` | RGB+IR fusion | only RGB used; IR arg ignored | **partial — capture RGB path only** |

Then characterize **only the behavior that is actually real.** Fabrications are documented as known gaps (feeds Gate 2 "known broken behavior is documented, not hidden" and `DO_NOT_CHANGE` / architecture failure-modes), not protected by tests.

---

## Step 1: Characterization tests

Lock in observed behavior even when the implementation is messy. Four categories:

1. **Smoke** — does the main application start / the entry point run?
2. **Contract** — does a subsystem return the expected output schema/shape?
3. **Regression** — does a known input produce a compatible output after refactoring?
4. **Failure-mode** — does the system degrade safely when data is missing/invalid?

For ML / robotics / perception / simulation / data-heavy systems, prefer **property checks** over exact values:

- shape, dtype, schema, value range
- no NaNs / no infs
- deterministic output under a fixed seed
- latency within a stated bound (see budgets below)
- graceful, defined failure behavior

Avoid brittle exact-value assertions unless exact determinism is genuinely expected.

---

## Step 2: Record-replay for hardware, sim, and real-time systems

Much AI-generated robotics/embedded/ML behavior lives where in-process unit tests can't reach it — behind a camera, an IMU, a GPU, a flight controller, or a real-time loop. You can't unit-test a control loop that needs a Jetson and a sensor rig. Capture behavior with **golden traces** instead:

- **Record** representative input/output traces from a known-good run — logged sensor frames, message streams (rosbag-style), recorded I/O of the node/module. Store as fixtures.
- **Replay** those traces through the code in CI/sim and compare outputs against the golden record within tolerance.
- **Use the simulator as the harness** when hardware isn't available (SITL, sim environments, recorded datasets). A simulation/replay harness *is* your characterization test for these paths.
- **Watch the live-vs-harness gap.** If the same code behaves differently under replay vs. live, that divergence is itself a P0 defect — frame format, timing, or buffering differences are common culprits. Treat a harness that passes while live fails as a failing characterization test, not a green light.

Keep golden traces small and representative; store large captured datasets out of the repo and reference them by checksum.

---

## Step 3: Performance and resource budgets

For edge, embedded, and real-time systems, **"it runs" is not a valid acceptance criterion** — it has to run within budget. A "behavior-preserving" refactor can silently blow latency, memory, or power and still pass every functional test.

Capture budgets as characterization tests where the domain demands it:

- latency (p50 / p99) for the critical loop
- memory ceiling / peak allocation
- throughput (frames/s, msgs/s)
- power or compute envelope (e.g. fits the target accelerator's budget)
- startup/initialization time if it matters operationally

These budgets become **exit criteria** at Gate 2 (baseline measured) and Gate 4 (refactor stays within budget). Record the targets in `ARCHITECTURE.md` under timing/performance assumptions and in `DO_NOT_CHANGE.md` if a limit is safety- or mission-critical.

---

## Output of this layer

By the end you should have: a `BEHAVIOR_AUDIT.md` separating real from fabricated behavior; a baseline test suite (smoke + characterization + failure-mode); golden traces/harness for hardware/sim paths; and measured performance/resource baselines. This is the contract Gate 2 checks against, and the safety net every later refactor is validated by.
