//! Command search (FR-012, research R-7).
use crate::catalogue::{Command, Workspace};

/// One search result with its location.
pub struct Hit {
    pub tab: &'static str,
    pub category: &'static str,
    pub command: &'static Command,
}

/// The rank of a command for the query, lower is better. `None` = no match.
fn rank(cmd: &Command, q: &str) -> Option<u8> {
    let label = cmd.label.to_lowercase();
    if label.starts_with(q) {
        Some(0)
    } else if label.split_whitespace().any(|w| w.starts_with(q)) {
        Some(1)
    } else if cmd.synonyms.iter().any(|s| s.to_lowercase().starts_with(q)) {
        Some(2)
    } else if label.contains(q) {
        Some(3)
    } else {
        None
    }
}

/// The commands of the workspace that agree with the query, best rank first. Case is ignored.
/// Each command shows one time only.
pub fn search(query: &str, workspace: &'static Workspace) -> Vec<Hit> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u8, Hit)> = Vec::new();
    for (tab, cat, cmd) in workspace.commands() {
        if hits.iter().any(|(_, h)| h.command.label == cmd.label) {
            continue;
        }
        if let Some(r) = rank(cmd, &q) {
            let hit = Hit {
                tab: tab.name,
                category: cat.name,
                command: cmd,
            };
            hits.push((r, hit));
        }
    }
    // A stable sort keeps the catalogue sequence in one rank.
    hits.sort_by_key(|(r, _)| *r);
    hits.into_iter().map(|(_, h)| h).collect()
}

#[cfg(test)]
mod tests {

    #[test]
    fn segment_finds_line_first() {
        assert_eq!(labels("segment").first(), Some(&"Line"));
    }

    use super::*;
    use crate::catalogue::CATALOGUE;

    fn labels(q: &str) -> Vec<&'static str> {
        search(q, &CATALOGUE[0])
            .iter()
            .map(|h| h.command.label)
            .collect()
    }

    #[test]
    fn fil_finds_fillet_in_the_first_three() {
        let hits = search("fil", &CATALOGUE[0]);
        let fillet = hits.iter().take(3).find(|h| h.command.label == "Fillet");
        assert!(fillet.is_some_and(|h| h.tab == "Sketch" && h.category == "Modify"));
    }

    #[test]
    fn moved_commands_show_their_new_category() {
        for (label, category) in [
            ("Move", "Arrange"),
            ("Rotate", "Arrange"),
            ("Scale", "Arrange"),
            ("Copy", "Arrange"),
            ("Reference Image", "Insert"),
            ("Import Drawing", "Insert"),
        ] {
            let hits = search(label, &CATALOGUE[0]);
            let hit = hits.iter().find(|h| h.command.label == label);
            assert!(hit.is_some_and(|h| h.category == category), "{label}");
        }
    }

    #[test]
    fn synonym_round_finds_fillet_and_circle() {
        let l = labels("round");
        assert!(l.contains(&"Fillet") && l.contains(&"Circle"));
    }

    #[test]
    fn no_match_gives_no_result() {
        assert!(labels("zzz").is_empty());
        assert!(labels("  ").is_empty());
    }

    #[test]
    fn case_is_ignored_and_label_start_is_first() {
        assert_eq!(labels("FIL"), labels("fil"));
        assert_eq!(labels("lin").first(), Some(&"Line"));
    }
}
