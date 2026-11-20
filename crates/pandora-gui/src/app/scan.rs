//! Looking for saves, the same way the command line does.

use super::{Config, Row, Status, Summary};

/// Look for saves, the same way the command line does.
pub(super) fn scan(config: &Config) -> anyhow::Result<(Summary, Vec<Row>)> {
    let mut summary = Summary::default();
    let mut rows = Vec::new();

    let statuses = pandora_core::backup::status::discover(config)?;
    for status in statuses {
        summary.games += 1;
        let launcher_name = status.launcher.to_string();
        if let Some((_, count)) = summary
            .launchers
            .iter_mut()
            .find(|(name, _)| name == &launcher_name)
        {
            *count += 1;
        } else {
            summary.launchers.push((launcher_name.clone(), 1));
        }

        let state = match status.state {
            pandora_core::backup::status::State::Missing => Status::Missing,
            pandora_core::backup::status::State::Changed => Status::Changed,
            pandora_core::backup::status::State::Good => Status::Good,
        };
        rows.push(Row {
            launcher: launcher_name,
            launcher_id: Some(status.launcher),
            save_path: Some(status.game.save_path.clone()),
            name: status.game.name,
            saves: status.save_files,
            size: status.save_bytes,
            last_backup: status
                .last_backup
                .as_ref()
                .map(|backup| backup.created.clone()),
            encrypted: status
                .last_backup
                .as_ref()
                .is_some_and(|backup| backup.encrypted),
            status: state,
        });
    }

    Ok((summary, rows))
}
