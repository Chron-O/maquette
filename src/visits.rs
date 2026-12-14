// What happens on a reader, played by the test data generator: a card is put on it, read block by
// block, then taken off (Robin, 13/12; VIEW-012 R10). The real app follows the real blocks.

use std::time::Duration;

// How long a step of the generator lasts.
pub const STEP: Duration = Duration::from_millis(100);
// A card has this many blocks here, half a second each (VIEW-012 OQ-6).
const BLOCKS: u32 = 4;
const BLOCK: Duration = Duration::from_millis(500);
// Once read, the card stays this long on the reader.
const STAYS: Duration = Duration::from_millis(2500);
// Taken off too early: after two blocks, in the middle of the third.
const TAKEN_OFF: Duration = Duration::from_millis(1250);
// Not read after this long: the bar turns amber. Made up, to be measured on real readers.
const INSISTS: Duration = Duration::from_millis(4500);
const GIVES_UP: Duration = Duration::from_millis(9000);
// The last card is forgotten a little after the tile has faded it out (Theme.reader-hold).
const FORGOTTEN: Duration = Duration::from_millis(3000);

// How it goes.
#[derive(Clone, Copy, PartialEq)]
pub enum Course {
    Read,
    TakenOffEarly,
    NeverRead,
}

// What is put on the reader, to know what to do once it is read.
#[derive(Clone, Copy, PartialEq)]
pub enum Object {
    RunnerCard,      // at the finish
    LoanCard,        // a card of the club
    UnknownCard,     // in none of the club's parks
    EventStation,
    ClubStation,
}

impl Object {
    pub fn is_station(self) -> bool {
        matches!(self, Object::EventStation | Object::ClubStation)
    }
}

// What the reader says of the card once it is read.
#[derive(Clone, Default)]
pub struct Report {
    pub unknown: bool,
    pub code: String,
    pub identity: String,
    pub verdict: String,
}

// Where the visit is now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Reading(u32),   // blocks read
    Insists(u32),   // the same, tried for long
    Read,
    Left,
    LeftUnread,
    Over,
}

pub struct Visit {
    pub object: Object,
    pub course: Course,
    pub report: Report,
    elapsed: Duration,
}

impl Visit {
    pub fn new(object: Object, course: Course) -> Self {
        Visit { object, course, report: Report::default(), elapsed: Duration::ZERO }
    }

    pub fn phase(&self) -> Phase {
        let blocks = (self.elapsed.as_millis() / BLOCK.as_millis()) as u32;
        let gone = |left: Duration, phase: Phase| if self.elapsed < left + FORGOTTEN { phase } else { Phase::Over };
        match self.course {
            Course::Read if blocks < BLOCKS => Phase::Reading(blocks),
            Course::Read if self.elapsed < BLOCK * BLOCKS + STAYS => Phase::Read,
            Course::Read => gone(BLOCK * BLOCKS + STAYS, Phase::Left),
            Course::TakenOffEarly if self.elapsed < TAKEN_OFF => Phase::Reading(blocks),
            Course::TakenOffEarly => gone(TAKEN_OFF, Phase::LeftUnread),
            // Each new try starts again from the first block.
            Course::NeverRead if self.elapsed < INSISTS => Phase::Reading(blocks % BLOCKS),
            Course::NeverRead if self.elapsed < GIVES_UP => Phase::Insists(blocks % BLOCKS),
            Course::NeverRead => gone(GIVES_UP, Phase::LeftUnread),
        }
    }

    // One step later. Says whether something changed.
    pub fn advance(&mut self) -> bool {
        let before = self.phase();
        self.elapsed += STEP;
        self.phase() != before
    }
}

pub fn progress(blocks: u32) -> f32 {
    blocks as f32 / BLOCKS as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every phase of a visit, in order, each once.
    fn phases(course: Course) -> Vec<Phase> {
        let mut visit = Visit::new(Object::RunnerCard, course);
        let mut phases = vec![visit.phase()];
        while visit.phase() != Phase::Over {
            if visit.advance() {
                phases.push(visit.phase());
            }
        }
        phases
    }

    #[test]
    fn a_card_is_read_block_by_block_then_leaves() {
        use Phase::*;
        assert_eq!(phases(Course::Read), [Reading(0), Reading(1), Reading(2), Reading(3), Read, Left, Over]);
    }

    #[test]
    fn a_card_taken_off_early_is_not_read() {
        use Phase::*;
        assert_eq!(phases(Course::TakenOffEarly), [Reading(0), Reading(1), Reading(2), LeftUnread, Over]);
    }

    #[test]
    fn a_card_never_read_is_tried_again_then_insists() {
        let phases = phases(Course::NeverRead);
        assert_eq!(phases[3..5], [Phase::Reading(3), Phase::Reading(0)]);
        assert!(phases.iter().any(|p| matches!(p, Phase::Insists(_))));
        assert!(!phases.contains(&Phase::Read));
    }
}
