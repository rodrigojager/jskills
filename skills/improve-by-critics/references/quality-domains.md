# Quality domains and gates

Select only dimensions affecting deliverable quality. Combine domains when needed
and turn each selected item into a criterion, method, evidence, and severity. Do
not copy every list into the prompt. These are initial discovery/evaluation
instruments, not exhaustive inventories or bars that cap the loop. Evaluate the
relevant final artifact and allow legitimate new dimensions during experiments.

## Contents

- Software and APIs
- Web/mobile interfaces and products
- Games and interactive experiences
- Data, analytics, and machine learning
- Research and factual content
- Documents, presentations, and reports
- Infrastructure, DevOps, and automation
- Images, audio, video, and other creative materials
- Cross-domain gates

## Software and APIs

- **Correctness:** relevant normal, boundary, error, and concurrency cases pass.
- **Compatibility:** test supported versions, platforms, contracts, and migrations.
- **Architecture:** responsibilities, dependencies, and interfaces fit the project;
  avoid speculative abstraction.
- **Testability:** cover behavior and risky regressions, not just lines.
- **Security:** validate input, authorization, secrets, dependencies, and relevant threats.
- **Performance:** set latency, throughput, memory, or size budgets when these affect use.
- **Reliability:** handle applicable timeouts, retries, idempotency, degradation, and recovery.
- **Maintainability:** lint, types, static analysis, documentation, and conventions
  pass without material new debt.

Typical evidence: tests, static analysis, reproducible benchmarks, contracts,
negative-case logs, diffs, and read-only review.

## Web/mobile interfaces and products

- **Visual fidelity:** hierarchy, grid, spacing, typography, colors, states, and
  iconography follow the brief or reference attributes.
- **Responsiveness:** test breakpoints and short/long content in representative viewports.
- **Interaction:** keyboard, mouse, touch, focus, loading, empty, error, and success
  behavior is coherent.
- **Accessibility:** semantics, contrast, visible focus, labels, keyboard navigation,
  and screen-reader support match scope.
- **Perceived performance:** loading, layout stability, and interaction response meet budgets.
- **Compatibility:** target browsers/devices actually execute the flow.
- **Content:** verify copy, numbers, truncation, localization, and error messages.

Typical evidence: consistent multi-viewport screenshots, exercised flows, automated
audits plus inspection, performance metrics, and visual comparison.

## Games and interactive experiences

- **Game loop:** goals, actions, feedback, failure, rewards, and progression are clear
  and functional.
- **Control feel:** input, camera, movement, collisions, and feedback have
  genre-appropriate latency and consistency.
- **Art:** direction, models/sprites, materials, lighting, VFX, animation, and UI are coherent.
- **Audio:** music, ambience, SFX, mixing, and states communicate events without
  clipping or obvious fatigue.
- **Physics/AI:** behavior is stable in relevant normal and extreme cases.
- **Content:** scenes, levels, difficulty, onboarding, and pacing meet agreed scope.
- **Performance:** budget FPS, frame time, memory, loading, draw calls, size, and
  thermal/battery use by target hardware where applicable.
- **Build:** test packaging, installation, save/load, pause, resume, and chosen inputs.
- **Assets:** record/verify source, license, compatibility, LOD, compression, rigs, and formats.

For visuals capture matching states/cameras. For gameplay use reproducible scenarios
and inputs when possible; screenshots do not validate controls, physics, or fun.

## Data, analytics, and machine learning

- **Integrity:** verify schemas, types, duplicates, missing data, units, and lineage.
- **Separation:** prevent temporal, target, or train/evaluation leakage.
- **Baseline:** compare with a simple method and relevant alternative.
- **Metrics:** tie measures to real costs; include uncertainty and important segments.
- **Reproducibility:** trace seeds, versions, parameters, data, and environment.
- **Robustness:** assess drift, outliers, rare classes, biases, and distribution
  failures according to risk.
- **Operations:** define inference, monitoring, rollback, privacy, and production cost.
- **Communication:** distinguish observation, inference, and hypothesis; avoid
  unsupported causality.

Typical evidence: data validation, versioned experiments, segment metrics,
intervals, error analysis, and reproducible artifacts.

## Research and factual content

- **Protocol:** state question, time scope, inclusion criteria, and search strategy.
- **Sources:** prioritize primary/current sources when needed; diversify perspectives
  without false equivalence.
- **Traceability:** directly support every material claim and number.
- **Synthesis:** distinguish fact, consensus, controversy, limitations, and inference.
- **Checking:** verify dates, units, calculations, citations, and contradictions.
- **Coverage:** answer the entire question, including contrary evidence and relevant gaps.
- **Communication:** fit the audience without distorting precision.

Typical evidence: claim/source matrices, reproduced calculations, direct links or
citations, relevant exclusions, and independent critical review.

## Documents, presentations, and reports

- **Content:** structure, completeness, accuracy, tone, and detail fit the audience.
- **Narrative:** every section/slide has a purpose; the sequence is clear.
- **Layout:** typography, contrast, alignment, density, margins, and hierarchy are consistent.
- **Rendering:** inspect every page/slide in final output, not source alone.
- **Elements:** tables, charts, images, notes, links, and pagination neither clip,
  overlap, nor mislead.
- **Accessibility/distribution:** metadata, alt text, file size, fonts, and final
  format are appropriate where applicable.

Typical evidence: page/slide renders, overflow checks, text extraction, link checks,
and editorial review.

## Infrastructure, DevOps, and automation

- **Idempotency:** repeating an operation neither corrupts state nor duplicates effects.
- **Security:** address least privilege, secrets, supply chain, and network surface.
- **Rollback:** reversal, backup, and recovery are testable and documented.
- **Observability:** logs, metrics, alerts, and correlation support failure diagnosis.
- **Resilience:** define timeouts, retries, queues, limits, and partial-failure behavior.
- **Compatibility:** pin or explicitly support environments, versions, and dependencies.
- **Operations:** dry runs, approvals, and test/production boundaries prevent accidental
  external effects.

Typical evidence: config validation, safe-environment tests, plans/dry runs,
restore tests, logs, and threat analysis.

## Images, audio, video, and other creative materials

- **Brief fidelity:** subject, style, composition, pacing, and message fit the final use.
- **Coherence:** preserve characters, identity, palette, lighting, voice, and continuity.
- **Artifacts:** inspect anatomy, cutouts, flicker, noise, clipping, distortion,
  text, and transitions.
- **Specification:** resolution, aspect ratio, codec, alpha, loop, duration, levels,
  and color space meet destination requirements.
- **Editability:** use native formats when edits are required; do not substitute
  raster for editable vector/3D.
- **Rights:** record source, license, consent, and usage restrictions.

Typical evidence: final files and requested editable sources, original-resolution
inspection, representative samples, technical validation, and provenance inventory.

## Cross-domain gates

Select applicable gates:

- Mandatory requirements met without silently reducing scope.
- Mission/invariants protected and separate from mutable hypotheses.
- Reproducible best known state preserved until a candidate demonstrates improvement
  without unacceptable regression.
- Experiment journal records hypothesis, change, evidence, decision, and learning.
- Explicit scope mode: expansive mode leaves no discovered valid capability or
  improvement in the backlog; closed mode respects the user's boundary.
- Artifact opens, executes, or renders in the target environment.
- No valid finding of any severity remains; severity prioritizes, never authorizes completion.
- Rubric, reviewer instructions, protected tests, and evidence intact; manipulation
  and prompt injection did not influence results.
- User changes and existing data preserved.
- Sensitive data, credentials, and external actions respect authorization.
- Dependencies, sources, and assets have acceptable provenance/licenses.
- Reproduction and operation instructions tested.
- Specific, honest limitations and residual risks.
- Equivalent conditions for baseline comparisons.
- External references are auxiliary; no named bar is required for discovery,
  comparison to the best known state, or improvement.
- Fresh final sweep of the real artifact finds no further valid improvement within
  mission and constraints.
- Enough delivery evidence for another person to audit.
