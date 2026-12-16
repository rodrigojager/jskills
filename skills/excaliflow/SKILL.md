---
name: excaliflow
description: Create, open, edit or animate interactive ExcaliFlow diagrams through MCP. Use for ExcaliFlow requests, interactive flowcharts, visual architecture walkthroughs and tracing data through an existing diagram. Respect requests for a specific format such as Mermaid or a static file.
---

# ExcaliFlow

Start from the question the diagram should answer. For an existing system, verify each handoff against the supplied material or code. Distinguish proposed steps from observed behavior. Use the reader's language and omit secrets and private payloads.

## Choose one action

Find the tools under the host's ExcaliFlow MCP namespace. If unavailable, say which capability is missing and offer a diagram specification. Never claim a card was rendered from a specification alone.

**Use at most one ExcaliFlow UI call per turn.** Each call opens a separate view. Combine the requested changes and animation in one payload.

| Request | Tool and arguments |
| --- | --- |
| Draw a new diagram in chat | `draw_diagram` with `nodes` and `edges`. Omit `diagramId` to create a fresh diagram. |
| Open the studio or side pane | `open_excaliflow` with just `diagramId` to reopen, or `{}` for the latest diagram when requested. Include nodes and edges only to draw in the pane. The host controls placement. |
| Edit the existing diagram | `patch_diagram` with the target `diagramId` and the smallest set of changes. |
| Animate an existing flow without editing | `pulse_flow` with `diagramId`, `nodeIds` and an optional `message`. |

For a pulse during creation, opening or editing, include `pulseNodeIds` and optionally `pulseMessage` on that call. Pick the origin of the event. A pulse propagates along outgoing connections and can reach multiple branches. Avoid promising a single route through a fork.

## Make the flow readable

- Aim for 4–9 nodes per overview when the scope permits. Use `LR` for a pipeline or `TB` for a stack. Start with automatic placement.
- Use short, stable IDs independent of labels. Give nodes, connectors and zones distinct IDs so later edits can target them. Check every endpoint, zone member and pulse origin against the resulting node set.
- Keep `text` to a short title and at most one subtitle. Use an ellipse for an entry or store, a rectangle for a step and a diamond for a decision. Put branch outcomes on the destination nodes because connectors do not display labels.
- Group adjacent stages with `zones`. Reserve dashed connectors for a consistent meaning such as asynchronous work. Explain that meaning briefly. Prefer default fills and omit `surface` to follow the host theme.

## Preserve edits

Use the ID and element IDs returned by the previous operation. If the target is ambiguous, clarify it before writing. Supplying nodes to the studio replaces the diagram, even an empty array. Omit `nodes` when reopening. Avoid redrawing over a user's layout.

Use `updateNodes` to rename or restyle. To reroute a connector, remove its ID and add the replacement edges in the same patch. Removing a node also removes attached edges. Replace a changed zone with `removeZoneIds` and `addZones`. Request a new `direction` only for intentional relayout.

### Example over two separate turns

Draw and animate a submission. The dashed edge represents background processing.

```json
{
  "title": "Document submission",
  "direction": "LR",
  "nodes": [
    {"id": "form", "type": "ellipse", "text": "Upload"},
    {"id": "check", "type": "diamond", "text": "Valid file?"},
    {"id": "queue", "text": "Accepted\nQueue job"},
    {"id": "reject", "text": "Rejected\nShow reason"},
    {"id": "worker", "text": "Extract text"}
  ],
  "edges": [
    {"id": "submit", "from": "form", "to": "check"},
    {"id": "accept", "from": "check", "to": "queue"},
    {"id": "deny", "from": "check", "to": "reject"},
    {"id": "dispatch", "from": "queue", "to": "worker", "strokeStyle": "dashed"}
  ],
  "pulseNodeIds": ["queue"],
  "pulseMessage": "Background processing starts"
}
```

If later asked to add storage and highlight the write, patch with the returned diagram ID in place of `RETURNED_ID`.

```json
{
  "diagramId": "RETURNED_ID",
  "addNodes": [{"id": "store", "type": "ellipse", "text": "Document index"}],
  "addEdges": [{"id": "write", "from": "worker", "to": "store"}],
  "pulseNodeIds": ["worker"]
}
```

Check the result for errors, warnings, actual IDs, revision and expected connections. Report skipped changes explicitly. Keep the diagram ID available for follow-ups. When only a local `openUrl` is returned, explain that it depends on the running server on that host. It is not a public sharing link.
