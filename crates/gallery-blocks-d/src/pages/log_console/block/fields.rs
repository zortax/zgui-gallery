use super::data::{BOOT_EPOCH_US, BOOT_ID, HOST, Kind, MACHINE_ID};
use super::line::Line;
use super::templates::TEMPLATES;

/// Every field journald stores with a line, in the order `journalctl -o verbose` prints them.
///
/// Fields a line does not have are left out, as journald leaves them out: kernel lines have no
/// process, and only catalogued messages have a `MESSAGE_ID`.
pub fn fields(line: &Line) -> Vec<(&'static str, String)> {
    let source = line.source();
    let level = line.level;
    let mut out = vec![
        (
            "PRIORITY",
            format!("{} ({})", level.priority(), level.key()),
        ),
        (
            "SYSLOG_FACILITY",
            format!("{} ({})", source.facility.0, source.facility.1),
        ),
        ("SYSLOG_IDENTIFIER", source.name.to_owned()),
    ];
    let catalogued = line
        .template
        .and_then(|i| TEMPLATES[usize::from(i)].message_id);
    if let Some(id) = catalogued {
        out.push(("MESSAGE_ID", id.to_owned()));
    }
    out.push(("MESSAGE", line.message.clone()));
    if line.pid != 0 {
        out.extend([
            ("_PID", line.pid.to_string()),
            ("_UID", source.uid.to_string()),
            ("_GID", source.uid.to_string()),
            ("_COMM", source.name.to_owned()),
            ("_EXE", source.exe.to_owned()),
            ("_CMDLINE", source.cmdline.to_owned()),
        ]);
    }
    if let Some(unit) = source.unit {
        match source.kind {
            Kind::System => {
                out.push(("_SYSTEMD_UNIT", unit.to_owned()));
                out.push(("_SYSTEMD_SLICE", "system.slice".to_owned()));
                out.push(("_SYSTEMD_CGROUP", format!("/system.slice/{unit}")));
            }
            Kind::App => {
                out.push(("_SYSTEMD_UNIT", "user@1000.service".to_owned()));
                out.push(("_SYSTEMD_USER_UNIT", unit.to_owned()));
                out.push(("_SYSTEMD_OWNER_UID", "1000".to_owned()));
                out.push((
                    "_SYSTEMD_CGROUP",
                    format!("/user.slice/user-1000.slice/user@1000.service/app.slice/{unit}"),
                ));
            }
        }
    }
    if source.name == "systemd" {
        out.push(("CODE_FILE", "src/core/job.c".to_owned()));
        out.push(("CODE_FUNC", "job_emit_done_message".to_owned()));
    }
    out.extend([
        ("_TRANSPORT", source.transport.to_owned()),
        ("_HOSTNAME", HOST.to_owned()),
        ("_BOOT_ID", BOOT_ID.to_owned()),
        ("_MACHINE_ID", MACHINE_ID.to_owned()),
        (
            "__REALTIME_TIMESTAMP",
            (BOOT_EPOCH_US + line.us).to_string(),
        ),
        ("__MONOTONIC_TIMESTAMP", line.us.to_string()),
    ]);
    out
}

/// `Sat 2026-10-17 14:37:02.481913 CEST`, the full time the detail pane shows.
pub fn full_time(line: &Line) -> String {
    let micros = (super::data::BOOT_LOCAL_US + line.us) % 1_000_000;
    let secs = super::line::clock(line.us, false);
    format!("Sat 2026-10-17 {secs}.{micros:06} CEST")
}
