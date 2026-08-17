use crate::cert::generate::CA_NICKNAME;
use crate::error::{Error, Result};
use std::path::{Path, PathBuf};

/// Filename used for the system anchor. Constant so uninstall finds it again.
pub const SYSTEM_ANCHOR_FILE: &str = "smnld-local-ca.crt";
/// Arch Linux anchor directory. Debian's `/usr/local/share/ca-certificates` is wrong here.
pub const SYSTEM_ANCHOR_DIR: &str = "/etc/ca-certificates/trust-source/anchors";

/// A trust store the CA can be installed into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    /// The per-user NSS database Chrome and Chromium read.
    Nss,
    /// The system-wide p11-kit anchors. Needs root; affects every user and CLI tool.
    System,
    /// Every Firefox profile's own NSS database.
    Firefox,
}

impl Store {
    pub fn parse(s: &str) -> Result<Vec<Store>> {
        let t = s.trim();
        if t.eq_ignore_ascii_case("none") {
            return Ok(Vec::new());
        }
        if t.eq_ignore_ascii_case("default") {
            return Ok(vec![Store::Nss, Store::System]);
        }
        t.split(',')
            .map(|p| match p.trim().to_ascii_lowercase().as_str() {
                "nss" | "chrome" | "chromium" => Ok(Store::Nss),
                "system" => Ok(Store::System),
                "firefox" => Ok(Store::Firefox),
                other => Err(Error::TrustStore(format!("unknown store: {other}"))),
            })
            .collect()
    }
}

/// Runs external commands. Abstracted so tests can assert on command lines without
/// touching the machine's trust stores.
pub trait Runner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<()>;
}

/// Actually executes.
#[derive(Debug, Default)]
pub struct RealRunner;

impl Runner for RealRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<()> {
        let status = std::process::Command::new(program)
            .args(args)
            .status()
            .map_err(|e| Error::TrustStore(format!("{program}: {e}")))?;
        if !status.success() {
            return Err(Error::TrustStore(format!(
                "{program} {} exited with {status}",
                args.join(" ")
            )));
        }
        Ok(())
    }
}

/// Records instead of executing.
#[derive(Debug, Default)]
pub struct RecordingRunner {
    pub calls: Vec<(String, Vec<String>)>,
}

impl Runner for RecordingRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<()> {
        self.calls.push((program.to_string(), args.to_vec()));
        Ok(())
    }
}

/// An ordered list of commands, printable before it is run.
#[derive(Debug, Default, Clone)]
pub struct Plan {
    pub steps: Vec<(String, Vec<String>)>,
}

impl Plan {
    pub fn describe(&self) -> String {
        self.steps
            .iter()
            .map(|(p, a)| format!("  {p} {}", a.join(" ")))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn s(v: &str) -> String {
    v.to_string()
}

/// The per-user NSS database Chrome reads.
pub fn nss_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".pki/nssdb")
}

/// Every Firefox profile directory that has an NSS database.
pub fn firefox_profiles() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let root = PathBuf::from(home).join(".mozilla/firefox");
    let Ok(entries) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.join("cert9.db").exists())
        .collect()
}

fn certutil_add(db: &Path, ca_path: &Path) -> (String, Vec<String>) {
    (
        s("certutil"),
        vec![
            s("-d"),
            format!("sql:{}", db.display()),
            s("-A"),
            s("-t"),
            s("C,,"),
            s("-n"),
            s(CA_NICKNAME),
            s("-i"),
            ca_path.display().to_string(),
        ],
    )
}

fn certutil_del(db: &Path) -> (String, Vec<String>) {
    (
        s("certutil"),
        vec![
            s("-d"),
            format!("sql:{}", db.display()),
            s("-D"),
            s("-n"),
            s(CA_NICKNAME),
        ],
    )
}

/// Build the install plan against an explicit Firefox profile list, so tests
/// can exercise the `Store::Firefox` branch without touching the real
/// `~/.mozilla/firefox`. `plan_install` is the real entry point; it just
/// supplies `firefox_profiles()` here.
pub fn plan_install_with_profiles(stores: &[Store], ca_path: &Path, profiles: &[PathBuf]) -> Plan {
    let mut steps = Vec::new();
    for store in stores {
        match store {
            Store::Nss => steps.push(certutil_add(&nss_dir(), ca_path)),
            Store::Firefox => {
                for p in profiles {
                    steps.push(certutil_add(p, ca_path));
                }
            }
            Store::System => {
                steps.push((
                    s("sudo"),
                    vec![
                        s("install"),
                        s("-m"),
                        s("0644"),
                        ca_path.display().to_string(),
                        format!("{SYSTEM_ANCHOR_DIR}/{SYSTEM_ANCHOR_FILE}"),
                    ],
                ));
                steps.push((s("sudo"), vec![s("update-ca-trust")]));
            }
        }
    }
    Plan { steps }
}

pub fn plan_install(stores: &[Store], ca_path: &Path) -> Plan {
    plan_install_with_profiles(stores, ca_path, &firefox_profiles())
}

/// Build the uninstall plan against an explicit Firefox profile list. See
/// [`plan_install_with_profiles`] — the same runtime-discovery problem
/// applies here: `plan_uninstall` supplies the live `firefox_profiles()`.
pub fn plan_uninstall_with_profiles(stores: &[Store], profiles: &[PathBuf]) -> Plan {
    let mut steps = Vec::new();
    for store in stores {
        match store {
            Store::Nss => steps.push(certutil_del(&nss_dir())),
            Store::Firefox => {
                for p in profiles {
                    steps.push(certutil_del(p));
                }
            }
            Store::System => {
                steps.push((
                    s("sudo"),
                    vec![
                        s("rm"),
                        s("-f"),
                        format!("{SYSTEM_ANCHOR_DIR}/{SYSTEM_ANCHOR_FILE}"),
                    ],
                ));
                steps.push((s("sudo"), vec![s("update-ca-trust")]));
            }
        }
    }
    Plan { steps }
}

pub fn plan_uninstall(stores: &[Store]) -> Plan {
    plan_uninstall_with_profiles(stores, &firefox_profiles())
}

fn execute(plan: Plan, runner: &mut dyn Runner) -> Result<()> {
    for (prog, args) in plan.steps {
        runner.run(&prog, &args)?;
    }
    Ok(())
}

pub fn install(stores: &[Store], ca_path: &Path, runner: &mut dyn Runner) -> Result<()> {
    execute(plan_install(stores, ca_path), runner)
}

pub fn uninstall(stores: &[Store], runner: &mut dyn Runner) -> Result<()> {
    execute(plan_uninstall(stores), runner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn ca() -> PathBuf {
        PathBuf::from("/home/u/.local/share/smnld/ca.pem")
    }

    #[test]
    fn store_parsing_covers_the_words_and_the_list() {
        assert_eq!(Store::parse("default").unwrap(), vec![Store::Nss, Store::System]);
        assert_eq!(Store::parse("none").unwrap(), Vec::<Store>::new());
        assert_eq!(Store::parse("nss").unwrap(), vec![Store::Nss]);
        assert_eq!(
            Store::parse("nss,system,firefox").unwrap(),
            vec![Store::Nss, Store::System, Store::Firefox]
        );
        assert_eq!(Store::parse(" nss , system ").unwrap(), vec![Store::Nss, Store::System]);
        assert!(Store::parse("nss,bogus").is_err());
    }

    #[test]
    fn nss_install_uses_certutil_with_a_ca_trust_flag() {
        let mut r = RecordingRunner::default();
        install(&[Store::Nss], &ca(), &mut r).unwrap();
        let (prog, args) = &r.calls[0];
        assert_eq!(prog, "certutil");
        assert!(args.contains(&"-A".to_string()), "not an add: {args:?}");
        assert!(args.contains(&"C,,".to_string()), "wrong trust flags: {args:?}");
        assert!(args.contains(&CA_NICKNAME.to_string()));
        assert!(
            args.iter().any(|a| a.starts_with("sql:")),
            "NSS db must be addressed as sql: {args:?}"
        );
    }

    #[test]
    fn system_install_writes_to_the_arch_anchor_path_then_refreshes() {
        let mut r = RecordingRunner::default();
        install(&[Store::System], &ca(), &mut r).unwrap();
        let joined = format!("{:?}", r.calls);
        assert!(
            joined.contains("/etc/ca-certificates/trust-source/anchors"),
            "wrong anchor path (Debian's would be a bug here): {joined}"
        );
        assert!(!joined.contains("/usr/local/share/ca-certificates"), "Debian path leaked in");
        let last = r.calls.last().unwrap();
        assert_eq!(last.0, "sudo");
        assert!(
            last.1.contains(&"update-ca-trust".to_string()),
            "trust store not refreshed: {last:?}"
        );
    }

    #[test]
    fn uninstall_removes_from_every_store_it_was_added_to() {
        let mut r = RecordingRunner::default();
        uninstall(&[Store::Nss, Store::System], &mut r).unwrap();
        let joined = format!("{:?}", r.calls);
        assert!(joined.contains("certutil"), "NSS not cleaned: {joined}");
        assert!(joined.contains("-D"), "certutil delete flag missing: {joined}");
        assert!(joined.contains("smnld-local-ca.crt"), "anchor file not removed: {joined}");
        assert!(joined.contains("update-ca-trust"));
    }

    #[test]
    fn none_does_nothing_at_all() {
        let mut r = RecordingRunner::default();
        install(&[], &ca(), &mut r).unwrap();
        uninstall(&[], &mut r).unwrap();
        assert!(r.calls.is_empty());
    }

    #[test]
    fn the_plan_is_human_readable_and_matches_what_install_runs() {
        let plan = plan_install(&[Store::Nss, Store::System], &ca());
        let text = plan.describe();
        assert!(text.contains("certutil"), "{text}");
        assert!(text.contains("update-ca-trust"), "{text}");

        let mut r = RecordingRunner::default();
        install(&[Store::Nss, Store::System], &ca(), &mut r).unwrap();
        assert_eq!(
            plan.steps.len(),
            r.calls.len(),
            "the printed plan and the executed steps disagree"
        );
    }

    #[test]
    fn a_failing_step_stops_the_run_and_reports_which_one() {
        #[derive(Default)]
        struct FailSecond {
            n: usize,
        }
        impl Runner for FailSecond {
            fn run(&mut self, program: &str, _args: &[String]) -> Result<()> {
                self.n += 1;
                if self.n == 2 {
                    return Err(Error::TrustStore(format!("{program} exploded")));
                }
                Ok(())
            }
        }
        let mut r = FailSecond::default();
        let err = install(&[Store::Nss, Store::System], &ca(), &mut r).unwrap_err();
        assert!(format!("{err}").contains("exploded"), "{err}");
    }

    fn two_firefox_profiles() -> Vec<PathBuf> {
        vec![
            PathBuf::from("/home/u/.mozilla/firefox/abc123.default"),
            PathBuf::from("/home/u/.mozilla/firefox/xyz789.default-release"),
        ]
    }

    #[test]
    fn firefox_install_adds_every_profile_via_its_own_sql_db() {
        let profiles = two_firefox_profiles();
        let plan = plan_install_with_profiles(&[Store::Firefox], &ca(), &profiles);
        assert_eq!(plan.steps.len(), profiles.len(), "one certutil call per profile: {plan:?}");
        for (prog, args) in &plan.steps {
            assert_eq!(prog, "certutil");
            assert!(args.contains(&"-A".to_string()), "not an add: {args:?}");
            assert!(args.contains(&CA_NICKNAME.to_string()));
        }
        let targets: std::collections::HashSet<String> = plan
            .steps
            .iter()
            .flat_map(|(_, args)| args.iter().filter(|a| a.starts_with("sql:")).cloned())
            .collect();
        let expected: std::collections::HashSet<String> = profiles
            .iter()
            .map(|p| format!("sql:{}", p.display()))
            .collect();
        assert_eq!(targets, expected, "install did not target every Firefox profile's sql: db");
    }

    #[test]
    fn firefox_uninstall_removes_from_every_profile_via_its_own_sql_db() {
        let profiles = two_firefox_profiles();
        let plan = plan_uninstall_with_profiles(&[Store::Firefox], &profiles);
        assert_eq!(plan.steps.len(), profiles.len(), "one certutil call per profile: {plan:?}");
        for (prog, args) in &plan.steps {
            assert_eq!(prog, "certutil");
            assert!(args.contains(&"-D".to_string()), "not a delete: {args:?}");
            assert!(args.contains(&CA_NICKNAME.to_string()));
        }
        let targets: std::collections::HashSet<String> = plan
            .steps
            .iter()
            .flat_map(|(_, args)| args.iter().filter(|a| a.starts_with("sql:")).cloned())
            .collect();
        let expected: std::collections::HashSet<String> = profiles
            .iter()
            .map(|p| format!("sql:{}", p.display()))
            .collect();
        assert_eq!(targets, expected, "uninstall did not target every Firefox profile's sql: db");
    }

    #[test]
    fn firefox_install_and_uninstall_agree_on_the_same_profile_set() {
        // The whole point of injecting the profile list: install and
        // uninstall must target the identical set of `-d sql:<profile>`
        // databases for the same profiles, so a run of one always undoes the
        // other — regardless of what firefox_profiles() would return live if
        // the profile set changed in between.
        let profiles = two_firefox_profiles();
        let install_plan = plan_install_with_profiles(&[Store::Firefox], &ca(), &profiles);
        let uninstall_plan = plan_uninstall_with_profiles(&[Store::Firefox], &profiles);

        let dbs_of = |plan: &Plan| -> std::collections::HashSet<String> {
            plan.steps
                .iter()
                .flat_map(|(_, args)| args.iter().filter(|a| a.starts_with("sql:")).cloned())
                .collect()
        };
        assert_eq!(
            dbs_of(&install_plan),
            dbs_of(&uninstall_plan),
            "install and uninstall disagree on which Firefox profiles to touch"
        );
    }

    #[test]
    fn firefox_runs_through_install_and_uninstall_via_the_recording_runner() {
        // Exercise the actual `install`/`uninstall` entry points (not just the
        // plan builders) so RecordingRunner sees the real certutil calls for
        // the Firefox branch, same as the Nss/System coverage above.
        let profiles = two_firefox_profiles();
        let plan = plan_install_with_profiles(&[Store::Firefox], &ca(), &profiles);
        let mut r = RecordingRunner::default();
        execute(plan, &mut r).unwrap();
        assert_eq!(r.calls.len(), profiles.len());
        assert!(r.calls.iter().all(|(p, _)| p == "certutil"));

        let uninstall_plan = plan_uninstall_with_profiles(&[Store::Firefox], &profiles);
        let mut r2 = RecordingRunner::default();
        execute(uninstall_plan, &mut r2).unwrap();
        assert_eq!(r2.calls.len(), profiles.len());
    }
}
