use crate::{AppInfo, AppSuggestion, ErrorBody, ErrorCode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct AppTargetSpec {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl AppTargetSpec {
    pub fn name(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            bundle_id: None,
            path: None,
        }
    }

    pub fn bundle_id(bundle_id: impl Into<String>) -> Self {
        Self {
            name: None,
            bundle_id: Some(bundle_id.into()),
            path: None,
        }
    }

    pub fn path(path: impl Into<String>) -> Self {
        Self {
            name: None,
            bundle_id: None,
            path: Some(path.into()),
        }
    }

    pub fn display(&self) -> &str {
        self.name
            .as_deref()
            .or(self.bundle_id.as_deref())
            .or(self.path.as_deref())
            .unwrap_or("")
    }
}

pub fn match_app(apps: &[AppInfo], target: &AppTargetSpec) -> Result<AppInfo, ErrorBody> {
    let apps = dedupe_apps(apps);
    let query = target.display();
    if query.trim().is_empty() {
        return Err(ErrorBody::new(
            ErrorCode::InvalidArguments,
            "app name, --bundle-id, or --path is required",
        ));
    }

    if let Some(path) = target.path.as_deref() {
        return match_candidates(
            query,
            apps.iter().filter(|app| app.path.as_deref() == Some(path)),
            apps.iter().filter(|app| fuzzy_app_match(app, path)),
        );
    }
    if let Some(bundle_id) = target.bundle_id.as_deref() {
        return match_candidates(
            query,
            apps.iter()
                .filter(|app| app.bundle_id.eq_ignore_ascii_case(bundle_id)),
            apps.iter().filter(|app| fuzzy_app_match(app, bundle_id)),
        );
    }

    let Some(name) = target.name.as_deref() else {
        return Err(ErrorBody::new(
            ErrorCode::InvalidArguments,
            "app name, --bundle-id, or --path is required",
        ));
    };

    for stage in [NameMatchStage::Exact, NameMatchStage::CaseInsensitive] {
        let matches = apps
            .iter()
            .filter(|app| name_stage_match(app, name, stage))
            .collect::<Vec<_>>();
        if !matches.is_empty() {
            return result_for_matches(query, matches);
        }
    }

    match_candidates(
        query,
        apps.iter().filter(|app| fuzzy_app_match(app, name)),
        apps.iter().filter(|app| suggestion_match(app, name)),
    )
}

fn match_candidates<'a, M, S>(query: &str, matches: M, suggestions: S) -> Result<AppInfo, ErrorBody>
where
    M: Iterator<Item = &'a AppInfo>,
    S: Iterator<Item = &'a AppInfo>,
{
    let matches = matches.collect::<Vec<_>>();
    if !matches.is_empty() {
        return result_for_matches(query, matches);
    }
    Err(
        ErrorBody::new(ErrorCode::AppNotFound, format!("No app matched '{query}'."))
            .with_recovery("Check the app name, install the app, or use --bundle-id/--path.")
            .with_suggestions(suggestions.take(8).map(app_suggestion).collect()),
    )
}

fn result_for_matches(query: &str, matches: Vec<&AppInfo>) -> Result<AppInfo, ErrorBody> {
    match matches.as_slice() {
        [app] => Ok((*app).clone()),
        _ => Err(ErrorBody::new(
            ErrorCode::AmbiguousApp,
            format!("Multiple apps matched '{query}'."),
        )
        .with_recovery("Use an exact app name or --bundle-id.")
        .with_suggestions(matches.into_iter().take(8).map(app_suggestion).collect())),
    }
}

#[derive(Clone, Copy)]
enum NameMatchStage {
    Exact,
    CaseInsensitive,
}

fn name_stage_match(app: &AppInfo, query: &str, stage: NameMatchStage) -> bool {
    match stage {
        NameMatchStage::Exact => app.name == query || app.bundle_id == query,
        NameMatchStage::CaseInsensitive => {
            app.name.eq_ignore_ascii_case(query) || app.bundle_id.eq_ignore_ascii_case(query)
        }
    }
}

fn fuzzy_app_match(app: &AppInfo, query: &str) -> bool {
    let query = normalize(query);
    if query.is_empty() {
        return false;
    }
    normalize(&app.name).contains(&query)
        || normalize(&app.bundle_id).contains(&query)
        || app
            .path
            .as_deref()
            .is_some_and(|path| normalize(path).contains(&query))
}

fn suggestion_match(app: &AppInfo, query: &str) -> bool {
    let query = normalize(query);
    if query.is_empty() {
        return false;
    }
    normalize(&app.name)
        .split_whitespace()
        .any(|part| part.starts_with(&query))
        || is_subsequence(&query, &normalize(&app.name))
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = needle.chars();
    let Some(mut current) = chars.next() else {
        return true;
    };
    for ch in haystack.chars() {
        if ch == current {
            let Some(next) = chars.next() else {
                return true;
            };
            current = next;
        }
    }
    false
}

fn normalize(value: &str) -> String {
    value.to_ascii_lowercase().replace(['-', '_', '.'], " ")
}

fn app_suggestion(app: &AppInfo) -> AppSuggestion {
    AppSuggestion {
        name: app.name.clone(),
        bundle_id: app.bundle_id.clone(),
        path: app.path.clone(),
        running: app.running,
    }
}

fn dedupe_apps(apps: &[AppInfo]) -> Vec<AppInfo> {
    let mut deduped = BTreeMap::<String, AppInfo>::new();
    for app in apps {
        let key = if !app.bundle_id.is_empty() {
            format!("bundle:{}", app.bundle_id.to_ascii_lowercase())
        } else if let Some(path) = &app.path {
            format!("path:{path}")
        } else {
            format!("name:{}", app.name.to_ascii_lowercase())
        };
        match deduped.get(&key) {
            Some(existing) if existing.running && !app.frontmost => {}
            _ => {
                deduped.insert(key, app.clone());
            }
        }
    }
    deduped.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, bundle_id: &str, path: &str, running: bool) -> AppInfo {
        AppInfo {
            name: name.to_string(),
            bundle_id: bundle_id.to_string(),
            pid: running.then_some(42),
            running,
            frontmost: false,
            path: Some(path.to_string()),
        }
    }

    fn sample_apps() -> Vec<AppInfo> {
        vec![
            app(
                "Brave Browser",
                "com.brave.Browser",
                "/Applications/Brave Browser.app",
                true,
            ),
            app(
                "TextEdit",
                "com.apple.TextEdit",
                "/System/Applications/TextEdit.app",
                false,
            ),
            app(
                "Calculator",
                "com.apple.calculator",
                "/System/Applications/Calculator.app",
                false,
            ),
        ]
    }

    #[test]
    fn matches_exact_app_name() {
        let matched = match_app(&sample_apps(), &AppTargetSpec::name("TextEdit")).expect("match");
        assert_eq!(matched.bundle_id, "com.apple.TextEdit");
    }

    #[test]
    fn matches_case_insensitive_app_name() {
        let matched = match_app(&sample_apps(), &AppTargetSpec::name("calculator")).expect("match");
        assert_eq!(matched.name, "Calculator");
    }

    #[test]
    fn matches_unambiguous_partial_app_name() {
        let matched = match_app(&sample_apps(), &AppTargetSpec::name("Brave")).expect("match");
        assert_eq!(matched.bundle_id, "com.brave.Browser");
    }

    #[test]
    fn matches_explicit_bundle_id() {
        let matched = match_app(
            &sample_apps(),
            &AppTargetSpec::bundle_id("com.brave.browser"),
        )
        .expect("match");
        assert_eq!(matched.name, "Brave Browser");
    }

    #[test]
    fn matches_explicit_app_path() {
        let matched = match_app(
            &sample_apps(),
            &AppTargetSpec::path("/System/Applications/TextEdit.app"),
        )
        .expect("match");
        assert_eq!(matched.name, "TextEdit");
    }

    #[test]
    fn returns_ambiguous_app_for_multiple_partial_matches() {
        let mut apps = sample_apps();
        apps.push(app(
            "Brave Browser Beta",
            "com.brave.Browser.beta",
            "/Applications/Brave Browser Beta.app",
            false,
        ));

        let error = match_app(&apps, &AppTargetSpec::name("Brave")).expect_err("ambiguous");
        assert_eq!(error.code, ErrorCode::AmbiguousApp);
        assert_eq!(error.suggestions.expect("suggestions").len(), 2);
    }

    #[test]
    fn returns_app_not_found_with_suggestions() {
        let error = match_app(&sample_apps(), &AppTargetSpec::name("TxtEdt")).expect_err("missing");
        assert_eq!(error.code, ErrorCode::AppNotFound);
        assert_eq!(
            error.suggestions.expect("suggestions")[0].bundle_id,
            "com.apple.TextEdit"
        );
    }
}
