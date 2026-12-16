// The readers plugged into this device, for every reader tile (prototype: tile, RD).

use crate::test_data::{ENTRY_READER, FINISH_READERS, FREE_READER, Generated};
use crate::visits::{self, Course, Phase, Visit};
use crate::{App, ReaderInfo, ReaderMode, Readers, ReadingState, model};
use slint::{ComponentHandle, Model};

pub fn info(data: &Generated, index: usize) -> ReaderInfo {
    let reader = &data.readers[index];
    let plugged = ReaderInfo {
        index: index as i32,
        name: reader.name.as_str().into(),
        serial: format!("n°\u{a0}{}", reader.serial).into(),   // « n° » never alone at a line end
        pinned: reader.pinned,
        mode: if reader.unplugged { ReaderMode::Unplugged } else { ReaderMode::Ready },
        ..Default::default()
    };
    match data.visits[index].as_ref().filter(|_| !reader.unplugged) {
        Some(visit) => with_visit(plugged, visit),
        None => plugged,
    }
}

// The card on the reader, or the last one while the tile fades it out.
fn with_visit(reader: ReaderInfo, visit: &Visit) -> ReaderInfo {
    let read = |mode| ReaderInfo {
        mode,
        state: if visit.report.unknown { ReadingState::Unknown } else { ReadingState::Read },
        code: visit.report.code.as_str().into(),
        identity: visit.report.identity.as_str().into(),
        verdict: visit.report.verdict.as_str().into(),
        ..reader.clone()
    };
    let station = visit.object.is_station();
    let missed = |mode, progress, (card, its_station): (&str, &str)| ReaderInfo {
        mode,
        progress,
        state: ReadingState::Missed,
        code: if station { "Boîtier pas lu" } else { "Puce pas lue" }.into(),
        verdict: if station { its_station } else { card }.into(),
        ..reader.clone()
    };
    match visit.phase() {
        Phase::Reading(blocks) => ReaderInfo { mode: ReaderMode::Reading, progress: visits::progress(blocks), ..reader },
        Phase::Insists(blocks) => missed(ReaderMode::Reading, visits::progress(blocks), ("Retirez-la, puis reposez-la", "Retirez-le, puis reposez-le")),
        Phase::Read => read(ReaderMode::Read),
        Phase::Left => read(ReaderMode::Ready),
        Phase::LeftUnread if visit.course == Course::NeverRead => {
            missed(ReaderMode::Ready, 0.0, ("Le lecteur n'a pas réussi à la lire", "Le lecteur n'a pas réussi à le lire"))
        }
        Phase::LeftUnread => missed(ReaderMode::Ready, 0.0, ("Retirée trop tôt", "Retiré trop tôt")),
        Phase::Over => reader,
    }
}

pub fn show(window: &App, data: Option<&Generated>) {
    let readers = window.global::<Readers>();
    let Some(data) = data else {
        readers.set_finish(model(Vec::new()));
        readers.set_entry(ReaderInfo::default());
        readers.set_free(ReaderInfo::default());
        return;
    };
    // The rows change in place: a new model would draw new tiles, and cut the bar in its course.
    let finish = readers.get_finish();
    if finish.row_count() == FINISH_READERS {
        for i in 0..FINISH_READERS {
            finish.set_row_data(i, info(data, i));
        }
    } else {
        readers.set_finish(model((0..FINISH_READERS).map(|i| info(data, i)).collect()));
    }
    readers.set_entry(info(data, ENTRY_READER));
    readers.set_free(info(data, FREE_READER));
}
