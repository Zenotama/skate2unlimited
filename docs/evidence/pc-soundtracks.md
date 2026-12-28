# Unlimited Mods and local disc soundtracks

## Player controls

Open Mods directly from the main menu or through Options > Mods, including while paused. The Gore switch
uses the existing master setting. UI Themes switches back to Original
(Skate 2) while retaining the chosen layout. Disabling Travel Camera uses
the normal fade on the next map trip or Time Travel. Sidekick Prop hides
the handset and inspection view while keeping phone controls available.
Disc Music and the individual Skate 1 and Skate 3 switches in Sound & Music
work during play. A linked disc's index is registered at startup even when
its list is off. This lets the playlist change without reopening the audio
device or rebuilding the audio graph. Music Player keeps the playing song
if it remains in the active queue and otherwise starts the first available
entry. World and Off stay in their existing modes.

Link local Skate 1 or Skate 3 data and restart when changing disc paths.
During play, open Settings and Music Player. The source list offers the
available game soundtracks and All Songs alongside Ambient, Playlists
and Custom. If Windows music is active, turn Custom off first. The
soundtracks use the player controls, including shuffle and volume.
Select a list and press A to edit it. A previews a track and X toggles
it. Each list keeps independent exclusions and at least one active track.
Missing discs drop out of the menu. Their stored exclusions survive a
restart without the disc. The five numbered playlists retain Add Song
and the game's original 100-slot format. All Songs combines the three
game catalogues, excluding user-added song files.

## Storage and compatibility

The selected soundtrack and four lines of excluded IDs are in
`unlimited-music.txt` beside `custom_songs.json`. The file starts at
9 bytes and grows by 9 bytes per exclusion. With the three tested discs
and one song left in each list it used 2,961 bytes. There is no audio
cache on disk. Queue order is rebuilt when the game starts. The original
five queues and their current playlist number stay in the profile. The
windows of seven playing rows and eleven edit rows are presentation
limits. MusicSystem's queue uses the complete slice.

This is a PC extension. The retail controls are documented in
`ui/music_player.rs` at PlayPlaylist (0x82629cd0), ToggleSongInPlayList
(0x8265c0d8) and UpdatePlayListName (0x826438f0). The extended list and
its song index are separate from the fixed tMusicPlayer structure.

## Audio path and checks

The disc reader recognizes the tested retail Pathfinder 5.3 maps and MUS
headers by their lengths and version fingerprints. Unrecognized import
banks are skipped. Alternate base iPod projects are unsupported. Only
the base map's metadata is extended in memory at AddMapFile. The original
1,728 nodes and 1,040 samples keep their numbers. The import uses the
BE16 node count at 0x12, BE32 node table offset at 0x14, sample offset at
0x34 and file length at 0x38. Each node starts at four times its BE16
table value. The node's positive index addresses a sample, its part
points to its entry and its nonnegative branches address other nodes.
The Skate 1 project contributes 68 songs from track zero. Its second
track contains effects, so replay uses its gameplay graph in section 2.
Skate 3 contributes 46 songs and its replay graph. Localized display
metadata is currently English. The two adjacent Skate 1 entries
labelled Green Onions occupy separate sample ranges with different
durations. Both retain the label and can be switched independently.

Each imported offset carries a bank selector in its unused upper byte.
StreamTrack removes this before FindSampleOffsets. Play (0x829c0f08)
uses the chosen bank's header and reads through GameStreamFiles from
that location on the linked ISO or in the game directory. The retained
stream headers are 59,904 and 60,992 bytes, plus the small graphs and
ordinary playback buffers. No soundtrack archives are built.

Set the three SKATE1_GAME_ROOT, SKATE2_GAME_ROOT and SKATE3_GAME_ROOT
environment variables to the corresponding local discs to run the ignored
disc_music integration test. It checks both sections, all 2,740 imported
sample locations and every song's start in an isolated audio core.
The test never opens a sound device or writes a recording. The three
local discs passed with 166 entries per section. Separate checks found
120 entries with only Skate 1 linked and 98 with only Skate 3 linked.
The menu regression test reaches item 166, plays it, disables it, and
checks that neither Skate 3's list nor the saved retail index changed.
These are start and routing checks. Full song playback, listening tests,
other mastering revisions and long sessions remain unverified.

The initial release controller probe opened the former Components page and toggled each of its
five rows twice. Travel reverted to a fade and restored Underground and
Taxi. Silent Windows runs with scratch saves exercised a live switch to
the original UI and back, the source list, All Songs, Skate 1 and
Skate 3. With themes and imports disabled, All Songs had 52 entries and
used the original player and edit screens. The source chooser itself is
an Unlimited panel in all packages. Changing
a track in All Songs reduced the queue to 165 while retaining all 166
editor rows. One exclusion grew the settings file from 9 to 18 bytes.
A disabled song can still be previewed with A without putting it back
into the playback queue.
