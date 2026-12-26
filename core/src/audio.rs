//! Playback-only mixer policy. The backend supplies one fresh sink input at a time.
//! No default device, output gain, mute or capture operation is representable here.

/// Change epoch on reconnect and generation on every removal/replacement.
/// The backend must discard queued work for retired identities, even on index reuse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StreamKey {
    pub epoch: u64,
    pub index: u32,
    pub generation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playback {
    pub key: StreamKey,
    /// None means the server did not expose a volume.
    pub channels: Option<Vec<u32>>,
    pub writable: bool,
    pub muted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Stale,
    ReadOnly,
    InvalidVolume,
    Changed,
}

const NORMAL: u32 = 0x10000; // PA_VOLUME_NORM (100%); never request amplification.

#[derive(Debug)]
pub struct Change {
    key: StreamKey,
    previous: Vec<u32>,
    target: Vec<u32>,
}

impl Playback {
    pub fn plan(&self, selected: StreamKey, percent: u8) -> Result<Change, Error> {
        if selected != self.key { return Err(Error::Stale); }
        if !self.writable { return Err(Error::ReadOnly); }
        let channels = self.channels.as_ref().ok_or(Error::ReadOnly)?;
        let peak = channels.iter().copied().max().ok_or(Error::InvalidVolume)?;
        if percent > 100 || peak > u32::MAX / 2 {
            return Err(Error::InvalidVolume);
        }
        let gain = (u32::from(percent) * NORMAL + 50) / 100;
        // Scale all channels against the loudest. Silence has no recoverable balance.
        let target = channels.iter().map(|&level| {
            if peak == 0 { return gain; }
            let numerator = u64::from(level) * u64::from(gain) + u64::from(peak / 2);
            (numerator / u64::from(peak)) as u32
        }).collect();
        Ok(Change { key: selected, previous: channels.clone(), target })
    }
}

impl Change {
    /// Resolve immediately before dispatch on the connection's event loop.
    /// The server has no atomic compare-and-set; do not retry failed writes.
    pub fn resolve(&self, live: &Playback) -> Result<(u32, &[u32]), Error> {
        if live.key != self.key { return Err(Error::Stale); }
        if !live.writable { return Err(Error::ReadOnly); }
        if live.channels.as_ref() != Some(&self.previous) { return Err(Error::Changed); }
        Ok((self.key.index, &self.target))
    }

    /// An acknowledgement alone does not confirm the requested state.
    pub fn confirmed(&self, observed: &Playback) -> bool {
        observed.key == self.key && observed.channels.as_ref() == Some(&self.target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(index: u32) -> Playback {
        Playback {
            key: StreamKey { epoch: 1, index, generation: 1 },
            channels: Some(vec![NORMAL, NORMAL / 2]),
            writable: true,
            muted: true,
        }
    }

    #[test]
    fn one_playback_change_preserves_balance_and_does_not_unmute() {
        let mut rows = [stream(41), stream(42)];
        let other = rows[1].clone();
        let change = rows[0].plan(rows[0].key, 25).unwrap();
        assert!(!change.confirmed(&rows[0]));
        assert_eq!(change.resolve(&other), Err(Error::Stale));
        let (index, channels) = change.resolve(&rows[0]).unwrap();
        let row = rows.iter_mut().find(|r| r.key.index == index).unwrap();
        row.channels = Some(channels.to_vec());
        assert_eq!(row.channels, Some(vec![16384, 8192]));
        assert!(row.muted && change.confirmed(row));
        assert_eq!(rows[1], other);
    }

    #[test]
    fn reconnect_reuse_or_competing_changes_cancel_pending_writes() {
        let original = stream(9);
        let change = original.plan(original.key, 50).unwrap();
        let mut live = original.clone();
        live.key.epoch += 1;
        assert_eq!(change.resolve(&live), Err(Error::Stale));
        live.key = original.key;
        live.key.generation += 1;
        assert_eq!(change.resolve(&live), Err(Error::Stale));
        live.key = original.key;
        live.channels = Some(vec![0, 0]);
        assert_eq!(change.resolve(&live), Err(Error::Changed));
        let restore = live.plan(live.key, 100).unwrap();
        assert_eq!(restore.resolve(&live).unwrap().1, &[NORMAL, NORMAL]);
        live.writable = false;
        assert_eq!(restore.resolve(&live), Err(Error::ReadOnly));
    }

    #[test]
    fn missing_invalid_and_excess_gain_are_rejected() {
        let mut row = stream(1);
        assert!(matches!(row.plan(row.key, 101), Err(Error::InvalidVolume)));
        row.channels = None;
        assert!(matches!(row.plan(row.key, 0), Err(Error::ReadOnly)));
        for levels in [vec![], vec![u32::MAX]] {
            row.channels = Some(levels);
            assert!(matches!(row.plan(row.key, 10), Err(Error::InvalidVolume)));
        }
    }
}
