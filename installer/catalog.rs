pub const AGENTS: [&str; 3] = ["claude", "codex", "opencode"];
pub const STANDARD: [&str; 9] = [
    "council",
    "decision-brief",
    "existing-solutions-scout",
    "fix-tool",
    "grill-with-docs",
    "plan-to-html",
    "safe-cleanup",
    "ship-release",
    "to-plan",
];
pub const TASKS: [&str; 3] = ["estimate-jtasks", "jtasks", "to-jtasks"];
/// The skills the `jmode` key installs together: the operating mode and everything it routes to.
pub const JMODE: [&str; 29] = [
    "adr-update",
    "architect-it",
    "arena",
    "benchmark-checklist",
    "blast-radius",
    "break-it",
    "bro",
    "bugfix",
    "register-changelog",
    "code-standards",
    "codebase-design",
    "correct",
    "formal-verification",
    "improve-by-reference",
    "improve-by-metric",
    "how",
    "improve-codebase-architecture",
    "jmode",
    "pre-merge-review",
    "pr-preflight",
    "prototype",
    "research",
    "resume-note",
    "learn-from-session",
    "sharpen",
    "improve-by-critics",
    "teach",
    "strict-code-audit",
    "why",
];
/// Each optional key and the skill folders it installs.
pub const OPTIONAL: [(&str, &[&str]); 4] = [
    ("excaliflow", &["excaliflow"]),
    ("jdeslop", &["jdeslop"]),
    ("jjuicer", &["juice-it-up"]),
    ("jmode", &JMODE),
];
/// The optional keys that also name a bundled executable.
pub const OPTIONAL_BINARIES: [&str; 2] = ["jdeslop", "jjuicer"];

pub fn standard(agent: &str) -> Vec<(String, String)> {
    STANDARD
        .into_iter()
        .map(|skill| (skill.to_string(), format!("skills/{skill}")))
        .chain([(
            "jproject".to_string(),
            "tools/jproject/skills/jproject".to_string(),
        )])
        .chain(TASKS.into_iter().map(|skill| {
            (
                skill.to_string(),
                format!("tools/jtasks/skills/{agent}/{skill}"),
            )
        }))
        .collect()
}

pub fn optional(key: &str) -> Vec<(String, String)> {
    OPTIONAL
        .iter()
        .filter(|(name, _)| *name == key)
        .flat_map(|(_, skills)| skills.iter())
        .map(|skill| (skill.to_string(), format!("skills/{skill}")))
        .collect()
}
