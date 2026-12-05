use std::env;

use custos_core::{HostFacts, ProcessObservation, VolumeReading};

use super::sysctl::{KINFO_PROC_SIZE, by_name_string, by_name_u64, process_table};

const PID_OFFSET: usize = 40;
const COMMAND_OFFSET: usize = 243;
const COMMAND_CAPACITY: usize = 17;
const MAXIMUM_COMMAND_LENGTH: usize = 16;

pub fn host_facts() -> HostFacts {
    HostFacts {
        operating_system_version: by_name_string(c"kern.osproductversion")
            .unwrap_or_else(|| "unknown".to_owned()),
        architecture: by_name_string(c"hw.machine").unwrap_or_else(|| "unknown".to_owned()),
        physical_memory_bytes: by_name_u64(c"hw.memsize"),
        model_identifier: by_name_string(c"hw.model"),
    }
}

pub fn volume_reading(path: &str) -> VolumeReading {
    match rustix::fs::statfs(path) {
        Ok(statistics) => {
            let block = u64::from(statistics.f_bsize);
            let name: Vec<u8> = statistics
                .f_fstypename
                .iter()
                .take_while(|byte| **byte != 0)
                .map(|byte| *byte as u8)
                .collect();
            VolumeReading {
                available_bytes: Some(statistics.f_bavail.saturating_mul(block)),
                total_bytes: Some(statistics.f_blocks.saturating_mul(block)),
                file_system: String::from_utf8(name).ok().filter(|value| !value.is_empty()),
                failure: None,
            }
        }
        Err(errno) => VolumeReading {
            available_bytes: None,
            total_bytes: None,
            file_system: None,
            failure: Some(format!(
                "Volume capacity could not be read (system code {}).",
                errno.raw_os_error()
            )),
        },
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ProcessRecord<'a> {
    pub(crate) pid: i32,
    pub(crate) command: &'a [u8],
}

pub(crate) fn records(table: &[u8]) -> Option<Vec<ProcessRecord<'_>>> {
    if table.is_empty() || !table.len().is_multiple_of(KINFO_PROC_SIZE) {
        return None;
    }
    let (chunks, _) = table.as_chunks::<KINFO_PROC_SIZE>();
    chunks
        .iter()
        .map(|record| {
            let pid_bytes: [u8; 4] = record.get(PID_OFFSET..PID_OFFSET + 4)?.try_into().ok()?;
            let command = record.get(COMMAND_OFFSET..COMMAND_OFFSET + COMMAND_CAPACITY)?;
            let length = command
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(MAXIMUM_COMMAND_LENGTH);
            Some(ProcessRecord {
                pid: i32::from_ne_bytes(pid_bytes),
                command: command.get(..length)?,
            })
        })
        .collect()
}

fn expected_own_command() -> Option<Vec<u8>> {
    let executable = env::current_exe().ok()?;
    let name = executable.file_name()?.to_str()?.as_bytes();
    Some(name[..name.len().min(MAXIMUM_COMMAND_LENGTH)].to_vec())
}

pub(crate) fn observe(table: &[u8], own_pid: i32, own_command: Option<&[u8]>) -> ProcessObservation {
    let failed = ProcessObservation {
        claude_name_observed: false,
        codex_name_observed: false,
        copilot_name_observed: false,
        go_name_observed: false,
        failed: true,
    };
    let Some(records) = records(table) else {
        return failed;
    };
    let layout_verified = match own_command {
        Some(expected) => records
            .iter()
            .any(|record| record.pid == own_pid && record.command == expected),
        None => false,
    };
    if !layout_verified {
        return failed;
    }
    let mut observation = ProcessObservation::default();
    for record in &records {
        if record.command.eq_ignore_ascii_case(b"claude") {
            observation.claude_name_observed = true;
        }
        if record.command.eq_ignore_ascii_case(b"codex") {
            observation.codex_name_observed = true;
        }
        if record.command.eq_ignore_ascii_case(b"copilot") {
            observation.copilot_name_observed = true;
        }
        if record.command.eq_ignore_ascii_case(b"go") {
            observation.go_name_observed = true;
        }
    }
    observation
}

pub fn process_observation() -> ProcessObservation {
    let Some(table) = process_table() else {
        return ProcessObservation {
            claude_name_observed: false,
            codex_name_observed: false,
            copilot_name_observed: false,
            go_name_observed: false,
            failed: true,
        };
    };
    let own_pid = i32::try_from(std::process::id()).unwrap_or(-1);
    observe(&table, own_pid, expected_own_command().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(pid: i32, command: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0u8; KINFO_PROC_SIZE];
        bytes[PID_OFFSET..PID_OFFSET + 4].copy_from_slice(&pid.to_ne_bytes());
        bytes[COMMAND_OFFSET..COMMAND_OFFSET + command.len()].copy_from_slice(command);
        bytes
    }

    #[test]
    fn live_process_table_contains_this_test_process() {
        let table = process_table().expect("process table");
        let parsed = records(&table).expect("whole records");
        let own_pid = i32::try_from(std::process::id()).expect("pid");
        let expected = expected_own_command().expect("own command");
        assert!(
            parsed
                .iter()
                .any(|record| record.pid == own_pid && record.command == expected.as_slice())
        );
        assert!(
            parsed
                .iter()
                .any(|record| record.pid == 1 && record.command == b"launchd")
        );
        assert!(!process_observation().failed);
    }

    #[test]
    fn names_match_case_insensitively_only_as_whole_names() {
        let mut table = record(10, b"me");
        table.extend(record(11, b"Claude"));
        table.extend(record(12, b"codex-helper"));
        table.extend(record(13, b"Go"));
        table.extend(record(14, b"gofmt"));
        let observation = observe(&table, 10, Some(b"me"));
        assert!(!observation.failed);
        assert!(observation.claude_name_observed);
        assert!(!observation.codex_name_observed);
        assert!(!observation.copilot_name_observed);
        assert!(observation.go_name_observed);
    }

    #[test]
    fn copilot_name_matches_whole_command_only() {
        let mut table = record(10, b"me");
        table.extend(record(11, b"Copilot"));
        table.extend(record(12, b"copilot-helper"));
        let observation = observe(&table, 10, Some(b"me"));
        assert!(observation.copilot_name_observed);
        table = record(10, b"me");
        table.extend(record(11, b"github-copilot"));
        assert!(!observe(&table, 10, Some(b"me")).copilot_name_observed);
    }

    #[test]
    fn unverifiable_layout_fails_closed() {
        let table = record(11, b"claude");
        assert!(observe(&table, 10, Some(b"me")).failed);
        assert!(observe(&table, 11, None).failed);
        assert!(observe(&table[..100], 11, Some(b"claude")).failed);
        assert!(observe(&[], 11, Some(b"claude")).failed);
    }

    #[test]
    fn host_and_volume_facts_are_read() {
        let host = host_facts();
        assert_ne!(host.operating_system_version, "unknown");
        assert!(host.physical_memory_bytes.unwrap_or(0) > 0);
        assert!(matches!(host.architecture.as_str(), "arm64" | "x86_64"));
        let volume = volume_reading("/");
        assert!(volume.failure.is_none());
        assert!(volume.total_bytes.unwrap_or(0) > 0);
        let missing = volume_reading("/definitely/not/present/custos");
        assert!(missing.failure.is_some());
    }
}
