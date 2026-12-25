//! Agent skills VLResearch adds to upstream's bundled set. Each is a complete
//! skill package under `agent-skills/`; `local::agent_skills::skills` hands
//! its lists to [`add_to`] (one hook line).

use crate::local::agent_skills::{AgentSkill, AgentSkillResource};

pub(crate) const GRILL: AgentSkill = AgentSkill {
    name: "orx-grill",
    description: "Agree on a research brief with the user before spending compute. Use at the start of a research goal, when a launch says the brief is missing or unconfirmed, or when the goal changes.",
    content: include_str!("../../agent-skills/orx-grill/SKILL.md"),
    resources: &[],
};

pub(crate) const IMPROVE: AgentSkill = AgentSkill {
    name: "orx-improve",
    description: "Improve a metric over several experiments: report ORX_METRIC lines, queue ideas, run them, keep what held up, record findings. Use when run code reports scores, when choosing the next experiment, or when asked what has been tried.",
    content: include_str!("../../agent-skills/orx-improve/SKILL.md"),
    resources: &[AgentSkillResource {
        path: "assets/orx_metrics.py",
        content: include_str!("../../agent-skills/orx-improve/assets/orx_metrics.py"),
    }],
};

pub(crate) const WRITING: AgentSkill = AgentSkill {
    name: "orx-writing",
    description: "Edit prose for precision and strip machine-writing patterns: inflated claims, vague attribution, stock phrasing, staged reveals, slogans, recap boxes. Prefer figures to equations, derive step by step, and name each quantity specifically, with its formula or a link each time. Use before finishing a paper, report, finding, brief or long reply, when explaining math, or when revising a manuscript.",
    content: include_str!("../../agent-skills/orx-writing/SKILL.md"),
    resources: &[
        AgentSkillResource {
            path: "references/patterns.md",
            content: include_str!("../../agent-skills/orx-writing/references/patterns.md"),
        },
        AgentSkillResource {
            path: "assets/prose_scan.py",
            content: include_str!("../../agent-skills/orx-writing/assets/prose_scan.py"),
        },
    ],
};

/// VLResearch's skills, in the order they are listed.
const SKILLS: [&AgentSkill; 3] = [&GRILL, &IMPROVE, &WRITING];

/// Adds VLResearch's skills to an upstream skill list, right after
/// `orx-results` (or at the end if upstream renames it).
pub(crate) fn add_to(skills: &mut Vec<&'static AgentSkill>) {
    let at = skills
        .iter()
        .position(|skill| skill.name == "orx-results")
        .map_or(skills.len(), |index| index + 1);
    for (offset, skill) in SKILLS.into_iter().enumerate() {
        if skills.iter().all(|existing| existing.name != skill.name) {
            skills.insert(at + offset, skill);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::local::agent_skills::{skills, SkillSet};

    #[test]
    fn both_sets_list_the_skills_after_results() {
        for set in [SkillSet::Local, SkillSet::Full] {
            let names: Vec<_> = skills(set).iter().map(|skill| skill.name).collect();
            let results = names
                .iter()
                .position(|name| *name == "orx-results")
                .unwrap();
            assert_eq!(
                names[results + 1..results + 4],
                ["orx-grill", "orx-improve", "orx-writing"]
            );
        }
    }

    #[test]
    fn the_metrics_helper_prints_what_the_ledger_parses() {
        // The helper's own format string, applied to a typical record.
        let helper = super::IMPROVE.resources[0].content;
        assert!(helper.contains("print(\"ORX_METRIC \" + json.dumps(record)"));
        let line = r#"ORX_METRIC {"step": 3, "train_loss": 0.42, "lr": 0.0003}"#;
        let points = crate::flavor::metrics::parse_line(line);
        let keys: Vec<_> = points.iter().map(|point| point.key.as_str()).collect();
        assert_eq!(keys, ["train_loss", "lr"]);
        assert!(points.iter().all(|point| point.step == Some(3)));
    }

    #[test]
    fn the_writing_skill_links_its_bundled_files() {
        let skill = &super::WRITING;
        for resource in skill.resources {
            assert!(
                skill.content.contains(resource.path),
                "SKILL.md never mentions {}",
                resource.path
            );
        }
        let scanner = skill.resources[1].content;
        assert!(scanner.starts_with("#!/usr/bin/env python3"));
        assert!(
            !scanner.contains("open(path, \"w"),
            "the scanner must not edit files"
        );
    }
}
