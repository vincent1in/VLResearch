//! Agent skills VLResearch adds. Each is a complete skill package under
//! `agent-skills/`, which upstream's build bundles with its own, so they need
//! no registration; these tests keep them in both sets and their files intact.

#[cfg(test)]
mod tests {
    use crate::local::agent_skills::{find, skills, AgentSkill, SkillSet};

    const NAMES: [&str; 6] = [
        "orx-metrics",
        "orx-ideas",
        "orx-findings",
        "orx-grill",
        "orx-improve",
        "orx-writing",
    ];

    fn skill(name: &str) -> &'static AgentSkill {
        find(name, SkillSet::Local).unwrap()
    }

    #[test]
    fn both_sets_list_the_skills_with_descriptions() {
        for set in [SkillSet::Local, SkillSet::Full] {
            let names: Vec<_> = skills(set).iter().map(|skill| skill.name).collect();
            for name in NAMES {
                assert!(names.contains(&name), "{name} missing from {set:?}");
            }
        }
        for name in NAMES {
            assert!(
                !skill(name).description().is_empty(),
                "{name} has no description"
            );
        }
    }

    #[test]
    fn the_metrics_helper_prints_what_the_ledger_parses() {
        // The helper's own format string, applied to a typical record.
        let helper = skill("orx-metrics")
            .resources
            .iter()
            .find(|resource| resource.path == "assets/orx_metrics.py")
            .unwrap()
            .content;
        assert!(helper.contains("print(\"ORX_METRIC \" + json.dumps(record)"));
        let line = r#"ORX_METRIC {"step": 3, "train_loss": 0.42, "lr": 0.0003}"#;
        let points = crate::flavor::metrics::parse_line(line);
        let keys: Vec<_> = points.iter().map(|point| point.key.as_str()).collect();
        assert_eq!(keys, ["train_loss", "lr"]);
        assert!(points.iter().all(|point| point.step == Some(3)));
    }

    #[test]
    fn the_writing_skill_links_its_bundled_files() {
        let skill = skill("orx-writing");
        for resource in skill.resources {
            assert!(
                skill.content.contains(resource.path),
                "SKILL.md never mentions {}",
                resource.path
            );
        }
        let scanner = skill
            .resources
            .iter()
            .find(|resource| resource.path == "assets/prose_scan.py")
            .unwrap()
            .content;
        assert!(scanner.starts_with("#!/usr/bin/env python3"));
        assert!(
            !scanner.contains("open(path, \"w"),
            "the scanner must not edit files"
        );
    }
}
