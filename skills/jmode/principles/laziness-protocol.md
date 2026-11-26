# Laziness Protocol

- **Establish the behavior before choosing a source of truth.** Reproduce the same case through each affected entry point and trace where their behavior diverges. Use observed behavior as the baseline, including what the UI communicates to users. For each discrepancy, explain what each path does and who would be affected by changing it. If the requirement leaves the intended behavior unclear, ask which behavior to preserve (in an automatic run, preserve the observed behavior and record that choice). Then make the smallest change that fixes the underlying cause.
- **Consolidate decisions.** Do not repeat the same choice in several places. Put it behind one source of truth and pass the result as a simple flag.
- **Minimize the diff.** Make the smallest change that solves the problem. Fewer lines beat "elegant" boilerplate.
