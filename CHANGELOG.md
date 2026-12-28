# Changelog

## v0.2.0

Second alpha. Not fit for operational use, and not yet run on a physical Raspberry Pi: read the [known limits](README.md#known-limits) first.

**To try it on a Raspberry Pi** with a 64-bit OS, download `roost-0.2.0-linux-arm64.tar.gz` below and follow [Try it](README.md#try-it). There is nothing to install or build, and the made-up demo needs no Pidgin.

**Live feeds need Pidgin v0.3.0 or newer**, for `pidgin-adapt --listen`.

What's new since v0.1.0:

- **Recordings can be paused, sped up and moved through.** A bar along the bottom pauses, plays at 1, 10 or 60 times the speed, and goes to any moment. The page says the day the recording is from, and that it is not live.
- **How exact a position is, when its source says.** Tap an aircraft, a Remote ID drone, a boat or a TAK track to read it. On the map it is a solid circle around the track.
- **See the record behind a track.** Tap it, then "See the record", for what its source sent and what Pidgin made of it.
- **One line above the list says what is moving** in the view, and how many tracks sent no speed.
- **Radio and sound sensors are on the map.** KrakenSDR gets a line for the direction it heard. Batear and VolAnti send no direction or distance, so the sensor itself is filled in when it hears something. What was heard is beside it when there is room. Tested on made-up reports, not on the real sensors.
- **Mouse clicks are no longer lost while a feed is busy.** In v0.1.0, with about 16 updates a second, most clicks on the map, the sentence and the choices did nothing. Touch was not affected.
- **The question screen fits the Pi's small display (800x480).** Next question sits beside Show my view, and the choices fit without scrolling with the feeds the demo has.
- **Cancel leaves the questions without changing anything**, once there is a view to go back to.
- **Heights show in the list on a small screen**, until range and bearing take their place.
- **No made-up counts or bearings.** With no middle of the map, how many tracks are within a distance is "not known", not all of them, and the track the map follows has no bearing from itself.
- **What was rejected opens with its title and Close in view** on a small screen.
- **The keyboard keeps its place** when the view opens or changes, and a notice is read out once.

Known gaps:

- Other feeds show how exact a position is as "not sent", because Pidgin does not declare it yet.
- A sound sensor needs its place given in Pidgin's context to be on the map, and a KrakenSDR needs its heading to show a direction: [known limits](README.md#known-limits).
- There are downloads for 64-bit Linux only, on ARM and x86. On a Mac, build from source.

## v0.1.0

First alpha. Not fit for operational use, and not yet run on a physical Raspberry Pi: read the [known limits](README.md#known-limits) first.

Roost shows one person at one node a live map and track list from what [Pidgin](https://github.com/kuma-djt/pidgin) hears, with no internet. It only displays.

**To try it on a Raspberry Pi** with a 64-bit OS, download `roost-0.1.0-linux-arm64.tar.gz` below and follow [Try it](README.md#try-it). There is nothing to install or build, and the made-up demo needs no Pidgin.

**Live feeds need Pidgin newer than v0.2.0**, for `pidgin-adapt --listen`.

- **Change the view by finishing a sentence.** Tap a coloured word to pick what to show, where the middle is, how far out, and when a track fades. The choices are one file that can be copied to another node: [docs/settings.md](docs/settings.md).
- **Ten kinds of feed on the map**, with nothing to set up per feed: ADS-B, AIS, MAVLink, Remote ID, CoT, KLV, MeshCore, ASTERIX CAT048 and CAT062, and SAPIENT.
- **Old data never looks live.** Tracks fade when they go quiet, and the page says so when a feed stops or Roost itself does.
- **What Pidgin rejected is counted, with the reason.**
- **Maps come from the node.** A world outline is built in; add a street map file for your area: [docs/maps.md](docs/maps.md).

Known gaps:

- Pidgin's newest feeds (KrakenSDR, Batear, VolAnti) get a row and a count for each sensor, but nothing on the map yet.
- There are downloads for 64-bit Linux only, on ARM and x86. On a Mac, build from source.
