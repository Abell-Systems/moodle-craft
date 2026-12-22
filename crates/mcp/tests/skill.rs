//! The skill that teaches an AI client the craft must stay in step with the server it drives.

use std::collections::BTreeSet;

const SKILL: &str = include_str!("../../../skills/moodle-craft-course/SKILL.md");

fn tool_names() -> BTreeSet<String> {
    moodle_craft_mcp::tools::list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
}

/// Backticked snake_case words, which is how the skill names tools.
fn named_in_skill() -> BTreeSet<String> {
    SKILL
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|w| w.contains('_') && w.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .map(String::from)
        .collect()
}

#[test]
fn should_name_only_tools_the_server_has_when_the_skill_mentions_one() {
    let tools = tool_names();
    for name in named_in_skill() {
        assert!(tools.contains(&name), "the skill names `{name}`, which the server does not offer");
    }
}

#[test]
fn should_mention_every_tool_when_the_server_gains_one() {
    let named = named_in_skill();
    for name in tool_names() {
        assert!(named.contains(&name), "the skill never mentions `{name}`");
    }
}

#[test]
fn should_start_with_the_frontmatter_a_skill_needs_when_loaded_by_a_client() {
    assert!(SKILL.starts_with("---\nname: moodle-craft-course\ndescription: "));
    assert_eq!(SKILL.matches("\n---\n").count(), 1, "frontmatter must close once");
}

#[test]
fn should_never_promise_what_the_ai_cannot_do_when_describing_approval() {
    for forbidden in ["approve_question", "build_course", "accept_draft"] {
        assert!(!SKILL.contains(forbidden), "{forbidden}");
    }
}
