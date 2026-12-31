# SPDX-License-Identifier: GPL-3.0-only
# Nikomiru — English interface strings (SET-004).

app-title = Nikomiru
open-file = Open file…
file-filter-video = Video files
file-filter-all = All files
drop-hint = Drop a video here, or press Ctrl+O to open one

play = Play
pause = Pause
fullscreen = Fullscreen
exit-fullscreen = Exit fullscreen
volume = Volume
mute = Mute
unmute = Unmute
speed = Speed
speed-up = Faster
speed-down = Slower
position = Position
time-switch = Click to show the time left or the time played
video-area = Video
audio-track = Audio track
track-unknown-language = Unknown language

toast-volume = Volume { $value }%
toast-speed = Speed { $value }×
toast-screenshot = Screenshot saved: { $name }
toast-screenshot-failed = Cannot save the screenshot ({ $reason }).
card-button = Anki card
word-status-unknown = new
word-status-learning = learning
word-status-known = known
word-status-ignored = ignore
card-overwrite = Overwrite
card-open-in-anki = Open in Anki
card-add-anyway = Add anyway
card-undo = Undo: delete this card from Anki
toast-card-undone = Card deleted from Anki.
card-update = Update the audio, picture or sentence of a card…
card-update-title = Update a card in part
card-update-from = From this line
card-update-which = The card to update
card-update-last = The last card made
card-update-selected = The one selected in Anki's browser
card-update-look-again = Look again
card-update-note = Note type { $model } · note { $id }
card-update-parts = What to update
card-part-audio = Sentence audio
card-part-picture = Picture
card-part-sentence = Sentence
card-update-empty = (empty)
card-update-new-audio = new audio, from { $start } to { $end }
card-update-new-picture = new picture, at { $time }
card-update-append = Add after what is there, instead of replacing it
card-update-rest = The other fields, the tags and the review history of the card stay as they are.
card-update-apply = Update the card
card-update-undo = Undo the last update ({ $word })
card-update-close = Close
card-update-done = Card updated: { $word }
card-update-undone = Update undone: the card is as it was.
card-update-review = Cards go to Nikomiru's own review: only cards in Anki can be updated in part.
card-update-no-line = No subtitle line to update a card from.
card-update-no-browser = This Anki cannot tell which card is selected: only the last card made can be updated.
card-update-select = Select one card in Anki's browser, then look again.
card-update-many = { $count } cards are selected in Anki: select only one.
card-update-no-fields = The note type { $name } has no field for the sentence audio, the picture or the sentence alone. Set its fields in Settings → Anki.
card-update-changed = The card was changed in Anki in the meantime: nothing was written. Look again.
card-update-not-written = Anki did not write the card: it is as it was.
card-update-unknown = Anki did not confirm the update: check the card in Anki.
toast-card-added = Card added to { $deck }.
toast-card-overwritten = Card overwritten in { $deck }.
toast-card-kept = { $count ->
    [one] Card kept for later: Settings → Anki sends it.
   *[other] Card kept for later ({ $count } kept): Settings → Anki sends them.
}
toast-later-sent = { $sent ->
    [one] 1 card sent to Anki.
   *[other] { $sent } cards sent to Anki.
}
toast-later-some-failed = Sent to Anki: { $sent }. Still kept: { $failed } ({ $reason }).
link-missing = The video of this card cannot be found:
link-locate = Locate the file…
anki-open = Anki settings
anki-save = Save
anki-connection = Connection
anki-url = AnkiConnect address
anki-key = API key
anki-show-key = Show
anki-test = Test the connection
anki-create-lapis = Create Lapis deck
anki-note = Note
anki-deck = Deck
anki-note-type = Note type
anki-fields = Fields
anki-fields-hint = Test the connection to see the fields of the note type.
anki-insert = Insert a placeholder
anki-lapis-defaults = Lapis defaults
anki-duplicates = Duplicates
anki-scope-deck = In the deck
anki-scope-collection = In the whole collection
anki-tags = Tags (separated by spaces)
anki-media = Media
anki-pad-head = Audio before the line (ms)
anki-pad-tail = Audio after the line (ms)
anki-audio-format = Audio format
anki-audio-quality = Audio quality
anki-audio-q0 = Mono 64 kbit/s
anki-audio-q1 = Stereo 128 kbit/s
anki-audio-q2 = Stereo 192 kbit/s
anki-image-format = Image format
anki-image-quality = Image size
anki-image-q0 = 720 px
anki-image-q1 = 1000 px
anki-image-q2 = 2000 px
anki-image-q3 = Original size
anki-image-webp-animated = Animated WebP of the sentence
anki-image-avif-animated = Animated AVIF of the sentence (smaller, slower)
anki-image-webm = WebM video of the sentence, with sound
anki-image-a0 = 480 px, 10 frames/s
anki-image-a1 = 640 px, 12 frames/s
anki-image-a2 = 854 px, 15 frames/s
anki-image-a3 = 1280 px, 15 frames/s
anki-connected = Connected: AnkiConnect { $version }, { $decks } decks, { $models } note types.
anki-lapis-created = The Lapis note type and deck are now in Anki.
anki-lapis-exists = Anki already has the Lapis note type and deck.
settings-saved = Settings saved.
settings-title = Settings
settings-close = Close
settings-player = Player
settings-services = Subtitle services
settings-dictionaries = Dictionaries
settings-audio = Word audio
settings-anki = Anki
settings-general = General
settings-subtitles = Subtitles
settings-lookup = Lookup
settings-shortcuts = Shortcuts
settings-advanced = Advanced
settings-about = About
settings-save = Save
settings-reset = Reset
settings-reset-hint = Puts the settings of this tab back to their defaults; press Save to keep them.
settings-not-saved = config.toml could not be read, so it was not written: these settings last until Nikomiru closes. Fix the file and save again.
settings-interface = Interface
settings-language = Language
settings-language-system = As the system
settings-theme = Theme
settings-theme-system = As the desktop
settings-theme-dark = Dark
settings-theme-light = Light
settings-keys = Keys and passwords
settings-keyring = Keep them in the system keyring
settings-keyring-hint = API keys, passwords and server tokens go to the keyring of your desktop (GNOME Keyring, KWallet) instead of config.toml, when you save. They leave the file only once the keyring holds them. A locked keyring may ask for its password when Nikomiru starts.
settings-accent = Accent color
settings-scale = Interface scale
settings-playback = Playback
settings-seek = Seek step
settings-fit = Picture
settings-fit-contain = Whole, with bars
settings-fit-cover = Fill the window, edges cut
settings-fit-stretch = Stretch to the window
settings-auto-next = Play the next episode of a series after a countdown
settings-gap-speed = Speed between subtitle lines
settings-gap-speed-off = Off
settings-gap-speed-hint = Speed through gaps of at least three seconds. Dialogue and its edges keep your playback speed. Requires text subtitles.
skip-opening = Skip the opening
skip-ending = Skip the ending
skip-back-opening = Watch the opening
skip-back-ending = Watch the ending
skip-not-here = Not in this video
skip-not-here-hint = Do not offer or skip openings and endings in this video. The Chapters menu turns them on again.
skip-here = Skip openings and endings in this video
settings-skip = Openings and endings
settings-skip-button = A button to skip them
settings-skip-auto = Skip them by themselves
settings-skip-off = Off
settings-skip-hint = Found from the names of the video's chapters, or from AniSkip when it is on in Settings → Subtitle services. Without either, nothing is skipped.
settings-sub-size = Size
settings-sub-languages = Preferred languages
settings-sub-obscure = Main subtitle
settings-sub-secondary-obscure = Secondary subtitle
settings-sub-secondary-position = Secondary subtitle position
settings-position-top = At the top of the video
settings-position-bottom = Above the main subtitle
settings-sub-hint = The size is in points for a video 1080 pixels high: it grows and shrinks with the video, not with the interface scale. The languages are codes such as ja or jpn, in order of preference.
settings-sub-ass = Keep the styles of ASS subtitles (fonts, colors, positions)
settings-sub-read-graphic = Read image subtitles of Blu-rays (PGS) and DVDs (VobSub) as text
settings-sub-read-graphic-hint = When the reading model of the manga is installed, an image track chosen by itself is read on this computer, so its words can be clicked. The images show until the text is ready; the text is kept for the next time.
settings-sub-furigana = Readings over the kanji, from the dictionaries
settings-sub-mark-mined = Underline the words already made into cards
settings-sub-words-hint = The subtitles are split into words with the dictionaries you have, so a reading can be wrong where a word is cut wrong.
settings-sub-word-colors = Colour the words by what you know of them
settings-sub-word-colors-hint = Words not known yet are underlined in blue, words being learned in yellow, including in books and web pages; a subtitle line with a single new word is marked +1 in the list. In a dictionary popup, mark each word new, learning, known or ignored. A word you made a card of counts as learning.
settings-sub-furigana-unknown-only = Readings only over the words not known
settings-sub-known-lines = Lines with no new word
settings-sub-pause-new-only = Pause at the end of a line only when it has a new word
settings-line-end = At the end of each line
settings-line-pause = Pause at the end of each line (Shift+P)
settings-listen-first = Hide the text until the line was listened to once
settings-line-repeats = Play the line again (times)
settings-line-wait = Then go on by itself after (seconds, 0 = never)
settings-line-end-hint = For listening practice: listen without the text, read it while the line is played again, then go on. Any key or click stops the wait, and so does the pointer over the text.
settings-sub-pitch-colors = Colour the pitch accent of the words
settings-sub-pitch-colors-hint = A line over each word, from your pitch dictionaries: blue heiban, red atamadaka, orange nakadaka, green odaka, purple kifuku.
settings-known-words = Known words from Anki and word lists
settings-known-decks = Decks whose cards are known words
settings-known-field = Field with the word
settings-known-hint = Decks separated by commas. A word whose card has an interval of 21 days or more is known, one whose card was studied is being learned; new and suspended cards are left out. They are read each time Nikomiru starts with the colours on, and kept for when Anki is closed. A status you set in a popup wins.
settings-known-read = Read them from Anki now
words-import = Import a word list…
words-export = Export the words…
words-filter = Word lists
words-list-hint = A list has one word per line, known with any reading, or "word,reading,status" lines, where the status is unknown, learning, known or ignored. The export writes the second kind.
toast-known-no-decks = Choose the decks whose cards are known words first, in Settings → Subtitles
toast-known-failed = The known words could not be read from Anki: { $reason }
toast-known-read = From Anki: { $known } words known, { $learning } being learned
toast-words-imported = { $count } words imported from the list
toast-words-import-failed = The word list could not be read: { $reason }
toast-words-exported = { $count } words written to { $path }
toast-words-export-failed = The words could not be written: { $reason }
settings-sub-reveal = Show blurred or hidden subtitles under the pointer
settings-sub-look = Look
settings-sub-font = Font
settings-sub-font-default = The interface's
settings-sub-furigana-size = Furigana size
settings-sub-text-color = Text color
settings-sub-bold = Bold
settings-sub-outline = Outline
settings-sub-shadow = Shadow
settings-sub-box = Box behind the text
settings-sub-position = Main subtitle
settings-sub-edge-bottom = At the bottom
settings-sub-edge-top = At the top
settings-sub-margin = Distance from the edge
settings-sub-look-hint = Distances and the outline are in pixels of a video 1080 pixels high. A transparent shadow or box is not drawn. Subtitles drawn with their ASS styles keep their own colors.
settings-sub-list = Subtitle list
settings-sub-list-text = Text size
settings-sub-list-width = Width
settings-lookup-results = Results in a popup
settings-popup-width = Largest popup width
settings-popup-height = Largest popup height
settings-lookup-hover = Look words up on hover, without Shift
settings-lookup-resume = Resume playback when the pointer leaves the popup
settings-ffmpeg = ffmpeg program
settings-ffmpeg-hint = empty: ffmpeg from PATH
settings-next-start = Tool path changes apply to subsequent operations without restarting Nikomiru.
settings-folders = Files and folders
settings-config-file = Settings file
settings-logs = Logs
settings-copy = Copy
settings-mpv-hint = The mpv options are in the Player tab.
about-tagline = A video player for learning Japanese, with clickable subtitles, dictionaries and Anki cards.
about-license = License:
about-credits = Credits
about-derived = Nikomiru is a Rust rewrite of Fushi and derives from GPL-3.0 code: Fushi, Yomitan (deinflection tables), hoshidicts and the Lapis note type, whose templates ship unchanged. The logo and the icons are original works of the project, under the same license.
about-third-party = Third-party software
about-third-party-file = Licenses
about-third-party-missing = The licenses of the third-party software (THIRD_PARTY_LICENSES.html) come with the packages; this build does not have them. cargo xtask about makes the file.
shortcuts-hint = Keys are physical: a shortcut stays on the same key whatever the keyboard layout. Single keys do nothing while you type in a field.
shortcuts-global = Everywhere
shortcuts-player = Player
shortcuts-popup = Dictionary popup
shortcuts-add = Add a key to { $action }
shortcuts-remove = Remove { $key } from { $action }
shortcuts-default = Default keys for { $action }
shortcuts-press = Press a key… (Esc gives up)
shortcuts-taken = { $key } is already used by { $actions }.
shortcuts-conflict = These keys are used twice: { $keys }. Change them before saving.
action-play-pause = Play/pause
action-seek-back = Seek back
action-seek-forward = Seek forward
action-volume-up = Volume up
action-volume-down = Volume down
action-mute = Mute
action-speed-up = Faster
action-speed-down = Slower
action-speed-reset = Normal speed
action-hold-speed = 2× while held
action-frame-prev = Previous frame
action-frame-next = Next frame
action-screenshot = Save the frame
action-screenshot-subtitles = Save the frame with its subtitles
action-fullscreen = Fullscreen
action-chapter-prev = Previous chapter
action-chapter-next = Next chapter
action-back = Back
action-open-file = Open a file
action-sub-prev = Previous subtitle
action-sub-next = Next subtitle
action-replay-cue = Replay the subtitle
action-replay-prev-cue = Replay the previous subtitle
action-sub-list = Subtitle list
action-sub-search = Search the subtitles
action-sub-blur = Blur the subtitles
action-sub-hide = Hide the subtitles
action-sub-toggle = Subtitles on/off
action-sub-auto-pause = Pause at the end of each line
action-sub-delay-minus = Subtitles 100 ms earlier
action-sub-delay-plus = Subtitles 100 ms later
action-sub-align-prev = Align the previous subtitle here
action-sub-align-next = Align the next subtitle here
action-popup-next = Next entry
action-popup-prev = Previous entry
action-create-card = Create the card
mining-advanced-title = Card for { $word }
mining-sentence = Sentence
mining-no-sentence = No subtitle line: the card has no sentence.
mining-add-previous = Add the line before
mining-drop-previous = Remove the first line
mining-add-next = Add the line after
mining-drop-next = Remove the last line
mining-audio-section = Sentence audio
mining-audio = Put the sentence audio on the card
mining-start = Start
mining-end = End
mining-preview = ▶ Listen
mining-picture = Picture
mining-picture-click = The frame where you clicked
mining-picture-start = The frame at the start of the sentence
mining-picture-none = No picture
mining-create = Create the card
mining-cancel = Cancel
action-create-card-advanced = Create the card by hand
action-lookup-subtitle = Look up the subtitle shown
action-lookup-prev = Look up from the word before
action-lookup-next = Look up from the word after
action-settings = Settings
anki-config-not-saved = config.toml could not be read, so it was not written: these settings last until Nikomiru closes. Fix the file and save again.
anki-deck-missing = Anki has no deck { $name }: choose another, or create it.
anki-note-type-missing = Anki has no note type { $name }: choose another, or create Lapis.
toast-muted = Muted
toast-unmuted = Sound on

error-file = Cannot play “{ $file }”: { $reason }.

# Settings (nikomiru-core ConfigError, PathsError)
error-config = The settings file { $path } is not valid at line { $line } ({ $reason }). The defaults are in use until you fix it.
error-config-read = The settings file { $path } cannot be read ({ $reason }). The defaults are in use.
error-config-write = The settings cannot be saved to { $path } ({ $reason }). Check that the folder is writable.
error-config-dir = The settings folder { $path } cannot be written ({ $reason }): the settings will not be saved. If it was made with sudo, give it back to yourself: sudo chown -R $USER: { $path }
error-config-serialize = The settings cannot be saved ({ $reason }).
error-config-values = Some settings in { $path } have a value of the wrong kind and use their default: { $keys }. Saving the settings writes the defaults over them.
error-paths = HOME is not set: Nikomiru cannot find its folders.
error-keyring = The system keyring cannot be read ({ $reason }): keys and passwords are missing until it can. Nothing was deleted.
error-keyring-kept = The system keyring cannot be written ({ $reason }): keys and passwords stay in config.toml for now.

# Library (nikomiru-library LibraryError)
error-library = The library cannot be used ({ $reason }): positions and history are not saved.
error-library-record = A library record is damaged ({ $reason }).
error-library-io = The library file { $path } cannot be used ({ $reason }).
error-library-read-only = The library was written by a newer version of Nikomiru: it is open read-only.
error-library-schema = The library file is damaged: it has no valid version. Nikomiru leaves it as it is.
error-library-unavailable = The library cannot be used: see the log.

# Player (nikomiru-player PlayerError, PlaybackError)
error-player = The player cannot do this ({ $reason }).
error-player-thread = The player cannot start ({ $reason }).
error-player-path = The player cannot use this path: { $path }.
error-video-output = The video cannot be shown: { $reason }
playback-loading-failed = the file is missing, unreadable or damaged
playback-audio-output = no audio output is available
playback-video-output = the video output cannot start
playback-nothing-to-play = the file has no audio or video
playback-unknown-format = the file format is not recognized
playback-unsupported = the file is not supported
playback-other = mpv error { $code }

# FFmpeg (nikomiru-media ToolsError)
error-ffmpeg-missing = FFmpeg was not found. Install it, or set its path in Settings → Advanced: until then, subtitle extraction and card media are off.
error-ffprobe-missing = FFmpeg was found at { $path }, but ffprobe is not next to it.
error-ffmpeg-run = { $path } cannot be run ({ $reason }).
error-ffmpeg-timeout = { $path } did not answer within { $seconds } seconds.
error-ffmpeg-old = FFmpeg { $version } is too old: version { $minimum } or newer is needed.

# External processes (nikomiru-media JobError)
error-job-spawn = { $program } cannot be started ({ $reason }).
error-job-timeout = { $program } did not finish within { $seconds } seconds and was stopped.
error-job-cancelled = { $program } was cancelled.
error-job-failed = { $program } failed: { $reason }

# Dictionaries (nikomiru-dict ImportError, StoreError)
error-dict-io = { $path } cannot be used ({ $reason }).
error-dict-zip = The file is not a valid zip archive ({ $reason }).
error-dict-foreign = { $file } cannot be read ({ $reason }).
error-dict-unsafe = The dictionary contains an unsafe file ({ $entry }): it was not imported.
error-dict-no-index = This is not a Yomitan dictionary: index.json is missing.
error-dict-format = { $file } is not in the Yomitan format ({ $reason }).
error-dict-too-many = The dictionary has more than 10 million entries.
error-dict-glossary = The definition of { $expression } is larger than 10 MiB.
error-dict-empty = The dictionary contains nothing Nikomiru can use.
error-dict-storage-full = The disk is full: free some space and import the dictionary again.
error-dict-cancelled = Import cancelled.
error-dict-store = The dictionary database cannot be used ({ $reason }).
error-dict-same-revision = { $title } revision { $revision } is already installed.
error-dict-unknown = The dictionary no longer exists.

# Anki (nikomiru-anki AnkiError, ANK-004)
error-anki-bad-url = { $url } is not an AnkiConnect address: it starts with http:// or https://.
error-anki-refused = AnkiConnect is not responding on { $url }: is Anki open?
error-anki-timeout = No reply from { $url } in time: the port is probably used by another program.
error-anki-http = AnkiConnect on { $url } could not answer ({ $reason }).
error-anki-protocol = What answers on { $url } is not AnkiConnect ({ $reason }).
error-anki-wrong-key = AnkiConnect refused the API key: check it in the Anki settings.
error-anki-unsupported = This AnkiConnect is too old for { $action }: update it in Anki.
error-anki-no-collection = Anki has no profile open.
error-anki-busy = Anki is busy: try again in a moment.
error-anki-editor-open = Close Anki's Browse, Add and Edit windows, then try again.
error-anki-model-missing = Anki has no note type { $name }: refresh the Anki settings.
error-anki-deck-missing = Anki has no deck { $name }: refresh the Anki settings.
error-anki-duplicate = The card already exists in Anki.
error-anki-empty-note = The first field of the card is empty.
error-anki-commit-unknown = Anki did not confirm { $action }: check in Anki whether the card was made before trying again.
error-anki-lapis-missing = Anki still has no Lapis note type or deck: check Anki, then try again.
error-anki-app-missing = AnkiDroid is not installed: install it from your app store, open it once, then try again.
error-anki-not-allowed = Allow Nikomiru to use AnkiDroid's collection in the request that opened, then try again.
error-anki = AnkiConnect: { $reason }
error-link-invalid = This is not a Nikomiru link to a scene.
error-anki-unavailable = Cards cannot be made: the Anki worker did not start.
error-mining-dictionaries-changed = The dictionaries changed since the popup opened: look the word up again.
error-mining-media = The card's media cannot be made ({ $reason }).
error-later-keep = The card cannot be kept for later ({ $reason }).
error-later-damaged = The card kept for later cannot be read ({ $reason }).
error-mining-no-audio = No card: the sentence audio could not be cut (the video needs an audio track).
error-mining-mapping = No field of the note type has a template: check the field mapping in the Anki settings.
error-mining-note-gone = The last card is no longer in Anki.
error-mining-other-note-type = The last card is a { $name } note, not of the chosen note type: it was not overwritten.
error-mining-overwrite-lost = Anki did not keep the new fields: close the card in Anki's browser and try again.
error-mining-overwrite-unknown = Anki did not confirm the overwrite of the last card: check it in Anki before trying again.
error-mining-not-found = Anki has no card for this word.

# Online subtitles (nikomiru-online OnlineError, ADR 0008)
error-online-no-key = { $provider } has no API key: add it in Settings → Subtitle services.
error-online-bad-url = { $url } is not an address Nikomiru uses: only HTTPS.
error-online-unreachable = { $host } cannot be reached ({ $reason }).
error-online-timeout = No answer from { $host } in time.
error-online-unauthorized = { $provider } refused the API key or the login: check them in Settings → Subtitle services.
error-online-rate-limited = Too many requests to { $provider }: try again in { $seconds } s.
error-online-quota = The { $provider } downloads of today are used up.
error-online-http = { $provider } could not answer (HTTP { $status }).
error-online-gone = { $provider } no longer has this.
error-book-io = The book cannot be opened ({ $reason }).
error-book-format = This is not an EPUB book ({ $reason }).
error-book-too-large = This book is too large.
error-book-no-text = This book has no text: it may be made of pictures.
error-book-cbz = This is not a CBZ archive ({ $reason }).
error-book-no-pages = This archive has no pictures.
error-ocr-model = The reading model cannot run ({ $reason }).
error-ocr-picture = This page cannot be read ({ $reason }).
error-ocr-small = The selection is too small.
error-backup-io = The backup could not be written or read: { $reason }
error-backup-library = The library could not be read: { $reason }
error-backup-damaged = This is not a backup of Nikomiru, or it is damaged.
error-backup-newer = A newer version of Nikomiru made this backup. Update Nikomiru first.
error-backup-unsafe = This backup is not safe to restore.
error-online-protocol = { $provider } gave an unexpected answer ({ $reason }).
error-online-too-large = The file is larger than { $limit } MiB.
error-online-archive = The archive cannot be used ({ $reason }).
error-online-unusable = { $name } cannot be used: only SRT, ASS, SSA, WebVTT and ZIP files.
error-online-io = The subtitles cannot be saved ({ $reason }).
error-online-cancelled = Stopped.

# Single instance (nikomiru-app InstanceError)
error-instance-io = { $path } cannot be used ({ $reason }): more Nikomiru windows may open.
error-instance-no-answer = Nikomiru is already running but does not answer. Close it and try again.

# Subtitles (M2)
subtitles = Subtitles
subtitles-off = Off
subtitle-open-file = Open subtitle file…
subtitle-read-as-text = read as text
subtitle-read-as-text-fetch = read as text (downloads a model of { $size } MB once)
subtitle-search-online = Search online…
subtitle-align = Align with the audio
subtitle-align-sections = Sections of the subtitles…
sub-sections = Subtitles in sections
sub-sections-hint = For subtitles of another cut of the episode (a different advertisement or a part more or less): each section has its own offset. The file is never changed.
sub-sections-find = Find them in the audio
sub-sections-split = Split here
sub-sections-split-hint = A new section from the current line on
sub-sections-busy = Listening to the whole episode…
sub-sections-go = Play from section
sub-sections-remove = Join to the section before
sub-sections-none = The original times, all with the same offset.
sub-sections-trying = You are trying these times: keep them, or restore the original ones.
sub-sections-kept = These times are kept for this subtitle.
sub-sections-keep = Keep
sub-sections-restore = Restore the original times
toast-sub-sections = Subtitles placed in { $count } sections (match { $confidence } %): listen to them, then keep or restore
toast-sub-sections-unsure = No sections found: the audio does not match the subtitles clearly
toast-sub-sections-kept = Sections kept for this subtitle
toast-sub-sections-refused = Sections not kept: too many, or offsets too large
toast-sub-sections-session = These subtitles are read from pictures: the sections last until the video is closed
toast-sub-sections-export = Keep the new times, or restore the original ones, before exporting
subtitle-secondary = Secondary subtitle
subtitle-secondary-shown = Shown
subtitle-secondary-blur = Blurred until hovered
subtitle-secondary-hidden = Hidden until hovered
toast-sub-aligning = Aligning the subtitles with the audio…
toast-sub-aligned = Subtitles aligned with the audio: { $value } ms (match { $confidence } %)
toast-sub-align-unsure = Not aligned: the audio does not match the subtitles clearly (best { $value } ms, match { $confidence } %)
toast-sub-align-none = Nothing to align: no subtitles, or no sound
subtitle-encoding = Encoding
encoding-auto = Automatic
subtitle-list-short = List
player-more = More
subtitle-list = Subtitle list
subtitle-line-edit = Edit line
subtitle-line-edit-title = Edit the line
subtitle-line-start = Start
subtitle-line-end = End
subtitle-line-text = Text
subtitle-line-save = Save
subtitle-line-restore = As in the file
subtitle-line-invalid = Times as m:ss.mmm, the end after the start, and some text (at most 4 KiB).
subtitle-search = Search the subtitles
subtitle-list-close = Close the subtitle list
subtitle-score = Words known: { $known }% · lines with no new word: { $clear }%
subtitle-score-counting = Counting the words… { $done } of { $of } lines
subtitle-list-lines = Lines
subtitle-list-words = Words
subtitle-lines-all = All lines
subtitle-lines-new = With a new word
subtitle-lines-plus-one = One new word (i+1)
subtitle-words-new-only = Only words not known
subtitle-words-all = All shown
subtitle-words-ticked = { $count } ticked:
subtitle-words-card = A card was made of it
library-score-counting = Counting the words of the subtitles…
file-filter-subtitles = Subtitle files
toast-sub-loaded = Subtitles: { $name }
toast-sub-loaded-encoding = Subtitles: { $name } ({ $encoding })
toast-sub-reading = Reading the images of { $name } as text: the words can be clicked when it is done
toast-sub-read-fetching = Downloading the reading model ({ $size } MB, once) to read the images of { $name }
toast-sub-delay = Subtitle offset { $value } ms
toast-sub-blurred = Subtitles blurred
toast-sub-hidden = Subtitles hidden
toast-sub-visible = Subtitles visible
subtitles-disable = Subtitles off
subtitles-auto-pause = Pause at the end of each line
subtitles-move = Move the subtitles
subtitles-move-hint = Drag the subtitle up or down · Esc when done
toast-sub-off = Subtitles off (V to show them again)
toast-sub-on = Subtitles on
toast-auto-pause-on = Pause at the end of each line: on
toast-auto-pause-off = Pause at the end of each line: off
encoding-utf-8 = Unicode — UTF-8
encoding-utf-16le = Unicode — UTF-16 (little-endian)
encoding-utf-16be = Unicode — UTF-16 (big-endian)
encoding-cp932 = Japanese — Shift_JIS (CP932)
encoding-euc-jp = Japanese — EUC-JP
encoding-gb18030 = Chinese, simplified — GB18030
encoding-big5 = Chinese, traditional — Big5
encoding-cp1252 = Western European — Windows-1252
encoding-iso-8859-1 = Western European — ISO-8859-1
error-subtitles = The subtitles cannot be shown: { $reason }
error-subtitle-read = { $path } cannot be read ({ $reason })
error-subtitle-too-large = { $path } is too large for a subtitle file (over 64 MiB)
error-subtitle-encoding = the encoding of { $path } is not recognized: choose it in Subtitles → Encoding
error-subtitle-empty = the file has no subtitle lines
error-subtitle-bitmap = image subtitles are drawn by the player
error-subtitle-read-model = the reading model is not installed
error-subtitle-read-failed = the images could not be read ({ $reason })
error-subtitle-read-cancelled = the reading was stopped

# Shown by the desktop while the screensaver is inhibited (PLY-013).
inhibit-reason = Playing a video

# Dictionary popup
popup-loading = Looking up…
popup-no-results = No dictionary has this word. Import dictionaries in Settings → Dictionaries (📚).
popup-pitch-accent = pitch accent
popup-replay = Replay
popup-goto = Go to the sentence
# The name of the popup's border for screen readers: dragging it resizes the popup.
popup-resize = Resize the popup
kanji-strokes = strokes: { $count }
kanji-radical = radical: { $radical }

# Dictionaries page
dict-page-title = Dictionaries
dict-import = Import…
dict-import-filter = Dictionaries (Yomitan, StarDict, DSL, MDict)
dict-empty = No dictionaries yet. Import a Yomitan dictionary (.zip), for example JMdict or Jitendex, a frequency dictionary or a pitch accent dictionary, or drop it on the window.
dict-importing = Importing
dict-cancel = Cancel
dict-entries = entries
dict-update-offer = Another revision of this dictionary is installed. Update it? Its settings are kept.
dict-update = Update
dict-keep = Keep the installed one
dict-revision = revision
dict-enabled = Used for lookups
dict-move-up = Move up (higher priority)
dict-move-down = Move down
dict-rename = Rename (empty restores the title)
dict-delete = Delete
dict-delete-confirm = Delete this dictionary? Its files are removed.
dict-collapse = Block in the popup
dict-collapse-automatic = Automatic
dict-collapse-expanded = Expanded
dict-collapse-collapsed = Collapsed
dict-type-terms = terms
dict-type-kanji = kanji
dict-type-frequency = frequencies
dict-type-pitch = pitch accents
dict-size-mb = { $whole }.{ $tenth } MB
dict-size-kb = { $size } kB
dict-imported = { $title } imported.
dict-same-revision = { $title } is already installed with this revision.
dict-import-busy = Wait for the import in progress to finish.
dict-css-saved = The style of { $title } is saved.
dict-group-terms = Terms
dict-group-kanji = Kanji
dict-group-frequency = Frequencies
dict-group-pitch = Pitch accent
dict-reference = { $name }, listed under { $group }
dict-language = language { $code }
dict-drag = Drag to change the order
dict-css = Your style for this dictionary (CSS)
dict-css-intro = Your CSS for this dictionary's definitions, applied after its own styles.css. Only colours, font size, weight and style, margins, padding, borders and backgrounds are used, on the selectors Yomitan dictionaries use (a tag, gloss-sc-… classes, data-sc-… attributes).
dict-css-field = CSS of { $title }
dict-css-save = Save
dict-css-revert = Revert
dict-css-clear = Clear
dict-css-unsaved = Not saved yet
dict-css-rules = Rules applied: { $count }
dict-css-dropped = Properties left out: { $list }
dict-css-ignored = Rules ignored: { $list }
error-dict-unavailable = The dictionaries are not available: the library could not be opened.
error-file-dialog = The file dialog is not available: drop the file on the window, or give it on the command line.

# Online subtitles page (MET-009, ADR 0008)
online-page-title = Online subtitles
online-close = Close
online-search-section = Search
online-title = Title
online-season = Season
online-episode = Episode
online-search = Search
online-use = Use
online-episode-n = episode { $n }
online-archive = archive
online-unusable = cannot be used (RAR or 7z)
online-machine = machine translated
online-services = Services and keys…
services-list = Services
services-list-hint = Only the services ticked are searched; between two files that fit as well, the service higher up wins.
services-up = Move { $name } up
services-down = Move { $name } down
services-jimaku-about = Japanese subtitles of anime and dramas, uploaded by the community; needs a free API key.
services-os-about = Subtitles of films and series in many languages, found also by the file's fingerprint; needs an API key, the login is optional.
services-auto-section = Automatic subtitles
services-network = Network
services-metadata = Series metadata
services-metadata-hint = Where "Identify online" in the library asks for the titles, the episodes and the cover of a series. Neither needs a key. Jimaku then finds the subtitles of an identified series by its AniList id.
services-anidb = AniDB
services-anidb-hint = With an AniDB account, "Identify by file" on a series hashes one of its episodes (ed2k) and asks AniDB which series and episode it is, then looks for that title as "Identify online" does. AniDB lets only registered clients in: until Nikomiru's own registration is built in, register a UDP client at anidb.net and enter its name and version here. AniDB is reached over UDP, which cannot go through a proxy: with a proxy set, it is not asked.
online-anidb-user = AniDB user name
online-anidb-password = AniDB password
online-anidb-client = Client name
online-anidb-client-hint = Nikomiru's own
online-anidb-client-version = Client version
online-auto = Search and load subtitles automatically when a video has none in the preferred language
online-aniskip = Ask AniSkip where the opening and ending of an episode are
online-aniskip-hint = For series identified online. AniSkip receives the MyAnimeList number of the series and the episode number; for a season other than the one identified, its title is searched on AniList or MyAnimeList. The answers are kept.
online-jimaku-key = Jimaku API key
online-os-key = OpenSubtitles API key
online-os-user = OpenSubtitles user name (optional)
online-os-password = OpenSubtitles password (optional)
online-proxy = Proxy (optional)
online-show-keys = Show the keys and the password
online-keys-hint = The Jimaku key is in the account page of jimaku.cc; the OpenSubtitles key is a consumer key made on opensubtitles.com (with an account, more downloads a day).
online-save = Save
online-no-video = Open a video first.
online-downloading = Downloading { $name }…
online-nothing-found = No subtitles found: try another title, or no episode.
online-loaded = Subtitles from { $provider }: { $name }
online-auto-none = No online subtitles found for this video.
online-no-providers = No subtitle service is ready: choose one and add its API key in Settings → Subtitle services.

# Player settings page (PLY-016, PLY-018)
player-apply = Apply
player-apply-note = Apply saves the settings and sets the options in mpv now; the profile, the hardware decoder and a removed raw option take effect from the next file or the next start.
player-presets = Presets (mpv.conf)
player-preset-list = Saved presets
player-load = Load…
player-import = Import mpv.conf…
player-export = Export…
player-preset-name = Name
player-save-preset = Save as preset
player-filter-conf = mpv configuration
player-preview = Loading { $source }: nothing changes until you apply it.
player-line-control = a control
player-line-raw = a raw option
player-preview-apply = Apply
player-preview-cancel = Cancel
player-rendering = Rendering
player-audio = Audio
player-advanced = Advanced
player-reset = Reset
player-default = (default)
player-conf = mpv.conf in use
player-conf-hint = The options Nikomiru gives mpv, as in mpv.conf: edit the text or the controls below, then Apply.
player-user-conf = Your mpv.conf was found: Apply uses it in Nikomiru too, Cancel keeps mpv's defaults.
player-raw-ignored = Line { $line }: { $name } is not applied.
player-raw-invalid = Line { $line }: { $error }
player-ignored-fixed = Nikomiru sets it itself
player-ignored-blocked = not allowed: it runs code, loads other files or writes files
player-ignored-no-effect = no effect in Nikomiru
player-ignored-section = profiles in sections are not supported
player-ignored-fit = set by the picture setting in General
player-later = Saved. These take effect from the next file or the next start: { $names }
player-refused = mpv refused: { $names }
player-read-error = { $path } cannot be read ({ $reason }).
player-write-error = { $path } cannot be written ({ $reason }).
player-bad-name = A preset name is letters, digits, spaces, - _ and . only.
player-preset-saved = Preset { $name } saved.
player-exported = Exported to { $path }.

# Library page (LIB-002…LIB-012)
library-title = Library
library-close = Close
library-add-folder = Add folder…
library-continue = Continue watching
library-left = { $time } left
library-series = Series
first-steps-title = First steps
first-steps-hide = Hide
first-steps-dictionary = Import a Yomitan dictionary (JMdict, for example) to look words up.
first-steps-dictionary-button = Dictionaries…
first-steps-folder = Add the folder of your series and films.
first-steps-card = Make your first Anki card: Anki open with AnkiConnect, then + in a popup.
first-steps-card-android = Make your first Anki card: AnkiDroid installed and opened once, then + in a popup.
first-steps-card-button = Anki settings…
library-empty = No videos yet: add a folder with your series and films.
library-watched = { $watched } of { $total } watched
library-folders = Folders
library-grouping = Grouping
library-by-series = By series
library-by-folder = By folder
library-rescan = Scan again
library-back = ← Library
library-name = Name
library-rename = Rename
library-merge-into = Merge into
library-merge = Merge
library-delete = Delete from the library (the files stay)
library-episodes = Episodes ({ $count })
library-play = Play
library-move-to = Move to
library-move = Move
library-split-name = New series from the ticked episodes
library-split = Make it
library-mark-watched = Mark watched
library-mark-unwatched = Mark unwatched (from the start)
library-remove = Remove the ticked episodes from the library (the files stay)
library-scanning = Looking for videos in { $path }…
library-imported = { $added } new videos, { $series } new series.
library-no-folder = { $path } is not a folder that can be read.
library-identify = Identify online
library-identify-hint = Asks AniList (or MyAnimeList, chosen in Settings → Subtitle services) for the titles, the episodes and the cover of this series. Nothing goes online otherwise.
library-identifying = Asking…
library-identify-choose = { $source } has no series with exactly this title: which one is it?
library-identify-pick = This one
library-identify-this = This one: { $title }
library-identify-none-of-these = None of these
library-identify-none = { $source } found nothing for this title: rename the series and try again.
library-identified = Identified as { $title }.
library-identify-again = Identify again
library-identify-file = Identify by file (AniDB)
library-identify-file-hint = Hashes one of this series' episode files and asks AniDB which series it belongs to, then finds it on AniList or MyAnimeList. Only the file's size and hash are sent, with your AniDB account.
library-identify-file-setup = Add your AniDB account in Settings → Subtitle services to identify series from their files.
anidb-no-file = None of this series' episodes is a file on this computer.
anidb-proxy = AniDB is reached over UDP, which cannot go through the proxy in Settings → Subtitle services: it was not asked.
anidb-no-account = Add your AniDB user name and password in Settings → Subtitle services.
anidb-no-client = AniDB lets only registered clients in, and this build has none: register a UDP client at anidb.net and enter its name and version in Settings → Subtitle services.
anidb-unknown-file = AniDB does not know this file. Try "Identify online" with the series' name.
library-forget = Forget
library-online-page = Open on
library-online-episodes = { $count ->
    [one] { $count } episode
   *[other] { $count } episodes
}

# Next episode (LIB-009)
next-up = Next episode in { $seconds } s
next-up-play = Play now
next-up-cancel = Cancel

# Word audio (AUD-001…AUD-008)
word-audio-button = Word audio
word-audio-hint = Play the word; right click: every source
word-audio-loading = Asking the sources…
word-audio-none = No audio for this word.
word-audio-unavailable = Word audio cannot play: see the log.

# Word audio tab (AUD-001, AUD-005, AUD-006)
audio-save = Save
audio-sources = Sources, in the order they are asked
audio-sources-hint = A source is an address with {"{"}term{"}"} and {"{"}reading{"}"}, such as a local audio server for Yomitan, which answers with a Yomitan list of audio files or with the audio itself (only HTTPS, or HTTP on this computer); or the android.db of the Local Audio Server for Yomichan, read from disk. None is built in.
audio-source-n = Source { $n }
audio-name = Name
audio-url = Address
audio-up = Move source { $n } up
audio-down = Move source { $n } down
audio-remove = Remove source { $n }
audio-add = Add a source
audio-playing = Playing
audio-autoplay = Play the word by itself when a popup opens
audio-volume = Volume
audio-database = Choose the database of source { $n }
audio-database-button = Database…
audio-database-filter = Databases of audio
audio-priority = Sub-sources, in order
word-audio-database = The audio database { $path } cannot be used ({ $reason }).

# Statistics (STA-005)
stats-title = Statistics
stats-export = Export CSV…
stats-csv-filter = CSV files
stats-exported = The sessions are in { $path }.
stats-under-minute = < 1 min
stats-minutes = { $m } min
stats-hours = { $h } h { $m } min
stats-today = Today: { $time } · { $chars } characters
stats-week = 7 days: { $time } · { $chars } characters
stats-all = In all: { $time } · { $chars } characters
stats-chart = Time watched by day
stats-range = { $n } days
stats-day = { $date }: { $time } · { $chars } characters
stats-calendar = The year
stats-series = By series
stats-time-chars = { $time } · { $chars } characters
stats-sessions = Sessions
stats-none = No session yet: they are recorded while you watch.
stats-session = { $time } · { $chars } characters · { $lookups } { $lookups ->
    [one] lookup
   *[other] lookups
} · { $cards } { $cards ->
    [one] card
   *[other] cards
}
stats-delete = Delete
stats-delete-session = Delete the session of { $date }, { $name }

settings-servers = Media servers
servers-added = Servers added
servers-none = No server yet. Nikomiru connects to one only after you add it.
servers-add-jellyfin = Add a Jellyfin or Emby server
servers-name = Name
servers-address = Address
servers-address-hint = http://192.168.1.10:8096
servers-user = User
servers-password = Password
servers-unencrypted = Allow an unencrypted connection
servers-unencrypted-warning = Your password and token will travel in clear. Only needed for an http:// address outside your own network.
servers-log-in = Log in
servers-add-plex = Add Plex servers
servers-plex-hint = You sign in on plex.tv in your browser: no password goes through Nikomiru.
servers-sign-in-plex = Sign in with Plex
servers-cancel = Cancel
servers-plex-stopped = The Plex sign-in stopped before it was done.
servers-check = Libraries
servers-remove = Remove
servers-added-count = { $count ->
    [one] One server added.
   *[other] { $count } servers added.
}
servers-this-server = This server
servers-search = Search this library
servers-empty = Nothing here.
servers-more = More
servers-watched = Watched
servers-started = Started

settings-backup = Backup
backup-file = Backup to a file
backup-file-hint = Your settings, library, progress, statistics and downloaded subtitles in one file.
backup-dictionaries = Include the dictionaries (large)
backup-secrets = Include keys and passwords
backup-secrets-warning = The file will hold them in clear: keep it somewhere safe.
backup-make = Back up…
backup-restore = Restore…
backup-filter = Nikomiru backups
backup-restore-confirm = A backup of { $date }, made by Nikomiru { $version }. It replaces your settings, library and statistics at the next start; what is there now is kept in before-restore.
backup-restore-yes = Restore at the next start
backup-automatic = Backups made by themselves
backup-automatic-hint = At start, when the last is older than chosen: your settings (without keys), library, progress and subtitles, in the folder backups of Nikomiru's data. Restore… one of them to go back to that day.
backup-every = Every
backup-every-off = Never
backup-every-daily = Day
backup-every-weekly = Week
backup-kept = Keep
backup-done = Backup written.
backup-restored = The backup is ready: close and reopen Nikomiru to restore it.
sync-title = Sync with WebDAV
sync-hint = Progress, statistics and cards stay the same on your computers, through a folder on a server of yours (Nextcloud and the like: use an app password). Settings, series and dictionaries stay on each computer. Files on the server are encrypted only with a passphrase (below).
sync-automatic = Sync at start and close
sync-now = Sync now
sync-saved = Saved.
sync-checked = The folder can be written.
sync-done = Synced with { $devices } other devices; { $skipped } skipped.
sync-passphrase = Passphrase
sync-passphrase-hint = With a passphrase, the files Nikomiru writes to the server are encrypted, and only computers with the same passphrase can read them. Set the same one on each computer; if you forget it, what is on the server cannot be read, but nothing on your computers is lost.
sync-locked = { $count } encrypted with another passphrase, or with one while none is set here.

chapters = Chapters
chapter-n = Chapter { $n }
word-audio-setup = No pronunciation source yet: add one in the settings
hooker-title = Texthooker
hooker-connected = Connected
hooker-waiting = Waiting for the hooker…
hooker-clear = Clear
hooker-clipboard = Read the clipboard too
hooker-hint = Lines from Textractor's or LunaTranslator's WebSocket appear here: click a word to look it up, and make a card from the popup, with the sentence and no picture or audio. Ctrl+V adds what you copied. Reading the clipboard in the background needs wl-paste or xclip, and does not work on GNOME Wayland; only Japanese text is kept.
hooker-hint-android = Lines from Textractor's or LunaTranslator's WebSocket on another device appear here, and the text you copy in other apps when you come back to Nikomiru: tap a word to look it up, and make a card from the popup, with the sentence and no picture or audio. Only Japanese text is kept.
hooker-no-clipboard = No program to read the clipboard: install wl-paste or xclip.

books-title = Books
books-add = Add a book or manga…
books-folder = Add a folder of pages…
books-none = No book yet. Add an EPUB, manga, HTML, TXT, Markdown, HTMLZ, RTF, DOCX or text-layer PDF, paste text, or open a web page by its address. Original files stay where they are.
books-audiobook = Open an audiobook…
books-audio-filter = Audio files
books-filter = Books, manga, HTML/TXT/Markdown, Mokuro, HTMLZ/RTF/DOCX/PDF
books-remove = Remove { $title }
books-back = ← Books
books-vertical = Vertical
books-next = Next chapter
books-read = Read
books-score-analyse = Analyse
books-score-refresh = Refresh
books-score-analyse-title = Analyse comprehension of { $title }
books-score-counting = Analysing the book…
books-score-summary = Comprehension: { $known }% · { $clear }%
books-score-detail = { $known }% of word tokens known · { $clear }% of paragraphs with no new word, across the whole book
books-score-no-text = No analysable text
books-score-too-long = Too large for book analysis
books-score-failed = Analysis unavailable
books-score-wait = Another book is being analysed
books-score-source-changed = The book file has changed. Open it to refresh its library record, then analyse it again.
books-words = Words
books-words-search = Find a word or reading
books-chapter-score = Chapter: { $known }% known words · { $clear }% paragraphs with no new word
books-chapter-counting = Counting the chapter: { $done } of { $of } paragraphs
books-chapter-too-long = This chapter is too long to count. You can continue reading.
books-previous = Previous chapter
books-next-page = Next page
books-previous-page = Previous page
manga-double = Two pages
manga-text = Text on the page
settings-manga = Manga
settings-ocr-ahead = Pages read ahead
settings-ocr-memory = Memory for the text read
settings-ocr-hint = After the pages shown, Nikomiru reads this many pages ahead in the background and keeps their text in memory; past the memory set, the pages farthest from the one shown are forgotten first (they stay on disk and come back at once). A page's text takes a few kilobytes.
popup-move = ⠿ Move
popup-move-hint = Drag to move the dictionary: in manga it opens here from now on.
popup-move-reset = ↺
popup-move-reset-hint = Restore the dictionary's size and position next to the word
manga-page = Page { $number }
manga-bad-page = This page cannot be shown.
manga-offer = To read the text on a page, Nikomiru needs a reading model of { $size } MB, fetched once from Hugging Face. It runs on this computer: pages go nowhere.
manga-credit = Models: manga-ocr by kha-white (Apache-2.0) and comic-text-detector by dmMaze (GPL-3.0), trained on the Manga109-s dataset.
manga-fetch = Download the model
manga-fetching = Downloading the model: { $percent } %
manga-needs-model = Fetch the reading model first (button above): then a box dragged over a balloon is read.
manga-hint = Drag a box around a balloon: it is read and its first word opens in the dictionary; click the other words under the page.
manga-ready = The page has been read: click a word on the page to look it up, or drag a box around text it missed.
manga-preparing = Finding the text on this page…
manga-pages-offer = Pages can be read ahead, so that their words are clicked at once: that needs a text detector of { $size } MB.
manga-pages-fetch = Download the detector
manga-reading = Reading…
manga-nothing = No text was found there.

# Review (REV-001…REV-006)
review-title = Review
review-title-due = Review ({ $count })
review-deck = Nikomiru's review
review-in-library = This card is in Nikomiru's review: Library → Review.
error-review-no-library = Cards for the review need the library, which could not be opened.
review-count-new = New: { $count }
review-count-learning = Learning: { $count }
review-count-due = To review: { $count }
review-reload = Reload
review-undo = Undo
review-done = Nothing to review now.
review-next = The next card comes back in { $when }.
review-total = { $count ->
    [one] One card in the review.
   *[other] { $count } cards in the review.
}
review-empty-hint = To make cards here instead of in Anki, choose "Nikomiru's review" in Settings → Anki → Cards go to: the card button of a popup then adds them.
review-show = Show the answer
review-show-keys = Space or Enter; then 1–4 to answer
review-sentence-audio = ▶ Sentence
review-word-audio = ♪ Word
review-scene = Open the scene
review-delete = Delete
review-delete-confirm = Delete? Click again
review-again = Again
review-hard = Hard
review-good = Good
review-easy = Easy
review-minutes = { $n } min
review-hours = { $n } h
review-days = { $n } d
review-months = { $n } mo
review-years = { $n } y
anki-destination = Cards go to
anki-destination-anki = Anki
anki-destination-nikomiru = Nikomiru's review
anki-destination-later = Anki, later
anki-destination-later-hint = Cards are made at once, with their audio and picture, and kept on this computer: Anki need not be open. Send them below when it is.
anki-later = Cards for later ({ $count })
anki-later-none = No card is kept.
anki-later-remove = Remove
anki-later-damaged = A card that cannot be read: remove it.
anki-later-send = Send to Anki
anki-destination-hint = Nikomiru's review keeps the cards in the library and brings them back with FSRS on the Library page's Review tab: Anki is not needed.
review-settings = Review in Nikomiru
review-retention = Share of cards remembered when they come back
review-new-per-day = New cards a day
books-web = Web page
books-web-open = Open
error-book-not-page = This page cannot be read: its text is in an encoding Nikomiru does not know.
stats-words = Words
stats-words-set = Known: { $known } · learning: { $learning } · ignored: { $ignored }
stats-words-anki = From Anki: { $known } known, { $learning } learning
stats-words-days = Words known, the last 30 days
stats-words-day = { $ago ->
    [0] Today
    [1] Yesterday
   *[other] { $ago } days ago
}: { $count } words known
stats-review = Review
stats-review-today = Today: { $count } answers, { $kept } remembered
stats-review-retention = Remembered in review, last 30 days: { $percent } %
stats-review-retention-none = Remembered in review, last 30 days: no answer yet
stats-review-cards = { $new } new · { $learning } learning · { $young } young · { $mature } mature
stats-review-days = Answers a day, the last 30 days
stats-review-day = { $ago ->
    [0] Today
    [1] Yesterday
   *[other] { $ago } days ago
}: { $count } answers
stats-review-ahead = Cards due, the next 7 days
stats-review-due = { $in ->
    [0] Today
    [1] Tomorrow
   *[other] In { $in } days
}: { $count } cards
review-study = Study
review-cards = Cards ({ $count })
review-search = Search
review-no-match = No card holds that.
review-shown = The first { $shown } of { $count } cards: search to find the others.
review-phase-new = New
review-phase-learning = Learning
review-phase-review = In review
review-phase-relearning = Relearning
review-due-now = due now
review-answers = { $reps ->
    [one] 1 answer
   *[other] { $reps } answers
}, { $lapses } forgotten
review-reset = Start over
review-reset-confirm = Start over? Click again
books-along = Read along
books-along-hint = Play an audiobook with its timed text, then come back to its book: the page follows what you hear.
books-along-none = Nothing with timed text is playing: open the audiobook first.
books-along-not-found = No line of the audiobook was found in this book.
books-along-found = { $found } of { $count } lines of the audiobook found in the book.
books-listen = Listen from here

# Setup assistant (INS-001…INS-006)
setup-title = Setup assistant
setup-close = Close
setup-open = Configure dictionaries, audio, cards and tools…
setup-open-hint = Download free dictionaries, word audio and support tools, and choose how cards are made.
setup-first-steps = Dictionaries, word audio, cards and support tools in one place:
setup-intro = Choose what to install. Nothing is downloaded until you press Install; downloads continue while you use Nikomiru. Incomplete support-tool downloads restart when you try again.
setup-dictionaries = Dictionaries
setup-dictionaries-hint = Downloaded from where their makers publish them, then imported as a file you chose would be.
setup-license-unstated = terms of its source, not stated
setup-audio = Word audio
setup-audio-hint = From Fushi's recommended pack: only the library ticked is downloaded, not the pack's dictionaries. The pack is made by Fushi's author, and the licenses of its recordings are not stated.
setup-audio-japanese = Japanese pronunciations
setup-audio-english = English pronunciations
setup-install = Install
setup-stop = Stop
setup-cards = Cards
setup-cards-anki = Anki
setup-cards-review = Nikomiru's review
setup-anki-answers = Anki answers (AnkiConnect { $version }).
setup-anki-lapis-in-use = Cards go to the Lapis note type.
setup-anki-use-lapis = Use the Lapis note type
setup-anki-away = Anki does not answer.
setup-anki-steps = Install Anki from apps.ankiweb.net, then in Anki: Tools → Add-ons → Get Add-ons…, code 2055492159 (AnkiConnect), and restart Anki. Keep Anki open while you make cards.
setup-anki-retry = Try again
setup-anki-later = Keep cards for later meanwhile
setup-state-installed = installed
setup-state-waiting = waiting
setup-state-downloading = { $percent } % of { $size }
setup-state-importing = importing
setup-state-done = done
setup-finished = The setup assistant has finished.
error-setup-space = Not enough free space: { $need } needed, { $free } free.
error-setup-no-library = The pack has no { $name }.
error-setup-not-audio = The file downloaded is not a word audio database ({ $reason }).

# AUD-010
condense-export = Export condensed audio
condense-folder = Folder for condensed audio
condense-hint = One audio file per episode, with a chapter for each line. Uses the subtitle and audio choices saved for the episode.
condense-running = Exporting condensed audio…
condense-cancel = Cancel audio export
condense-cancelled = Export cancelled. Files written: { $count }; episodes failed: { $failed }.
condense-done = Audio files written: { $count }; episodes failed: { $failed }.
condense-no-subtitles = No usable text subtitles. Choose a text track or read the graphic subtitles as text first.
condense-no-audio = This episode has no audio track to export.
condense-local-only = Series audio export requires a local video file.
condense-failed = Audio export failed: { $reason }

# PLY-023
webvideo-open = Open web video
webvideo-address = Video page address
webvideo-hint = Open a video page with yt-dlp installed on your computer. Its text subtitles can be looked up and made into cards.
webvideo-cancel = Cancel
webvideo-play = Open video
webvideo-opening = Opening web video…
webvideo-unavailable = The web video worker could not start. Local files can still be played.
webvideo-missing = yt-dlp was not found. Install it or set its path in Settings → Advanced.
webvideo-failed = The web video could not be opened. Check the address, its availability and whether yt-dlp is up to date.
webvideo-stream = No supported media stream was found. Live, DRM-protected and segmented-only videos are not supported.
webvideo-invalid = Enter a valid HTTPS video page address.
webvideo-cancelled = Opening the web video was cancelled.
settings-yt-dlp = yt-dlp executable
settings-yt-dlp-hint = Empty: NIKOMIRU_YT_DLP, then PATH

# KNW-017: explicit series comprehension
library-score-analyse = Analyse
library-score-refresh = Refresh
library-score-analyse-title = Analyse comprehension of { $title }
library-score-loading = Reading the episode list…
library-score-counting = Analysing episodes: { $done } / { $total }
library-score-summary = Comprehension: { $known }% · { $clear }%
library-score-detail = { $known }% of word tokens known · { $clear }% of lines with no new word, across the analysed episodes
library-score-coverage = { $scored } / { $total } episodes analysed · { $failed } failed
library-score-unavailable = No analysable subtitles
library-score-too-large = Too many episodes for series analysis

# KNW-018: historical playback encounters
stats-encounters = New words met by episode
stats-encounters-detail = Distinct words that were new when encountered during playback. Later status changes keep this history.
stats-encounters-episode = { $title }: { $count } new words met

condense-reading = Wait for subtitle reading to finish before exporting condensed audio.

error-subtitle-vobsub-index = The VobSub index is damaged or does not identify a readable language track.

analysis-cancel = Cancel analysis

analysis-words = Study words
analysis-words-back = Back to list

analysis-export-shown = Export shown
analysis-export-selected = Export selected
analysis-export-saved = Vocabulary saved to { $path }.
analysis-export-too-large = This vocabulary exceeds the 16 MiB export limit.

encounter-history-open = Inspect history
encounter-history-clear = Clear episode history
encounter-history-coverage = Showing { $shown } of { $total } historical words (first encounter: Unix ms).

analysis-order = Comprehension order
analysis-order-original = Library order
analysis-order-most = Most known first
analysis-order-least = Least known first
analysis-only-scored = Only scored
analysis-minimum-known = Minimum known %

analysis-source-changed = The source or dictionaries changed during analysis. Please refresh.

vocabulary-status-filter = Word status filter
vocabulary-all-statuses = All statuses
vocabulary-card-filter = Card filter
vocabulary-any-card = Any card
vocabulary-with-card = With card
vocabulary-without-card = Without card

vocabulary-order = Vocabulary order
vocabulary-frequency-desc = Most frequent first
vocabulary-frequency-asc = Least frequent first
vocabulary-expression = Expression order
vocabulary-reading = Reading order

vocabulary-copy-shown = Copy shown
vocabulary-copy-selected = Copy selected
vocabulary-copied = Vocabulary copied.

encounter-export = Export full episode history
encounter-export-saved = Episode history saved to { $path }.

episode-words-title = Study words: { $title }

sub-reading-preparing = Preparing subtitle reading…
sub-reading-progress = Read { $done } / { $total } pictures
sub-reading-cancel = Cancel reading

sub-export = Export current text as SRT…
sub-export-filter = SubRip subtitles
sub-export-unavailable = Complete nonempty text subtitles are required for export.
sub-export-too-large = This subtitle track exceeds the 16 MiB export limit.
sub-export-saved = Subtitles saved to { $path }.

sub-export-failed = Subtitles could not be saved: { $reason }

analysis-cache-title = Analysis count cache
analysis-cache-usage = { $files } files · { $bytes } bytes
analysis-cache-unavailable = Cache usage is unavailable.
analysis-cache-refresh = Refresh cache usage
analysis-cache-clear = Clear count cache
analysis-cache-detail = Up to 64 MiB of derived book/episode counts. Current analyses stay open; completed work may refill the cache.

study-report-export = Export analysed summaries…
study-report-empty = No completed analyses are available for this report.
study-report-saved = Comprehension report saved to { $path }.
study-report-failed = The report could not be saved: { $reason }

# Selected private support tools (INS-007).
setup-tools = Support tools
setup-tools-hint = Select the tools to install. Existing working tools are reused. yt-dlp also requires FFmpeg and Deno. Downloads are checked and installed for this application without administrator privileges.
setup-runtime-ready = Playback, graphics and TLS libraries are provided by the application package or operating system.
setup-tools-refresh = Check installed tools
setup-tool-required = Required by the selection
setup-tool-available = Available locally; will be reused
setup-tool-model = Local OCR model
setup-tool-checking = Extracting and checking…
setup-tool-unsupported = No installer available for this platform
setup-tool-cancelled = Installation cancelled
setup-tool-invalid = The tool or installation plan is invalid.
setup-tool-missing = The tool was not found.
setup-tool-archive = The archive is incomplete or contains unsafe entries.
setup-tool-too-large = The download or extracted files exceed the size limit.
setup-tool-damaged = The installation location cannot be safely replaced.
setup-tool-space = Not enough free disk space for installation.
setup-tool-dependency = A required component could not be installed.
setup-tool-failed = Installation failed: { $reason }
settings-deno = Deno executable or folder

# Subtitle study selections (SUB-035).
sub-study-tools = Study tools
sub-select-shown = Select shown lines
sub-selection-clear = Clear line selection
sub-export-selected = Export selected lines as SRT…
sub-select-line = Select line

sub-copy-shown = Copy shown transcript
sub-copy-selected = Copy selected transcript
sub-transcript-copied = Transcript copied

sub-vtt-shown = Export shown as WebVTT…
sub-vtt-selected = Export selected as WebVTT…
sub-vtt-filter = WebVTT subtitles

sub-bilingual-shown = Export shown bilingual transcript…
sub-bilingual-selected = Export selected bilingual transcript…

sub-window-from = From current time
sub-window-to = Until current time
sub-window-reset = Reset time window

vocabulary-min-count = Minimum occurrences
vocabulary-max-count = Maximum occurrences
vocabulary-reset-counts = Reset occurrence limits

vocabulary-shown-words = Shown words
vocabulary-selected-words = Selected words
vocabulary-occurrences = Occurrences

vocabulary-lookup = Look up in dictionary

vocabulary-examples = Examples in subtitles
vocabulary-examples-clear = Clear word examples
vocabulary-examples-unavailable = Examples are unavailable until the complete current subtitle has been analysed.

frequency-export-shown = Export shown frequency dictionary…
frequency-export-selected = Export selected frequency dictionary…
frequency-export-invalid = The frequency export needs unique nonempty words and positive supported counts.

vocabulary-exact = Exact word or reading

sub-speed-tools = Reading speed (characters/s)
sub-speed-min = Minimum characters/s
sub-speed-max = Maximum characters/s
sub-speed-reset = Reset reading speed

sub-stats-title = Scope statistics
sub-stats-shown = Shown
sub-stats-selected = Selected
sub-stats-lines = lines
sub-stats-characters = characters
sub-stats-dialogue = Dialogue

sub-bilingual-srt-shown = Export shown bilingual SRT…
sub-bilingual-srt-selected = Export selected bilingual SRT…

sub-previous-match = Previous matching line
sub-next-match = Next matching line

vocabulary-presets = Reusable study filters
vocabulary-preset-save = Remember filters
vocabulary-preset-apply = Apply remembered filters
vocabulary-preset-clear = Forget remembered filters
vocabulary-preset-hint = Remembered only for this session. Selections remain specific to each view.
vocabulary-preset-too-long = The search is too long to remember (4096-byte limit).

vocabulary-named-presets = Named study presets
vocabulary-preset-name = Preset name
vocabulary-preset-store = Save named preset
vocabulary-preset-delete = Delete preset

vocabulary-script-any = Any script
vocabulary-script-kanji = Contains kanji
vocabulary-script-kana = Contains kana
vocabulary-script-latin = Contains Latin letters

vocabulary-length-min = Minimum headword length
vocabulary-length-max = Maximum headword length
vocabulary-length-reset = Reset length

sub-duration-tools = Cue duration
sub-duration-min = Minimum duration (ms)
sub-duration-max = Maximum duration (ms)
sub-duration-reset = Reset duration

sub-mask-text = Hide subtitle text for listening
sub-reveal-shown = Reveal shown lines
sub-mask-again = Hide revealed lines again
sub-reveal-line = Reveal line

sub-vocabulary-shown = Study vocabulary of shown lines
sub-vocabulary-selected = Study vocabulary of selected lines
sub-vocabulary-all = Return to full subtitle vocabulary

sub-html-shown = Export shown as HTML study sheet
sub-html-selected = Export selected as HTML study sheet
sub-html-translation = Reveal translation
sub-html-filter = HTML study sheet

sub-invert-shown = Invert shown line selection

vocabulary-batch-tools = Vocabulary study batches
vocabulary-batch-next = Select next batch
vocabulary-batch-clear = Clear shown selection
vocabulary-batch-invert = Invert shown selection
vocabulary-batch-size = Words per batch

sub-practice-current = Repeat current line
sub-practice-stop = Stop repetition
sub-practice-remaining = Passes remaining: { $count }

sub-practice-tools = Sentence repetition
sub-vocabulary-tools = Vocabulary from these lines
sub-html-tools = HTML study sheets

sub-text-tools = Caption text filters
sub-text-min = Minimum characters
sub-text-max = Maximum characters
sub-text-reset = Reset character bounds

sub-unique-captions = First occurrence of each caption only

sub-shape-any = Any line structure
sub-shape-single = Single-line captions
sub-shape-multiple = Multiline captions

vocabulary-reading-tools = Reading and coverage filters
vocabulary-reading-any = Any reading
vocabulary-reading-distinct = Has a distinct reading
vocabulary-reading-same = No distinct reading

vocabulary-coverage-target = Keep top words covering this occurrence percentage
vocabulary-coverage-reset = Reset coverage target

sub-presets = Saved subtitle study presets

vocabulary-html-tools = Vocabulary HTML study sheets
vocabulary-html-shown = Export shown vocabulary as HTML
vocabulary-html-selected = Export selected vocabulary as HTML
vocabulary-html-reading = Reveal reading

sub-context-exact = Exact examples only
sub-context-one = One neighbouring line
sub-context-two = Two neighbouring lines
sub-context-hit = Exact word example

action-study-previous = Previous matching subtitle
action-study-next = Next matching subtitle
action-study-reveal = Reveal current study line
action-study-select = Toggle current study line selection

sub-practice-shown = Repeat shown lines
sub-practice-selected = Repeat selected lines
sub-practice-passes = Passes per line
sub-practice-cues = Lines remaining: { $count }
sub-practice-unavailable = A complete queue of 1–1000 valid subtitle lines within the media is required.

sub-search-exact = Match the whole caption

sub-order-source = Source order
sub-order-short = Shortest duration
sub-order-long = Longest duration
sub-order-text = Shortest text

sub-time-edit = Enter study time bounds
sub-time-from = From (seconds or H:MM:SS.mmm)
sub-time-to = Until (seconds or H:MM:SS.mmm)
sub-time-apply = Apply time bounds
sub-time-invalid = Enter valid times with the end after the start; leave empty for no bound.

sub-copy-export = Copy and export

sub-preview-title = Subtitle translation
sub-preview-show = Show translation for line
sub-preview-empty = No overlapping translation.

vocabulary-practice-mask = Practice recalling words from readings
vocabulary-practice-reveal = Reveal shown words
vocabulary-practice-hide = Hide words again
vocabulary-practice-word = Reveal word

vocabulary-practice-select = Select practice word

vocabulary-undo-status = Undo word status
vocabulary-undo-unavailable = The previous status change can no longer be undone.

sub-practice-pause = Pause between passes (ms)
sub-practice-wait = Waiting: { $count } ms

sub-practice-skip = Skip current line
sub-practice-restart = Restart current line

vocabulary-examples-export-shown = Export examples of shown words
vocabulary-examples-export-selected = Export examples of selected words

study-presets-import = Import study presets…
study-presets-export = Export study presets…
study-presets-filter = Study presets (JSON)
study-presets-invalid = The preset file is invalid or contains unsupported filter keys.
study-presets-too-large = The preset file or merged collection exceeds its size limits.
study-presets-unsupported = This preset file format version is not supported.
study-presets-import-failed = Could not read or save presets: { $reason }

recall-title = Vocabulary recall
recall-reveal = Reveal answer
recall-skip = Skip word
recall-complete = Round complete
recall-no-reading = No separate reading. Reveal the word when ready.
recall-remaining = Words remaining
recall-start-shown = Recall shown vocabulary
recall-start-selected = Recall selected vocabulary
recall-unavailable = Choose 1–1000 unique words with bounded, valid headwords and readings.

recall-again = Again
recall-good = Good
recall-good-total = Words rated Good
recall-again-total = Again ratings
recall-skipped-total = Skipped words
recall-attempts-total = Attempts

action-recall-reveal = Reveal recall answer
action-recall-again = Recall: Again
action-recall-good = Recall: Good

shortcuts-recall = Vocabulary recall

recall-hints-capture = Capture current subtitle examples
recall-hints-reveal = Reveal sentence hints
recall-hints-unavailable = Complete analysed primary subtitles are required; hints must fit the capture limits.

recall-restart-original = Restart original order
recall-restart-reverse = Restart reversed
recall-restart-shuffle = Restart shuffled

recall-save = Save recall progress…
recall-load = Open saved recall…
recall-file-filter = Recall progress (JSON)
recall-file-invalid = The recall file is invalid or contains inconsistent progress.
recall-file-too-large = The recall file exceeds its size limits.
recall-file-version = This recall file version is not supported.
recall-file-error = Could not read or save recall progress: { $reason }

recall-results-export = Export recall results…

recall-followup-difficult = Start difficult-word round
recall-followup-skipped = Start skipped-word round
recall-followup-unavailable = Finish the round first and choose a category containing words.

recall-history = Recall summary history
recall-history-record = Record this summary
recall-history-clear = Clear saved summaries
recall-history-remove = Remove summary
recall-history-empty = No recall summaries saved.
recall-history-words = Words
recall-history-error = Could not save recall history: { $reason }
recall-history-unsaved = The latest history changes have not been saved.
recall-history-retry = Retry saving

books-paste = Paste text…
books-paste-title = Title
books-paste-content = Text
books-paste-markdown = Interpret as Markdown
books-paste-read = Read text
books-paste-hint = Saved locally for reopening. Maximum 4 MiB. Markdown keeps headings and ruby; links and images are not opened.
error-book-invalid-text = This text document cannot be read. Use UTF-8, a title of at most 256 characters and plain text or supported Markdown.

error-book-mokuro = This Mokuro volume is unsupported or has invalid local images or text coordinates.
mokuro-ready = The page has its text: click a word on the page to look it up.
mokuro-empty-page = This page has no imported text regions.
mokuro-region = Read region { $number } on page { $page }

# PHR-001…PHR-003: independent local phrase notebook.
phrases-title = Phrase notebook
phrases-new = New phrase
phrases-capture = Capture current source
phrases-text = Phrase
phrases-definition = Meaning / definition
phrases-context = Original sentence
phrases-language = Study language
phrases-save = Save phrase
phrases-cancel = Cancel
phrases-search = Search phrases
phrases-export = Export shown phrases
phrases-edit = Edit phrase
phrases-delete = Delete phrase
phrases-source = Open source
phrases-readonly = The library is read-only or unavailable.
phrases-error = Cannot save: invalid phrase, duplicate, or notebook limit reached.
phrases-invalid = Enter a phrase contained literally in its context (or leave context empty). Maximum: 4 KiB phrase/definition, 16 KiB context.
phrases-source-missing = The original source is unavailable.
phrases-status = Phrase status

# CLO-001…CLO-004: explicit cloze exercises and opt-in schedules.
cloze-title = Cloze practice
cloze-preview = Preview cloze
cloze-create = Create exercise
cloze-close = Close cloze practice
cloze-scheduled = Scheduled practice
cloze-finite = Finite practice · schedules unchanged
cloze-correct = Correct
cloze-incorrect = Incorrect
cloze-answer = Your answer
cloze-submit = Check answer
cloze-next = Next exercise
cloze-skip = Skip exercise
cloze-complete = Round complete
cloze-skipped = Skipped
cloze-undo = Undo previous exercise
cloze-cancel = Return to exercises
cloze-instructions = Create exercises from the phrase notebook. Practice uses up to the first 100 shown exercises; filter to narrow the selection. Enrolling a schedule is a separate explicit action.
cloze-rules = Answers use NFC and trim outer whitespace. Case, punctuation, kana and readings remain distinct. Choices require a distinct same-language answer.
cloze-start-typed = Practice shown: typed
cloze-start-choice = Practice shown: choices
cloze-start-due = Review due exercises
cloze-enrol = Enrol in scheduled review
cloze-delete = Delete exercise and schedule
cloze-error = The operation was refused: duplicate/invalid exercise, notebook limit or outdated schedule. Refresh and retry.
cloze-unavailable = No eligible exercises, context is missing, or distinct same-language choices are unavailable.
cloze-start-due-choice = Review due: choices

# SEN-001…SEN-003: exact local sentence examples.
bank-title = Sentence bank
bank-close = Close sentence bank
bank-instructions = Index your own current book or complete primary text track, or import an owned JSON pack. Search exact dictionary expression and reading; cached examples remain available offline.
bank-index-book = Index current book
bank-index-track = Index primary subtitles
bank-import = Import owned sentences
bank-indexing = Preparing / committing sentences…
bank-cancel = Cancel indexing
bank-expression = Expression
bank-reading = Reading
bank-search = Find exact examples
bank-snapshot = Saved examples · sources verified when opened
bank-export = Export shown examples
bank-sources = Indexed sources
bank-delete = Delete source snapshot
bank-error = Cannot index this source: check dictionaries, language, format and limits. No partial batch was saved.
bank-cancelled = Sentence indexing cancelled.
bank-source-missing = The original source is unavailable; the saved example is retained.
bank-source-changed = The original source text changed. Its saved location was not opened.
bank-filter = Owned sentence pack JSON
bank-examples = Examples across sources

# BMG-001…BMG-004: validated batch exporter/recovery.
batch-invalid = This batch is invalid or exceeds its limits.
batch-schema-needed = For an offline batch, use Lapis or define explicit field mappings for this note type.
batch-identity-field = Batch duplicate checks require a nonempty first field built only from the word or reading. Use the single-card composer for other mappings.
batch-source-changed = A captured source is missing or changed. Capture it and preview again.
batch-stale-preview = Settings, dictionaries, note fields or a captured source changed. Preview the batch again.
batch-reconcile-ambiguous = The operation could not be identified uniquely in Anki. No card was resent.
batch-unknown = The note may already exist. Resolve its exact operation identity before sending it again.
batch-title = Batch cards
batch-close = Close batch page
batch-new = New batch
batch-stop = Stop after current card
batch-instructions = Add selected primary vocabulary, a lookup or a saved example. Choose contexts and media, inspect text previews, then start explicitly. Unknown outcomes require exact-operation reconciliation.
batch-details = Inspect preview
batch-retry = Retry certain failure
batch-context = Original context
batch-audio = Sentence audio
batch-image = Picture
batch-media-planned = Text fields are rendered below. Chosen media are planned and will be extracted only after Start.
batch-preview = Prepare text previews
batch-start = Start reviewed batch
batch-continue = Continue remaining cards
batch-history = Batch history
batch-reconcile = Check exact operation in Anki
batch-delete-journal = Delete resolved journal
batch-selected = Add selected words to batch
batch-add-lookup = Add this word to batch
batch-add-context = Use this context in batch
batch-new-required = This batch is busy or has already started. Finish it or create a new batch before editing.
batch-journal-error = Cannot commit the batch journal: check capacity, duplicate/unresolved operations or writable-library availability. No new export was authorized.
batch-planned = Not sent
batch-sending = Sending
batch-created = Created
batch-kept = Kept for later
batch-duplicate = Duplicate skipped
batch-unresolved = Outcome unresolved
batch-failed = Failed before commit
batch-cancelled = Cancelled

# M108 — Named profiles and explicit composer controls
mining-profiles = Mining profiles
mining-profiles-hint = Profiles contain destination, deck, note type, tags and templates. Save settings to retain edits.
mining-profile-name = Profile name
mining-profile-save = Save new profile
mining-profile-apply = Apply profile: { $name }
mining-profile-delete = Delete profile: { $name }
mining-profile-invalid = The profile is invalid, already exists or exceeds the limit of 16 profiles.
composer-fields = Override and pin fields
composer-fields-hint = Enable a field to replace its template with literal text. Pins last for this session; quick and batch mining ignore them.
composer-field-value = Literal text: { $name }
composer-pin = Pin field: { $name }
composer-senses = Choose dictionary senses
composer-profile-hint = Applying a profile closes this draft and clears all pinned fields. Open a new composer afterwards.
composer-fields-invalid = A field is missing, empty or exceeds the composer limits. Review the note type and overrides.
composer-senses-stale = Select at least one unchanged dictionary sense. Reopen the composer after dictionary changes.
composer-source-stale = The original source or lookup has changed. Close this draft and open a new composer.

# M109 — Guided lookup and held secondary peek
settings-pause-lookup = Look up when paused
settings-pause-off = Off
settings-pause-unknown = First unknown word
settings-pause-kanji = First kanji
settings-pause-hint = Uses the first active primary text cue. Unknown words use installed dictionaries and your word statuses; kanji is a separate rule.
action-lookup-first-kanji = Look up first kanji
action-peek-translation = Hold to reveal secondary translation

# M110 — Additional local documents
error-book-document = This document is invalid, unsupported or exceeds its structural limits.
error-book-pdf-helper = PDF text extraction needs Poppler pdftotext. Select its executable in Advanced settings or install it through Setup where supported.
error-book-document-tool = Document extraction failed: { $reason }
settings-pdftotext = Poppler pdftotext executable or folder
setup-tool-system-package = System package (administrator authentication)
setup-tool-system-package-hint = Poppler uses your Linux package manager and its repository/network settings. Install may request administrator authentication. Stop prevents later jobs while the OS completes its current transaction. Installation is unavailable with a custom app proxy or inside a sandbox; installed tools can still be reused.
setup-tool-system-proxy = Install Poppler with your system package manager or choose an existing executable. System package installation cannot bypass the app proxy setting.
reader-tools-title = Annotations and search
reader-tools-close = Close
annotations-title = Annotations
annotations-error = The annotation could not be saved: it is invalid, a duplicate or over the limits.
annotations-no-book = Open a text book to annotate it.
annotations-export = Export shown (TSV)
annotations-search = Filter annotations
annotations-this-book = Only this book
annotations-chapter = chapter
annotations-stale = The text changed: this place is not shown
annotations-go = Open in the book
annotations-cover = Covers:
annotations-cover-word = Word
annotations-cover-sentence = Sentence
annotations-cover-paragraph = Paragraph
annotations-quote = Quoted text
annotations-name = Name
annotations-note = Note
annotations-invalid = A bookmark needs a name; names have no line breaks; quote, name and note must stay within their limits.
annotation-kind-bookmark = Bookmark
annotation-kind-highlight = Highlight
annotation-kind-note = Note
annotation-new-bookmark = Add bookmark
annotation-new-highlight = Highlight
annotation-new-note = Add note
search-title = Search books
search-instructions = Search the text of every added book for literal text (case and Unicode composition ignored). Manga are not searched.
search-query = Text to find
search-run = Search
search-cancel = Stop
search-invalid = Type 1–256 bytes of text without control characters.
search-failed = The search failed or was stopped.
search-summary = { $hits } results in { $books } books
search-truncated = More results were left out: refine the text.
search-unreadable = Not searched (missing or changed): { $books }
books-mode = Reading mode
books-mode-scroll = Scroll
books-mode-pages = Pages
books-mode-sentence = Sentence
books-page-of = Page { $page } of { $pages }
books-sentence-of = Sentence { $sentence } of { $sentences } · paragraph { $paragraph }
books-previous-sentence = Previous sentence
books-next-sentence = Next sentence
podcasts-title = Podcasts
podcasts-close = Close
podcasts-instructions = Add a podcast by its RSS feed address (HTTPS). Nothing is fetched or downloaded unless you ask; downloaded episodes play offline with their transcript or your own timed text.
podcasts-url = Feed address
podcasts-add = Add or refresh
podcasts-fetching = Reading the feed…
podcasts-stop = Stop
podcasts-downloading = Downloading: { $done } of { $total } MiB
podcasts-empty = No podcasts yet.
podcasts-refresh = Refresh
podcasts-feed-page = Web page
podcasts-remove = Remove with downloads
podcasts-unlisted = (no longer in the feed)
podcasts-play = Play
podcasts-delete = Delete download
podcasts-import = Use timed text file…
podcasts-has-text = With timed text
podcasts-no-text = No timed text
podcasts-resume = Resume download
podcasts-download = Download
podcasts-episode-page = Episode page
podcasts-error = Podcasts: { $reason }
podcasts-bad-url = Enter an HTTPS feed address.
podcasts-transcript-unsupported = Downloaded. Its transcript type is not supported ({ $kind }); you can use your own timed text file.
podcasts-transcript-saved = Downloaded with its transcript.
podcasts-transcript-none = Downloaded. The feed offers no transcript; you can use your own timed text file.
podcasts-cancelled = stopped; Resume continues from where it stopped
podcasts-download-failed = The download did not finish: { $reason }
podcasts-missing-file = The downloaded file is missing: download it again.
shortcut-map-export = Export shortcuts…
shortcut-map-import = Import shortcuts…
shortcut-map-filter = Nikomiru shortcut maps
shortcut-map-preview = Imported shortcuts: check them, then Apply
shortcut-map-no-changes = The map changes nothing.
shortcut-map-change = { $action }: { $before } → { $after }
shortcut-map-unknown = Ignored, unknown here: { $actions }
shortcut-map-invalid-key = { $action }: “{ $key }” is not a key
shortcut-map-apply = Apply
shortcut-map-cancel = Cancel
shortcut-map-failed = The shortcut map was not read: { $reason }
shortcut-map-invalid = it is not a Nikomiru shortcut map.
shortcut-map-newer = it was written by a newer Nikomiru.
shortcut-map-too-large = it is over the limits (64 KiB, 512 actions, 8 keys each).
settings-study = Study language
settings-study-language = Language studied
settings-study-segmentation = Words
settings-study-segmentation-dictionary = Longest dictionary match
settings-study-segmentation-words = Whole words between spaces
settings-study-readings = Readings
settings-study-readings-on = Show readings over words
settings-study-dictionaries-auto = Dictionaries: automatic (those of this language and those that declare none)
settings-study-dictionaries-hint = Uncheck to choose the dictionaries of this language yourself. Word statuses, phrases, exercises and review cards are kept separately for each language.
servers-kind = Server:
servers-kind-jellyfin = Jellyfin
servers-kind-emby = Emby
servers-kind-audiobookshelf = Audiobookshelf
servers-kind-kavita = Kavita
settings-palette = Palette
settings-palette-default = Default
settings-palette-oled = OLED black
settings-palette-high-contrast = High contrast
settings-shaders = Video shaders
settings-shaders-preset = Shader preset
settings-shaders-off = Off
settings-shaders-fast = Anime4K fast
settings-shaders-quality = Anime4K quality
settings-shaders-hint = Anime4K (MIT license, by bloc97) sharpens and upscales anime with your GPU. Download its shaders (0.8 MB) to use a preset; nothing is downloaded otherwise. Quality needs a stronger GPU.
settings-shaders-download = Download Anime4K shaders
settings-shaders-remove = Remove Anime4K shaders
settings-shaders-overridden = Your own mpv options set shaders: they are used and the presets are off.
settings-shaders-installed = Anime4K shaders installed.
settings-shaders-removed = Anime4K shaders removed.
settings-shaders-failed = The Anime4K shaders could not be installed or removed: { $reason }
settings-shaders-refused = The video cannot use these shaders ({ $reason }); the preset was turned off.
updates-title = Updates
updates-channel = Release channel
updates-channel-stable = Stable
updates-channel-beta = Beta
updates-check = Check for updates
updates-unconfigured = This build has no signing key: updates are not published for it. Get new versions from the release page or your package manager.
updates-up-to-date = Nikomiru is up to date.
updates-available = Version { $version } is available ({ $date }).
updates-notes = What is new
updates-download = Download ({ $size } MB)
updates-downloading = Downloading: { $done } of { $total } MB
updates-install = Install
updates-installed = Version { $version } is installed: it starts the next time you open Nikomiru.
updates-flatpak = Update with Flatpak (your software center or `flatpak update`).
updates-package = Update with your system's package manager.
updates-read-only = This install's folder cannot be written: get the new version from the release page.
updates-not-portable = Only a portable install can be updated by Nikomiru.
updates-no-artifact = The release has no download for this system.
updates-failed = The update failed: { $reason }

## Line tools (M121…M125)
line-tools = Line tools
line-none = No line: play to a subtitle, or read text from the picture.
line-translate = Translate
line-explain = Explain
line-shadow = Shadow
line-shadow-stop = Stop recording
line-read = Read from the picture
line-read-hint = Drag over the text in the picture to read it. Esc gives up.
line-read-cancel = Cancel
line-read-busy = Reading the text of the picture…
line-busy = Waiting for the answer…
line-translation = Translation (DeepL)
line-explanation = Explanation (Claude)
line-shadow-recording = Recording: say the line now.
line-shadow-result = Shadowing
line-shadow-score = Match with the line: { $score }%
line-shadow-said = Heard: { $said }
line-shadow-unscored = Recorded. Install whisper.cpp and its model in the setup assistant to have it checked.
line-shadow-play = Play my recording
line-no-deepl-key = Add a DeepL API key in Settings → Services to translate lines.
line-no-claude-key = Add an Anthropic API key in Settings → Services to have lines explained.
line-read-no-model = Install the OCR model in the setup assistant to read text from the picture.
line-read-failed = The text could not be read: { $reason }
line-read-empty = No text was found there.
speech-generate = Generate from the audio (Whisper)
speech-cancel = Stop
speech-started = Reading the speech with whisper.cpp: this can take a while.
speech-done = The subtitles read from the speech are ready.
speech-progress = Reading the speech: { $percent }%
speech-preparing = Preparing the audio…
speech-no-whisper = whisper.cpp was not found. Install it in the setup assistant, or set its path in Settings → Advanced.
speech-no-model = The speech model is missing. Install it in the setup assistant, or choose a model file in Settings → Advanced.
speech-nothing = No speech was heard in the audio.
speech-failed = The speech could not be read.
shadow-no-microphone = Choose a microphone in Settings → Advanced, as an ffmpeg input such as pulse:default.
shadow-stopped = Recording stopped.
shadow-failed = The microphone could not be recorded
setup-tool-speech-model = Speech model (Whisper large-v3-turbo)
action-translate-line = Translate the line
action-explain-line = Explain the line
action-shadow-line = Shadow the line
action-read-frame = Read text from the picture
services-assist = Translations and explanations
services-assist-hint = Asked for one line at a time from the line tools, never by themselves. The line goes to DeepL to be translated, and with the lines around it to Anthropic's Claude to be explained, with your own keys and under their terms.
online-deepl-key = DeepL API key
online-claude-key = Anthropic API key
online-claude-model = Claude model
settings-speech = Speech
settings-whisper = whisper.cpp (whisper-cli)
settings-whisper-hint = Empty: the one the setup assistant installed, then PATH
settings-speech-model = Speech model
settings-speech-model-hint = Empty: the one the setup assistant installed
settings-speech-language = Spoken language
settings-speech-threads = Threads (0: half the processor)
settings-microphone = Microphone
settings-speech-hint = The speech is read on this computer: nothing is sent. The microphone is an ffmpeg input, written format:device.

## Main page shelves (VID-001, VID-002)
tab-collection = Collection
tab-videos = Videos
tab-books = Books
tab-manga = Manga
tab-web = Websites
library-tools = Tools
library-books-page = All books and documents
videos-open-file = Open a video file…
videos-links = Saved links
videos-link-url = Address
videos-link-title = Name
videos-link-keep = Save link
videos-links-none = No saved links yet. Save a video page's address to watch it later.
videos-link-remove = Forget the link { $title }
videos-play = Play
videos-history = Watched recently
videos-history-none = Videos you open on their own (files, web videos, media servers) appear here.
videos-watched = Watched
videos-forget = Remove { $title } from the history
manga-add = Add a manga…
manga-none = No manga yet. Add a CBZ, a Mokuro volume or a folder of pages.
web-none = No web pages yet. Type a page's address above to read it.
books-open = Read
books-continue = Continue ({ $percent } %)
address-hint = https://

## The app's own file chooser (APP-003, Android)
chooser-up = Parent folder
chooser-refresh = Refresh
chooser-unreadable = This folder cannot be read: { $error }
chooser-empty = Nothing here
chooser-cancel = Cancel
chooser-use-folder = Use this folder
chooser-filter = Show
chooser-save = Save

## The edits over the on-screen keyboard (PORT-006, Android)
shadow-ask-android = Android asks whether Nikomiru may use the microphone: allow it, then record again.
edit-paste = Paste
edit-copy = Copy
edit-cut = Cut
edit-all = Select all
setup-ankidroid-steps = Install AnkiDroid, open it once, then press Try again and allow Nikomiru to use its collection.
setup-tools-hint-android = These tools come with the app: nothing to install. The models below are downloaded on request.
default-player = Default video player
default-player-set = Make Nikomiru the default player
default-player-hint = Videos opened from the file manager then play in Nikomiru.
default-player-done = Nikomiru is now the default video player.
default-player-settings = The system's settings are open: choose Nikomiru for videos there.
default-player-by-hand = Choose Nikomiru for videos in your desktop's settings, under default applications.
default-player-next-video = Open a video from your files, choose Nikomiru and then Always.
default-player-failed = Nikomiru could not become the default player: { $reason }
stats-lookups = Words you look up
stats-lookups-hint = The words whose meaning you opened most often: good ones to study. The same word within 30 seconds counts once.
stats-lookups-all = All
stats-lookups-more = Show up to 100
stats-lookups-practice = Practise these words
stats-lookups-count = { $count ->
    [one] { $count } time
   *[other] { $count } times
}
stats-lookups-forget = Forget
stats-lookups-lately = Last { $n } days
listen-title = Listening line by line
listen-now = Listen
listen-again-left = Once more, then { $n } more
listen-again-last = Once more
listen-ended = The line has ended
listen-going-on = Going on in { $n } s
listen-write = Write what you heard
listen-write-hint = In kanji or kana, then Enter
listen-compared = Compared with the line
listen-check = Check
listen-show-line = Show the line
listen-reveal = Show the text
listen-again = Again
listen-go-on = Go on
listen-choices = Options
listen-stop = Stop
listen-stop-hint = No more pauses at the end of each line (Shift+P)
listen-first = Hide the text the first time
listen-dictation = Dictation: write each line before seeing it
listen-dictation-hint = The text stays hidden until you write what you heard. Kanji and kana count the same; punctuation and spaces do not count.
listen-repeats = Play each line again
listen-wait = Then go on by itself
listen-wait-never = Never
listen-seconds = { $n } s
listen-score = { $score }% right
listen-wrote = You wrote: { $text }
listen-dictated = { $lines ->
    [one] { $lines } line written · { $score }% right on average
   *[other] { $lines } lines written · { $score }% right on average
}
stats-goal = Daily goal
stats-goal-minutes-set = Minutes a day (0 = none)
stats-goal-characters-set = Characters a day (0 = none)
stats-goal-minutes = Today: { $now } of { $goal } minutes
stats-goal-characters = Today: { $now } of { $goal } characters
stats-streak = { $days ->
    [one] { $days } day in a row · longest: { $longest }
   *[other] { $days } days in a row · longest: { $longest }
}
stats-streak-done = Today's goal is reached.
stats-streak-open = Today is still open: the days before stay until it ends.
stats-streak-no-goal = Without a goal, a day counts from one minute of study.
listen-again-hint = Ctrl+R while you write
