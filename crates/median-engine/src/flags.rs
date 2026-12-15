use median_domain::flags::FeatureFlag;
use median_domain::settings::ReleaseChannel;

pub fn channel_flags(channel: ReleaseChannel) -> &'static [FeatureFlag] {
    match channel {
        ReleaseChannel::Stable => &[FeatureFlag::Inventory],
        ReleaseChannel::Preview => &[FeatureFlag::Inventory],
        ReleaseChannel::Dev => &[FeatureFlag::Inventory, FeatureFlag::Orders],
    }
}

pub fn is_enabled(channel: ReleaseChannel, flag: FeatureFlag) -> bool {
    channel_flags(channel).contains(&flag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_channel_enables_everything() {
        for flag in [FeatureFlag::Inventory, FeatureFlag::Orders] {
            assert!(is_enabled(ReleaseChannel::Dev, flag));
        }
    }
}
