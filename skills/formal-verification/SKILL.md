---
name: formal-verification
description: Formally verify the part of a project where a bug costs the most and tests reach the least, and keep that verification true to the code. Create mode finds the target, verifies one property with the tool that fits (a model checker, a prover, a code-level verifier), and leaves a project skill that checks later changes against it. Maintain mode brings the verification back in line after the code, the scope or an ADR changed, and says whether each failure is drift or a real bug. Use for "model-check this race", "prove this invariant", concurrency, retries, state machines, parsers or unsafe code that need more than tests, and "is the model still true to the code". Never start it on your own. Use it when the user asks for it or agrees to it, or when a plan or a ticket names it. When it would help, offer it in one line and wait.
---

# Formal verification

A test checks the cases someone thought to write. Formal verification checks every case in a stated scope. This skill has two modes. Read the file of the mode you run, in full, and follow it.

| Mode | When | Instructions |
| --- | --- | --- |
| **create** | No verification exists for the area yet, or the user names a promise to prove. | [references/create.md](references/create.md) |
| **maintain** | A verify skill exists and the code changed without rechecking it (merges, refactors, a change of scope or of an ADR). | [references/maintain.md](references/maintain.md) |

With no mode named: look for a project skill that runs a model checker, a prover or another verifier against named code. If there is one, run **maintain**. Otherwise run **create**.

What holds in both modes:

- A property that fails on the current code is a finding about the code. Never weaken the property or the model until it passes, and never change product code unless the user asks.
- A check you have never seen fail proves nothing. Show each property failing on a deliberately broken variant of the code it guards.
- Say what is verified, under which bounds and assumptions, and what is left out. A pass covers the model or the bound, not the whole system.
- The project's ADRs state what the code promises. A change of promise is a change of intent: it is the user's call, and it is rewritten in the ADR (`adr-update`) before the property changes.
