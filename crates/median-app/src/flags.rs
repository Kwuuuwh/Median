use crate::settings::SettingsService;
use median_engine::flags;
use median_protocol::flags::FlagsSnapshot;

pub fn snapshot(settings: &SettingsService) -> FlagsSnapshot {
    let channel = settings.snapshot().effective_channel;
    FlagsSnapshot {
        flags: flags::channel_flags(channel).to_vec(),
    }
}
