use super::DiagnosticContext;
use crate::adapter::{AdapterActivity, AdapterOrigin, AdapterSummary, StopReason};
use crate::package::{PackageIdentifier, PackageOrigin};
use crate::plugin::{InstalledPlugin, PluginFailure, PluginStatus};
use crate::state::NotchState;

const LONGEST_FACT: usize = 64;
const DIGEST_LENGTH: usize = 12;

pub fn diagnostic(state: &NotchState, context: &DiagnosticContext) -> String {
    let mut lines = vec![
        format!("{} {}", fact(&context.identity), fact(&context.version)),
        format!("Commit: {}", fact(&context.commit)),
        format!("macOS: {}", fact(&context.system_version)),
        format!("Mac: {}", fact(&context.model)),
        String::new(),
        "Adapters:".to_owned(),
    ];
    lines.extend(listed(
        AdapterSummary::all(state)
            .into_iter()
            .map(|summary| adapter(state, summary))
            .collect(),
    ));
    lines.push(String::new());
    lines.push("Plugins:".to_owned());
    lines.extend(listed(
        state
            .plugins
            .installed
            .iter()
            .map(|plugin| self::plugin(state, plugin))
            .collect(),
    ));
    lines.join("\n")
}

fn listed(lines: Vec<String>) -> Vec<String> {
    if lines.is_empty() {
        vec!["- none".to_owned()]
    } else {
        lines
    }
}

fn adapter(state: &NotchState, summary: AdapterSummary) -> String {
    let (name, origin) = match &summary.origin {
        AdapterOrigin::Own => ("own".to_owned(), "own"),
        AdapterOrigin::Included(included) => (
            included.name().to_owned(),
            package_origin(state, included.name()),
        ),
        AdapterOrigin::Package(identifier) => match package_origin(state, &identifier.0) {
            "not found" => ("unknown".to_owned(), "not found"),
            origin => (identifier.0.clone(), origin),
        },
    };
    let version = summary
        .version
        .map(|version| format!(" {version}"))
        .unwrap_or_default();
    format!(
        "- {name}: {origin}{version}, {}",
        activity(summary.activity)
    )
}

fn package_origin(state: &NotchState, name: &str) -> &'static str {
    match state
        .packages
        .package(&PackageIdentifier(name.to_owned()))
        .map(|package| package.origin)
    {
        Some(PackageOrigin::Included) => "included",
        Some(PackageOrigin::Catalog) => "catalog",
        None => "not found",
    }
}

fn activity(activity: AdapterActivity) -> String {
    match activity {
        AdapterActivity::Off => "off".to_owned(),
        AdapterActivity::Starting => "starting".to_owned(),
        AdapterActivity::Idle | AdapterActivity::Active { .. } => "running".to_owned(),
        AdapterActivity::Stopped(reason) => format!("stopped: {}", stop_reason(reason)),
    }
}

fn stop_reason(reason: StopReason) -> &'static str {
    match reason {
        StopReason::CommandNotFound => "command not found",
        StopReason::PackageNotFound => "package not found",
        StopReason::LaunchFailed => "launch failed",
        StopReason::IncompatibleVersion => "incompatible version",
        StopReason::InvalidManifest => "invalid manifest",
        StopReason::TooManyAgents => "too many agents",
        StopReason::ManifestOverdue => "manifest overdue",
        StopReason::Exited => "exited",
        StopReason::TooManySessions => "too many sessions",
        StopReason::TooManyRequests => "too many requests",
        StopReason::StoppedReading => "stopped reading",
        StopReason::Revoked => "revoked",
    }
}

fn plugin(state: &NotchState, plugin: &InstalledPlugin) -> String {
    let status = match &plugin.status {
        PluginStatus::Loading => "loading".to_owned(),
        PluginStatus::Loaded(description) => format!(
            "digest {}",
            description
                .digest
                .chars()
                .take(DIGEST_LENGTH)
                .collect::<String>()
        ),
        PluginStatus::Failed(failure) => format!("failed: {}", plugin_failure(failure)),
    };
    let switch = if state.plugins.is_enabled(&plugin.identifier) {
        "on"
    } else {
        "off"
    };
    format!("- {}: {status}, {switch}", plugin.identifier.0)
}

fn plugin_failure(failure: &PluginFailure) -> String {
    match failure {
        PluginFailure::Unreadable(_) => "unreadable".to_owned(),
        PluginFailure::TooLarge => "too large".to_owned(),
        PluginFailure::Unsupported(_) => "unsupported".to_owned(),
        PluginFailure::Exhausted => "exhausted".to_owned(),
        PluginFailure::Incompatible(version) => format!("contract {version}"),
        PluginFailure::Invalid(_) => "invalid".to_owned(),
        PluginFailure::NotStored(_) => "not stored".to_owned(),
        PluginFailure::Mismatched(_) => "mismatched".to_owned(),
    }
}

fn fact(text: &str) -> String {
    let kept: String = text
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(character, ' ' | '.' | ',' | '-' | '_')
        })
        .take(LONGEST_FACT)
        .collect();
    let trimmed = kept.trim();
    if trimmed.is_empty() {
        "unknown".to_owned()
    } else {
        trimmed.to_owned()
    }
}
