use crate::texts::trf;

use super::{Files, Packed, Publish, feature_id, reactions};
use crate::mask::Mask;
use crate::record::Recording;

pub(super) fn private(
    files: &Files,
    packed: &Packed,
    recording: &Recording,
    mask: &Mask,
    options: &Publish,
) -> Result<(), String> {
    let name = &recording.product_name;
    let refuse = |file: &str, word: &str| {
        // i18n: {0} is a device, {1} a file, {2} a private word such as the person's user name
        trf(
            "{0}: {1} still holds “{2}”, so no copy was made. Leave out this device or the bytes nobody can explain.",
            &[name, &file, &word],
        )
    };
    let left = |report: &[u8]| options.words.stops(report).or_else(|| mask.left_in(report));
    for (file, data) in files {
        let found = if file == "status.jsonl" {
            packed.lines.iter().find_map(|(_, _, report)| left(report))
        } else if file == reactions::FILE {
            let mut reports = packed.reactions.iter().flat_map(reactions::reports);
            reports.find_map(left)
        } else if feature_id(file).is_some() {
            left(data)
        } else if file.ends_with(".bin") {
            options
                .words
                .stops_factory_text(data)
                .or_else(|| mask.left_in(data))
        } else {
            mask.left_in(data)
        };
        if let Some(word) = found {
            return Err(refuse(file, &word));
        }
    }
    options
        .words
        .stops(recording.software.as_bytes())
        .map_or(Ok(()), |word| Err(refuse("device.json", &word)))
}
