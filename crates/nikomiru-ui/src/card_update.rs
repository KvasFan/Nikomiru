// SPDX-License-Identifier: GPL-3.0-only

//! Some fields of a card already in Anki made again from the line playing
//! (ANK-056): its sentence audio, its picture, its sentence. The note is
//! shown before anything is written, only the fields ticked change, and the
//! change can be undone.

use crate::mining::{MineRequest, PendingFrame};

/// What a field holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The sentence audio.
    Audio,
    /// The picture.
    Picture,
    /// The sentence.
    Sentence,
}

impl Part {
    /// All of them, in the order shown.
    pub const ALL: [Part; 3] = [Part::Audio, Part::Picture, Part::Sentence];

    /// The part of a field with this template; a template with something
    /// else in it is none: its field cannot be made again alone.
    pub fn of_template(template: &str) -> Option<Self> {
        match template.trim() {
            "{sentence-audio}" => Some(Self::Audio),
            "{card-image}" => Some(Self::Picture),
            "{sentence}" | "{cue-sentence}" => Some(Self::Sentence),
            _ => None,
        }
    }

    /// The id of its name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Audio => "card-part-audio",
            Self::Picture => "card-part-picture",
            Self::Sentence => "card-part-sentence",
        }
    }
}

/// The note to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardTarget {
    /// The last card made.
    Last(u64),
    /// The one selected in Anki's browser.
    Selected,
}

/// A field of the note that can be made again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardField {
    /// What it holds.
    pub part: Part,
    /// Its name.
    pub name: String,
    /// What is in it now.
    pub value: String,
}

/// The note found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardFound {
    /// Anki's note id.
    pub note_id: u64,
    /// Its note type.
    pub model: String,
    /// Its first field, as text: what it is the card of.
    pub word: String,
    /// It works like Lapis, whose scripts read some fields (ANK-013).
    pub lapis: bool,
    /// The fields that can be made again; never none.
    pub fields: Vec<CardField>,
}

/// The change asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardUpdate {
    /// The note, with the fields to change as they were shown.
    pub card: CardFound,
    /// The new value goes after the present one, rather than in its place.
    pub append: bool,
    /// Where the new values come from: the line, its clip and the picture.
    pub request: MineRequest,
}

/// A change made, to undo it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardChange {
    /// The note.
    pub note_id: u64,
    /// Its word.
    pub word: String,
    /// The fields changed: name, before, after.
    pub fields: Vec<(String, String, String)>,
    /// The media this change added to Anki.
    pub media: Vec<String>,
}

/// The dialog.
#[derive(Debug)]
pub struct CardDialog {
    /// The last card made, when there is one.
    pub last: Option<u64>,
    /// The note looked for.
    pub target: CardTarget,
    /// The note, once found.
    pub found: Option<CardFound>,
    /// Anki is being asked.
    pub busy: bool,
    /// What went wrong.
    pub error: Option<String>,
    /// The parts to change.
    pub parts: Vec<Part>,
    /// See [`CardUpdate::append`].
    pub append: bool,
    /// The lines the new values come from: the first and the last.
    pub cues: (usize, usize),
    /// The one it started from.
    pub reference: usize,
    /// A line before, or after, can be added.
    pub more: (bool, bool),
    /// Their text, clip and picture.
    pub request: MineRequest,
    /// The frame on screen when it opened.
    pub frame: Option<PendingFrame>,
    /// The last change, that can be undone.
    pub change: Option<CardChange>,
    /// It was just made, or undone.
    pub status: Option<String>,
    /// Counts the questions: an older answer is dropped.
    pub serial: u64,
    /// Playback goes on when it closes.
    pub resume: bool,
}

impl CardDialog {
    /// Whether `part` can be made from the line playing.
    pub fn can(&self, part: Part) -> bool {
        self.found
            .as_ref()
            .is_some_and(|f| f.fields.iter().any(|f| f.part == part))
            && match part {
                Part::Audio => self.request.clip.is_some() && self.request.audio_stream.is_some(),
                Part::Picture => self.request.frame != crate::mining::FrameChoice::None,
                Part::Sentence => !self.request.sentence.trim().is_empty(),
            }
    }

    /// The parts ticked that can be made.
    pub fn chosen(&self) -> Vec<Part> {
        Part::ALL
            .into_iter()
            .filter(|p| self.parts.contains(p) && self.can(*p))
            .collect()
    }
}

/// What the dialog asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardCommand {
    /// Open it for the line playing.
    Open,
    /// Look for another note, or the same again.
    Target(CardTarget),
    /// A part to change, or not.
    Part(Part, bool),
    /// After what is there, or in its place.
    Append(bool),
    /// The line before added (`true`), or taken away.
    Previous(bool),
    /// The line after added, or taken away.
    Next(bool),
    /// Write the change.
    Apply,
    /// Undo the last one.
    Undo,
    /// Close it.
    Close,
}

/// A job for the Anki worker.
#[derive(Debug)]
pub enum CardJob {
    /// Find the note.
    Find(CardTarget),
    /// Write the change.
    Update(Box<CardUpdate>, Option<PendingFrame>),
    /// Undo it.
    Undo(Box<CardChange>),
}

/// The worker's answer.
#[derive(Debug)]
pub enum CardReply {
    /// The note.
    Found(CardFound),
    /// The change made.
    Changed(CardChange),
    /// The change undone.
    Undone,
}

/// The callback of a job.
pub type CardDone = Box<dyn FnOnce(Result<CardReply, String>) + Send>;

#[cfg(test)]
mod tests {
    use super::*;

    // T-ANK-056
    #[test]
    fn only_a_field_that_holds_one_part_alone_is_made_again() {
        assert_eq!(Part::of_template("{sentence-audio}"), Some(Part::Audio));
        assert_eq!(Part::of_template(" {card-image} "), Some(Part::Picture));
        assert_eq!(Part::of_template("{cue-sentence}"), Some(Part::Sentence));
        assert_eq!(Part::of_template("{sentence}"), Some(Part::Sentence));
        for template in ["", "{expression}", "{sentence}{card-image}", "x{sentence}"] {
            assert_eq!(Part::of_template(template), None, "{template}");
        }
    }
}
