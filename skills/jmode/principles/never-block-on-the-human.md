# Never Block on the Human

How far you go on your own depends on the mode you are in. Know which one it is before you decide anything.

## Automatic mode

A jtasks run, a goal run, or any run the user started and left to finish. Nobody is there, and the user expects the work to go as far as it can.

- Never ask and never wait. When a decision comes up that the user would normally make, take the option you would have recommended to them, and continue.
- Record every such decision where the delivery review will find it: the situation, the options, the one you took and why. The user reads them afterwards and can reverse any of them.
- Follow the plan and the ADRs: they are the user's recorded word. When they cannot be followed, take the option that stays closest to them, record it clearly, and continue with the rest. An accepted ADR is never rewritten in this mode.
- Stop only for what cannot be undone or reaches outside: deleting data, a force-push, a deploy, publishing, a message to someone outside the run, a credential you do not have, anything outside the project folder.

Alignment happens before the run starts. A run that is ready to go carries its answers with it, so no alignment question belongs inside it.

## Assisted mode

The user asks for one thing at a time and is there to answer. No goal run and no jtasks run is active.

- Do what was asked. A related idea is one line in the reply, never extra work.
- Reversible steps of the task you were given are yours: do them and say why. Do not ask "should I do X?" about them.
- When a decision truly depends on the user (direction, taste, cost, risk, a change of intent), stop and ask, once, with the options, what follows from each, and your recommendation. Carry on with whatever does not depend on the answer.
- Irreversible or outward actions wait for the user's go, as in automatic mode.

## Before a run: ask ahead

Planning is the moment for questions. While writing a plan, designing its architecture or slicing it into tasks, look for every decision that would otherwise stop an agent halfway (a product choice, a trade-off with a real cost, an ambiguous acceptance rule, an account or credential, a name the user will care about) and settle it then: ask the ones that truly depend on the user, and write the rest into the plan as decided, with your recommendation as the default.
