//! Running planned steps and recording them in the history.

use serde::Serialize;

use crate::exec::run_streaming;
use crate::managers::{Step, brew};
use crate::model::ManagerId;
use crate::store::{self, HistoryEntry};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepOutcome {
    pub managers: Vec<ManagerId>,
    pub packages: Vec<String>,
    pub success: bool,
    /// The password dialog was dismissed.
    pub cancelled: bool,
    pub message: String,
    /// A known reason for the failure, or empty (see `brew::failure_hint`).
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpResult {
    pub success: bool,
    pub cancelled: bool,
    pub steps: Vec<StepOutcome>,
}

/// How a step is shown in the log: the program name and its arguments.
pub fn display_command(step: &Step) -> String {
    let name = step
        .program
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut parts = vec![name];
    parts.extend(step.args.iter().map(|a| {
        // Show helpers by their name, not their full path.
        if a.starts_with('/') {
            a.rsplit('/').next().unwrap_or(a).to_string()
        } else {
            a.clone()
        }
    }));
    parts.join(" ")
}

pub fn execute(
    steps: &[Step],
    trigger: &str,
    action: &str,
    on_line: &mut dyn FnMut(&str),
) -> OpResult {
    let mut outcomes = Vec::new();
    let mut cancelled_any = false;
    for step in steps {
        if cancelled_any {
            break;
        }
        on_line(&format!("$ {}", display_command(step)));
        let out = run_streaming(&step.program, &step.args, on_line);
        let is_pkexec = step.program.file_name().is_some_and(|n| n == "pkexec");
        let cancelled = is_pkexec && matches!(out.code, Some(126));
        cancelled_any |= cancelled;
        let from_brew = step
            .managers
            .iter()
            .any(|m| matches!(m, ManagerId::Brew | ManagerId::BrewCask));
        outcomes.push(StepOutcome {
            managers: step.managers.clone(),
            packages: step.packages.clone(),
            success: out.success,
            cancelled,
            message: if out.success {
                String::new()
            } else if cancelled {
                "cancelled".into()
            } else {
                out.tail()
            },
            hint: if out.success || !from_brew {
                String::new()
            } else {
                brew::failure_hint(&format!("{}\n{}", out.stdout, out.stderr)).into()
            },
        });
    }

    if action != "refresh" {
        let time = store::now();
        let entries: Vec<HistoryEntry> = outcomes
            .iter()
            .map(|o| HistoryEntry {
                time: time.clone(),
                trigger: trigger.into(),
                action: action.into(),
                managers: o.managers.clone(),
                packages: o.packages.clone(),
                success: o.success,
                message: o.message.clone(),
                hint: o.hint.clone(),
            })
            .collect();
        store::append_history(&entries);
    }

    OpResult {
        success: outcomes.iter().all(|o| o.success),
        cancelled: cancelled_any,
        steps: outcomes,
    }
}

impl OpResult {
    /// Nothing went wrong except that the network was not there.
    pub fn only_offline(&self) -> bool {
        let mut failed = self.steps.iter().filter(|s| !s.success).peekable();
        failed.peek().is_some() && failed.all(|s| s.hint == "offline")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn tells_a_run_that_only_lacked_the_network() {
        let step = |success: bool, hint: &str| StepOutcome {
            managers: vec![ManagerId::Brew],
            packages: vec![],
            success,
            cancelled: false,
            message: String::new(),
            hint: hint.into(),
        };
        let result = |steps: Vec<StepOutcome>| OpResult {
            success: steps.iter().all(|s| s.success),
            cancelled: false,
            steps,
        };
        assert!(result(vec![step(false, "offline"), step(true, "")]).only_offline());
        assert!(!result(vec![step(false, "offline"), step(false, "")]).only_offline());
        assert!(!result(vec![step(false, "needs-password")]).only_offline());
        assert!(!result(vec![step(true, "")]).only_offline());
    }

    #[test]
    fn shows_helper_names() {
        let step = Step {
            managers: vec![ManagerId::Apt],
            program: PathBuf::from("/usr/bin/pkexec"),
            args: vec![
                "/usr/lib/suisha/suisha-root".into(),
                "--apt-install".into(),
                "git".into(),
            ],
            packages: vec!["git".into()],
        };
        assert_eq!(
            display_command(&step),
            "pkexec suisha-root --apt-install git"
        );
    }
}
