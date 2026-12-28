//! Playing recordings back: at the speed they were heard or faster, paused, or from any moment.

use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::read::Event;
use crate::tracks::Tracks;

/// How many times faster than it was heard a recording can play.
const SPEEDS: [u64; 3] = [1, 10, 60];

pub struct Playback {
    /// In the order they arrived.
    events: Vec<Event>,
    /// How many of them have been heard.
    played: usize,
    /// The place in the recording it was at when the node's clock said `since_ms`.
    from_ms: u64,
    since_ms: u64,
    speed: u64,
    paused: bool,
}

/// Where a recording is. Every time in it is when the node received something, not now.
#[derive(Debug, PartialEq, Serialize)]
pub struct Place {
    pub first_ms: u64,
    pub at_ms: u64,
    pub last_ms: u64,
    pub speed: u64,
    pub paused: bool,
    pub ended: bool,
}

/// What a person asked of the playing. What is left out stays as it is.
#[derive(Debug, Default, PartialEq)]
pub struct Change {
    at_ms: Option<u64>,
    speed: Option<u64>,
    paused: Option<bool>,
}

impl Change {
    pub fn parse(body: &[u8]) -> Result<Change, Vec<String>> {
        let asked: Value = serde_json::from_slice(body).map_err(|e| vec![format!("not JSON: {e}")])?;
        let Some(asked) = asked.as_object() else { return Err(vec!["not a set of changes".into()]) };
        let mut change = Change::default();
        let mut problems = Vec::new();
        for (key, value) in asked {
            let good = match key.as_str() {
                "at_ms" => value.as_u64().map(|v| change.at_ms = Some(v)),
                "speed" => value.as_u64().filter(|v| SPEEDS.contains(v)).map(|v| change.speed = Some(v)),
                "paused" => value.as_bool().map(|v| change.paused = Some(v)),
                _ => None,
            };
            if good.is_none() {
                problems.push(format!("{key}: {value} is not something a recording can do"));
            }
        }
        if problems.is_empty() { Ok(change) } else { Err(problems) }
    }
}

impl Playback {
    /// Starts playing at `now_ms`. `events` may come from several recordings, in any order.
    pub fn new(mut events: Vec<Event>, now_ms: u64) -> Playback {
        events.sort_by_key(|e| e.at_ms);
        let from_ms = events.first().map_or(0, |e| e.at_ms);
        Playback { events, played: 0, from_ms, since_ms: now_ms, speed: 1, paused: false }
    }

    pub fn place(&self, now_ms: u64) -> Place {
        let first_ms = self.events.first().map_or(0, |e| e.at_ms);
        let last_ms = self.events.last().map_or(0, |e| e.at_ms);
        let gone_ms = if self.paused { 0 } else { now_ms.saturating_sub(self.since_ms).saturating_mul(self.speed) };
        let at_ms = self.from_ms.saturating_add(gone_ms).min(last_ms);
        Place { first_ms, at_ms, last_ms, speed: self.speed, paused: self.paused, ended: at_ms == last_ms }
    }

    /// Whether it is running faster than it was heard.
    pub fn fast(&self) -> bool {
        self.speed > 1 && !self.paused
    }

    /// Let `tracks` hear everything up to `now_ms`. Returns how many records that was.
    pub fn play(&mut self, tracks: &mut Tracks, now_ms: u64) -> usize {
        let at_ms = self.place(now_ms).at_ms;
        let due = self.events[self.played..].iter().take_while(|e| e.at_ms <= at_ms);
        let heard = due.map(|e| tracks.hear(e.at_ms, &e.heard)).count();
        self.played += heard;
        heard
    }

    /// How long from `now_ms` until the next record is due; none when nothing more is coming by itself.
    pub fn next(&self, now_ms: u64) -> Option<Duration> {
        let next = self.events.get(self.played).filter(|_| !self.paused)?;
        Some(Duration::from_millis((next.at_ms - self.place(now_ms).at_ms).div_ceil(self.speed)))
    }

    /// Do what a person asked. Going back hears the recording again from its start, into `tracks` made empty.
    pub fn change(&mut self, change: &Change, tracks: &mut Tracks, now_ms: u64) {
        let place = self.place(now_ms);
        // Play, pressed once it has ended, plays it again.
        let again = place.ended && change.paused == Some(false) && change.at_ms.is_none();
        let to_ms = if again { place.first_ms } else { change.at_ms.unwrap_or(place.at_ms) };
        self.from_ms = to_ms.clamp(place.first_ms, place.last_ms);
        self.since_ms = now_ms;
        self.speed = change.speed.unwrap_or(self.speed);
        self.paused = change.paused.unwrap_or(self.paused);
        if self.from_ms < place.at_ms {
            *tracks = Tracks::default();
            self.played = 0;
        }
    }
}
