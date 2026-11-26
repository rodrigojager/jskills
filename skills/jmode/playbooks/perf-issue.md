### Performance issue

**You own the measurement story. Tie every fix to a measurement.** Do not read the source instead of measuring.

1. Capture a baseline on the real surface. Vet it, and every later number, with `benchmark-checklist`.
2. Find where the time goes before choosing what to change (Pareto First). Then trace the code to ground the hypotheses, and try the performance mantras in order, cheapest first:
   1. Don't do it. Stop work whose result nothing uses.
   2. Do it, but don't do it again.
   3. Do it less.
   4. Do it later.
   5. Do it when they're not looking.
   6. Do it concurrently.
   7. Do it cheaper.

   When an earlier mantra meets the target, stop.
3. Plan the fix from the measurement. When it crosses a function boundary, decide the shape first. Make one change, measure again, and keep it only when the number moves past the noise.
4. Compare the before and after artifacts. "Inconclusive" or the wrong surface is not a pass: say so.
5. Put the measurement in the delivery, then run `playbooks/delivery.md`.

For sustained improvement against a target, use `improve-by-metric`.

**Reply:** the baseline, the number after the fix, the delta, the limiter, and the path of the evidence.
