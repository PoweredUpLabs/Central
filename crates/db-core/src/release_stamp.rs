//! Release tag validation for `scripts/release.sh` (DEV.OPS.020.203.BLD).
//!
//! Staging/dev GitHub releases use date/build stamps (`vYY.MM.DD` / `vYY.MM.DDbX`).
//! Production releases use SemVer git tags (`vMAJOR.MINOR.PATCH`) with the promoting
//! build stamp recorded in SemVer build metadata and release notes.

use std::cmp::Ordering;
use std::fmt;

/// Release channel (staging default for workflow parity).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseChannel {
    Staging,
    Dev,
    Production,
}

impl ReleaseChannel {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "production" | "prod" => Self::Production,
            "dev" | "development" => Self::Dev,
            _ => Self::Staging,
        }
    }
}

impl fmt::Display for ReleaseChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Staging => f.write_str("staging"),
            Self::Dev => f.write_str("dev"),
            Self::Production => f.write_str("production"),
        }
    }
}

/// Outcome of validating a release tag for a channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedReleaseTag {
    /// Tag passed to `gh release` (may include `+build.` metadata on production).
    pub gh_tag: String,
    /// Date/build stamp this production release promotes (always set for production).
    pub build_stamp: Option<String>,
    /// SemVer portion without leading `v` (production only).
    pub semver: Option<String>,
}

/// Returns true when `stamp` is a batch stamp (`vYY.MM.DD` / `vYY.MM.DDbX`).
pub fn is_build_number_stamp(stamp: &str) -> bool {
    let Some(rest) = stamp.strip_prefix('v') else {
        return false;
    };
    let (date, batch) = match rest.split_once('b') {
        None => (rest, None),
        Some((d, b)) => {
            if b.is_empty() || !b.chars().all(|c| c.is_ascii_digit()) {
                return false;
            }
            if let Ok(n) = b.parse::<u32>() {
                if n == 0 {
                    return false;
                }
            } else {
                return false;
            }
            (d, Some(b))
        }
    };
    let mut parts = date.split('.');
    let yy = parts.next().unwrap_or("");
    let mm = parts.next().unwrap_or("");
    let dd = parts.next().unwrap_or("");
    if parts.next().is_some() {
        return false;
    }
    if yy.len() != 2 || !yy.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let Ok(month) = mm.parse::<u32>() else {
        return false;
    };
    let Ok(day) = dd.parse::<u32>() else {
        return false;
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return false;
    }
    let _ = batch;
    true
}

/// True when `stamp` looks like `vMAJOR.MINOR.PATCH` with optional pre-release / build metadata.
pub fn is_semver_release_tag(stamp: &str) -> bool {
    let Some(rest) = stamp.strip_prefix('v') else {
        return false;
    };
    if is_build_number_stamp(stamp) {
        return false;
    }
    let (core, _meta) = split_semver_prerelease_build(rest);
    let mut parts = core.split('.');
    let majors = [parts.next(), parts.next(), parts.next()];
    if parts.next().is_some() {
        return false;
    }
    majors
        .iter()
        .all(|p| p.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())))
}

fn split_semver_prerelease_build(rest: &str) -> (&str, Option<&str>) {
    let (head, tail) = match rest.split_once('+') {
        Some(pair) => pair,
        None => (rest, ""),
    };
    let core = head.split_once('-').map_or(head, |(c, _)| c);
    if tail.is_empty() {
        (core, None)
    } else {
        (core, Some(tail))
    }
}

/// Build the canonical GitHub tag for production, embedding the promoting build stamp.
pub fn production_gh_tag(semver_stamp: &str, build_stamp: &str) -> Result<String, String> {
    if !is_semver_release_tag(semver_stamp) {
        return Err(format!(
            "production stamp must be SemVer like v1.0.0 (got '{semver_stamp}')"
        ));
    }
    if !is_build_number_stamp(build_stamp) {
        return Err(format!(
            "build stamp must look like v26.12.08b2 (got '{build_stamp}')"
        ));
    }
    if let Some((_, existing)) = semver_stamp.split_once('+') {
        if existing.contains("build.") {
            return Ok(semver_stamp.to_string());
        }
        return Ok(format!("{semver_stamp}+build.{build_stamp}"));
    }
    Ok(format!("{semver_stamp}+build.{build_stamp}"))
}

/// Pacman `epoch` for Arch packages once app SemVer becomes `pkgver` on production cuts.
/// Staging batch stamps (e.g. `26.12.02b3`) without epoch sort above `0.1.0` lexically; epoch
/// `1` forces upgrades from pre-policy installs.
pub const PACMAN_EPOCH: u32 = 1;

/// True when `left` is the preferred pacman ordering over `right` (same `epoch` / `pkgrel`).
pub fn pacman_version_prefers(
    left_epoch: u32,
    left_pkgver: &str,
    right_epoch: u32,
    right_pkgver: &str,
) -> bool {
    if left_epoch != right_epoch {
        return left_epoch > right_epoch;
    }
    compare_pkgver_segments(left_pkgver, right_pkgver) == Ordering::Greater
}

fn compare_pkgver_segments(left: &str, right: &str) -> Ordering {
    let left_parts: Vec<&str> = left.split(&['.', '-']).collect();
    let right_parts: Vec<&str> = right.split(&['.', '-']).collect();
    let n = left_parts.len().max(right_parts.len());
    for i in 0..n {
        let l = left_parts.get(i).copied().unwrap_or("0");
        let r = right_parts.get(i).copied().unwrap_or("0");
        let lnum = l.parse::<u64>().ok();
        let rnum = r.parse::<u64>().ok();
        let ord = match (lnum, rnum) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => l.cmp(r),
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    Ordering::Equal
}

/// Strip pacman `epoch:pkgver`, git `+build.` metadata, and an optional leading `v`.
pub fn normalize_release_label(raw: &str) -> String {
    let mut s = raw.trim();
    if let Some((_, ver)) = s.split_once(':') {
        s = ver;
    }
    s = s.split('+').next().unwrap_or(s);
    s.trim_start_matches('v').to_string()
}

/// Status-bar / CLI label: app SemVer plus optional batch stamp (versioning.md §0).
pub fn format_app_and_batch_label(app_semver: &str, batch_stamp: &str) -> String {
    if batch_stamp.is_empty() || batch_stamp == "dev" {
        app_semver.to_string()
    } else {
        let stamp = if batch_stamp.starts_with('v') {
            batch_stamp.to_string()
        } else {
            format!("v{batch_stamp}")
        };
        format!("{app_semver} · {stamp}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BuildStampParts {
    yy: u32,
    mm: u32,
    dd: u32,
    batch: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AppSemverParts {
    major: u32,
    minor: u32,
    patch: u32,
    prerelease: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParsedRelease {
    BuildStamp(BuildStampParts),
    AppSemver(AppSemverParts),
}

fn parse_build_stamp_parts(stamp: &str) -> Option<BuildStampParts> {
    let tagged = if stamp.starts_with('v') {
        stamp.to_string()
    } else {
        format!("v{stamp}")
    };
    if !is_build_number_stamp(&tagged) {
        return None;
    }
    let rest = tagged.strip_prefix('v')?;
    let (date, batch) = match rest.split_once('b') {
        None => (rest, 0u32),
        Some((d, b)) => (d, b.parse().ok()?),
    };
    let mut parts = date.split('.');
    let yy = parts.next()?.parse().ok()?;
    let mm = parts.next()?.parse().ok()?;
    let dd = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(BuildStampParts { yy, mm, dd, batch })
}

fn parse_app_semver_parts(raw: &str) -> Option<AppSemverParts> {
    let norm = normalize_release_label(raw);
    if parse_build_stamp_parts(&norm).is_some() {
        return None;
    }
    let (core, pre) = norm
        .split_once('-')
        .map_or((norm.as_str(), None), |(c, p)| (c, Some(p)));
    let mut nums = core.split('.');
    let major = nums.next()?.parse().ok()?;
    let minor = nums.next()?.parse().ok()?;
    let patch = nums.next()?.parse().ok()?;
    if nums.next().is_some() {
        return None;
    }
    let prerelease = pre
        .map(|p| p.split('.').map(str::to_string).collect())
        .unwrap_or_default();
    Some(AppSemverParts {
        major,
        minor,
        patch,
        prerelease,
    })
}

fn parse_release_label(raw: &str) -> Option<ParsedRelease> {
    if let Some(stamp) = parse_build_stamp_parts(raw) {
        return Some(ParsedRelease::BuildStamp(stamp));
    }
    parse_app_semver_parts(raw).map(ParsedRelease::AppSemver)
}

fn cmp_build_stamp(left: &BuildStampParts, right: &BuildStampParts) -> Ordering {
    (left.yy, left.mm, left.dd, left.batch).cmp(&(right.yy, right.mm, right.dd, right.batch))
}

fn compare_prerelease_tokens(left: &str, right: &str) -> Ordering {
    match (left.parse::<u64>(), right.parse::<u64>()) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => {
            let rank = |s: &str| match s {
                "nightly" => 0,
                "rc" => 1,
                "beta" => 2,
                _ => 3,
            };
            rank(left).cmp(&rank(right)).then_with(|| left.cmp(right))
        }
    }
}

fn cmp_prerelease_chain(left: &[String], right: &[String]) -> Ordering {
    if left.is_empty() && right.is_empty() {
        return Ordering::Equal;
    }
    if left.is_empty() {
        return Ordering::Greater;
    }
    if right.is_empty() {
        return Ordering::Less;
    }
    for (l, r) in left.iter().zip(right.iter()) {
        let ord = compare_prerelease_tokens(l, r);
        if ord != Ordering::Equal {
            return ord;
        }
    }
    left.len().cmp(&right.len())
}

fn cmp_app_semver(left: &AppSemverParts, right: &AppSemverParts) -> Ordering {
    (left.major, left.minor, left.patch)
        .cmp(&(right.major, right.minor, right.patch))
        .then_with(|| cmp_prerelease_chain(&left.prerelease, &right.prerelease))
}

/// Whether `latest` sorts above `running` for update checks (build stamps + SemVer pre-releases).
pub fn release_is_newer(latest: &str, running: &str) -> bool {
    let latest = latest.trim();
    let running = running.trim();
    if latest.is_empty() || running.is_empty() || latest == running {
        return false;
    }
    match (parse_release_label(latest), parse_release_label(running)) {
        (Some(ParsedRelease::BuildStamp(l)), Some(ParsedRelease::BuildStamp(r))) => {
            cmp_build_stamp(&l, &r) == Ordering::Greater
        }
        (Some(ParsedRelease::AppSemver(l)), Some(ParsedRelease::AppSemver(r))) => {
            cmp_app_semver(&l, &r) == Ordering::Greater
        }
        (Some(ParsedRelease::BuildStamp(_)), Some(ParsedRelease::AppSemver(r))) => {
            // Batch stamps apply to the pre-1.0 app SemVer line (§0); a higher stable
            // SemVer such as a test sentinel must not be treated as behind staging batches.
            r.major == 0 && r.prerelease.is_empty()
        }
        (Some(ParsedRelease::AppSemver(_)), Some(ParsedRelease::BuildStamp(_))) => false,
        _ => {
            compare_pkgver_segments(
                &normalize_release_label(latest),
                &normalize_release_label(running),
            ) == Ordering::Greater
        }
    }
}

/// Text block embedded in GitHub release notes linking production to its build batch.
pub fn production_traceability_note(build_stamp: &str) -> String {
    format!(
        "Promoted from tested build batch `{build_stamp}` (date/build stamp). \
         See `docs/versioning/versioning.md` §0."
    )
}

/// Validate `stamp` for `channel`. `build_stamp` is required for production when
/// `stamp` has no `+build.` metadata yet.
pub fn validate_release_tag(
    channel: ReleaseChannel,
    stamp: &str,
    build_stamp: Option<&str>,
) -> Result<ValidatedReleaseTag, String> {
    if stamp.is_empty() {
        return Err("release stamp is required".to_string());
    }
    match channel {
        ReleaseChannel::Staging | ReleaseChannel::Dev => {
            if is_semver_release_tag(stamp) {
                return Err(semver_rejected_message(stamp, channel));
            }
            if !is_build_number_stamp(stamp) {
                return Err(build_stamp_required_message(stamp, channel));
            }
            Ok(ValidatedReleaseTag {
                gh_tag: stamp.to_string(),
                build_stamp: None,
                semver: None,
            })
        }
        ReleaseChannel::Production => {
            if is_build_number_stamp(stamp) && !is_semver_release_tag(stamp) {
                return Err(format!(
                    "production releases use SemVer tags (e.g. v1.0.0), not date/build stamps \
                     like '{stamp}'. Pass --channel staging or --channel dev for build stamps; \
                     see docs/versioning/versioning.md §0."
                ));
            }
            if !is_semver_release_tag(stamp) {
                return Err(format!(
                    "production stamp must be SemVer like v1.0.0 (got '{stamp}')"
                ));
            }
            let core_semver = stamp
                .strip_prefix('v')
                .map(|r| split_semver_prerelease_build(r).0.to_string());
            let validated = if stamp.contains("+build.") {
                let bs = build_stamp_from_tag(stamp).ok_or_else(|| {
                    "production tag has +build metadata but build stamp is malformed".to_string()
                })?;
                ValidatedReleaseTag {
                    gh_tag: stamp.to_string(),
                    build_stamp: Some(bs),
                    semver: core_semver,
                }
            } else {
                let bs = build_stamp.ok_or_else(|| {
                    "production SemVer release requires --build-stamp or RELEASE_BUILD_STAMP \
                     (the vYY.MM.DDbX batch this build promotes); see docs/versioning/versioning.md §0"
                        .to_string()
                })?;
                let gh = production_gh_tag(stamp, bs)?;
                ValidatedReleaseTag {
                    gh_tag: gh,
                    build_stamp: Some(bs.to_string()),
                    semver: core_semver,
                }
            };
            Ok(validated)
        }
    }
}

fn build_stamp_from_tag(tag: &str) -> Option<String> {
    let (_, meta) = tag.split_once('+')?;
    let build_id = meta.strip_prefix("build.")?;
    if is_build_number_stamp(build_id) {
        Some(build_id.to_string())
    } else {
        None
    }
}

fn semver_rejected_message(stamp: &str, channel: ReleaseChannel) -> String {
    format!(
        "SemVer-style tags like '{stamp}' are for production releases only. \
         On channel '{channel}' use a date/build stamp such as v26.12.08 or v26.12.08b2 \
         (docs/versioning/versioning.md §0–§1). App version {stamp}#v lives in Cargo.toml, \
         not as a GitHub release tag. For a production cut use --channel production with \
         --build-stamp <batch>."
    )
}

fn build_stamp_required_message(stamp: &str, channel: ReleaseChannel) -> String {
    format!(
        "stamp must look like v26.12.03 or v26.12.03b1 on channel '{channel}' (got '{stamp}'). \
         See docs/versioning/versioning.md §1."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_stamps_accepted() {
        assert!(is_build_number_stamp("v26.12.03"));
        assert!(is_build_number_stamp("v26.12.03b1"));
        assert!(is_build_number_stamp("v26.01.31b99"));
    }

    #[test]
    fn build_stamps_reject_invalid() {
        assert!(!is_build_number_stamp("v0.1.0"));
        assert!(!is_build_number_stamp("v26.13.01"));
        assert!(!is_build_number_stamp("v26.12.32"));
        assert!(!is_build_number_stamp("v1.0.0"));
    }

    #[test]
    fn semver_tags_recognized() {
        assert!(is_semver_release_tag("v0.1.0"));
        assert!(is_semver_release_tag("v1.0.0"));
        assert!(is_semver_release_tag("v1.0.0+build.v26.12.08b2"));
        assert!(!is_semver_release_tag("v26.12.03b1"));
    }

    #[test]
    fn staging_rejects_semver() {
        let err = validate_release_tag(ReleaseChannel::Staging, "v0.1.0", None).unwrap_err();
        assert!(err.contains("production releases only"));
        assert!(validate_release_tag(ReleaseChannel::Dev, "v26.12.08b2", None).is_ok());
    }

    #[test]
    fn production_requires_build_stamp() {
        let err = validate_release_tag(ReleaseChannel::Production, "v1.0.0", None).unwrap_err();
        assert!(err.contains("RELEASE_BUILD_STAMP"));
        let ok = validate_release_tag(ReleaseChannel::Production, "v1.0.0", Some("v26.12.08b2"))
            .unwrap();
        assert_eq!(ok.gh_tag, "v1.0.0+build.v26.12.08b2");
        assert_eq!(ok.build_stamp.as_deref(), Some("v26.12.08b2"));
    }

    #[test]
    fn production_traceability_note_mentions_batch() {
        let note = production_traceability_note("v26.12.08b2");
        assert!(note.contains("v26.12.08b2"));
    }

    #[test]
    fn pacman_epoch_beats_legacy_date_pkgver() {
        assert_eq!(PACMAN_EPOCH, 1);
        assert!(
            pacman_version_prefers(0, "26.12.02b3", 0, "0.1.0"),
            "without epoch, pacman wrongly prefers date pkgver over app SemVer"
        );
        assert!(pacman_version_prefers(1, "0.0.2", 0, "26.12.02b3"));
    }

    #[test]
    fn release_is_newer_respects_batches_and_prerelease() {
        assert!(release_is_newer("26.12.04b1", "26.12.03b3"));
        assert!(!release_is_newer("26.12.03b3", "26.12.04b1"));
        assert!(release_is_newer("v26.12.02b2", "0.0.2"));
        assert!(!release_is_newer("26.12.02b2", "99.0.0"));
        assert!(!release_is_newer("0.0.2-nightly.20261203.3", "0.0.2"));
        assert!(release_is_newer("0.0.2", "0.0.2-nightly.20261203.3"));
        assert!(release_is_newer("0.0.2-rc.1", "0.0.2-nightly.20261203.3"));
    }

    #[test]
    fn format_app_and_batch_label_joins_tracks() {
        assert_eq!(
            format_app_and_batch_label("0.0.2", "v26.12.03b1"),
            "0.0.2 · v26.12.03b1"
        );
        assert_eq!(format_app_and_batch_label("0.0.2", "dev"), "0.0.2");
    }
}
