//! Recordings played back, on the demo: three minutes, with something heard every ten seconds.

mod common;

use std::time::Duration;

use common::read;
use roost::playback::{Change, Playback};
use roost::settings::Settings;
use roost::tracks::Tracks;
use serde_json::{Value, json};

const DEMO: &str = include_str!("../examples/demo.jsonl");

/// The demo in a player, and what it has let be heard. Times are seconds, from when it began playing.
struct Demo {
    playback: Playback,
    tracks: Tracks,
}

impl Demo {
    fn new() -> Demo {
        Demo { playback: Playback::new(read(DEMO), 0), tracks: Tracks::default() }
    }

    fn ask(&mut self, change: Value, now_s: u64) {
        let change = Change::parse(change.to_string().as_bytes()).unwrap();
        self.playback.change(&change, &mut self.tracks, now_s * 1000);
    }

    /// How far into the recording it is.
    fn at_s(&self, now_s: u64) -> u64 {
        let place = self.playback.place(now_s * 1000);
        (place.at_ms - place.first_ms) / 1000
    }

    fn view(&mut self, now_s: u64) -> Value {
        self.playback.play(&mut self.tracks, now_s * 1000);
        let at_ms = self.playback.place(now_s * 1000).at_ms;
        serde_json::to_value(self.tracks.view(&Settings::default(), at_ms, &[])).unwrap()
    }

    fn moment(&self, s: u64) -> Value {
        json!({"at_ms": self.playback.place(0).first_ms + s * 1000})
    }
}

#[test]
fn a_paused_recording_holds_still_and_goes_on_from_there() {
    let mut demo = Demo::new();
    demo.view(25);
    demo.ask(json!({"paused": true}), 25);
    let held = demo.view(25);
    assert_eq!(demo.view(9000), held);
    assert_eq!(demo.playback.next(9_000_000), None);
    demo.ask(json!({"paused": false}), 9000);
    assert_eq!(demo.at_s(9007), 32);
}

#[test]
fn a_faster_recording_covers_more_in_the_same_time_and_a_new_speed_does_not_jump() {
    let mut demo = Demo::new();
    demo.view(10);
    demo.ask(json!({"speed": 10}), 10);
    assert_eq!((demo.at_s(10), demo.at_s(12)), (10, 30));
    demo.view(10);
    assert_eq!(demo.playback.next(10_000), Some(Duration::from_secs(1)));
    demo.ask(json!({"speed": 1}), 12);
    assert_eq!(demo.at_s(15), 33);
}

#[test]
fn any_moment_shows_what_playing_up_to_it_shows() {
    for (from, to) in [(170, 45), (5, 151), (90, 0), (60, 60)] {
        let mut jumped = Demo::new();
        jumped.view(from);
        jumped.ask(jumped.moment(to), from);
        let mut played = Demo::new();
        assert_eq!(jumped.view(from), played.view(to), "from {from} s to {to} s");
    }
}

#[test]
fn it_stops_at_its_end_and_play_starts_it_again() {
    let mut demo = Demo::new();
    let end = demo.view(180);
    assert!(demo.playback.place(180_000).ended);
    assert_eq!(demo.view(99_999), end);
    demo.ask(json!({"paused": false}), 99_999);
    assert_eq!((demo.at_s(99_999), demo.at_s(100_009)), (0, 10));
}

#[test]
fn a_moment_outside_the_recording_is_its_nearest_end() {
    let mut demo = Demo::new();
    demo.ask(json!({"at_ms": u64::MAX}), 3);
    assert!(demo.playback.place(3000).ended);
    demo.ask(json!({"at_ms": 0}), 3);
    assert_eq!(demo.at_s(3), 0);
}

#[test]
fn what_a_recording_cannot_do_is_refused_and_named() {
    let refused = |body: &str| Change::parse(body.as_bytes()).unwrap_err().join(" ");
    for (body, named) in
        [(r#"{"speed": 7}"#, "speed: 7"), (r#"{"at_ms": -1}"#, "at_ms: -1"), (r#"{"paus": true}"#, "paus:")]
    {
        assert!(refused(body).starts_with(named), "{}", refused(body));
    }
}
