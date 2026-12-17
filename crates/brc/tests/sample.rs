//! Checks against a real recording named by `LIBBRC_SAMPLE`.
//!
//! Recordings hold private data (adapter addresses, GPS tracks), so none is
//! part of the repository. Without the variable these tests do nothing.

use brc::{End, Reader, parse};

fn sample() -> Option<Vec<u8>> {
    let Some(path) = std::env::var_os("LIBBRC_SAMPLE") else {
        eprintln!("LIBBRC_SAMPLE is not set; skipped");
        return None;
    };
    Some(std::fs::read(path).expect("cannot read LIBBRC_SAMPLE"))
}

#[test]
fn parses_the_sample_completely() {
    let Some(data) = sample() else { return };
    let recording = parse(&data).unwrap();
    assert_eq!(recording.end(), &End::Complete);

    let defined = recording.channels().iter().filter(|c| c.def.is_some()).count();
    let values: usize = recording.channels().iter().map(|c| c.value.len()).sum();
    let gps = recording.gps().map_or(0, |gps| gps.t.len());
    eprintln!(
        "channels {} (defined {defined}), values {values}, gps {gps}, dtcs {}, diagnostics {:?}",
        recording.channels().len(),
        recording.dtcs().len(),
        recording.diagnostics(),
    );
    for channel in recording.channels() {
        assert_eq!(channel.t.len(), channel.value.len());
    }
}

#[test]
fn truncating_the_sample_keeps_the_complete_records() {
    let Some(data) = sample() else { return };
    let (_, mut reader) = Reader::new(&data).unwrap();
    let records: Vec<_> =
        reader.by_ref().map(|r| (r.offset, r.offset + u64::from(r.len))).collect();
    assert_eq!(reader.end(), Some(&End::Complete));
    // A recording without records has nothing to cut around; the header
    // tests cover truncated headers.
    let Some(&(header_len, _)) = records.first() else { return };
    let ends: Vec<u64> = records.iter().map(|&(_, end)| end).collect();

    // Every byte would take hours in a debug build; cut around evenly
    // spaced record boundaries instead.
    const SAMPLES: usize = 64;
    for i in 0..SAMPLES {
        let boundary = ends[i * (ends.len() - 1) / (SAMPLES - 1)];
        for cut in [boundary - 1, boundary, boundary + 1] {
            let cut = cut.min(data.len() as u64);
            let (_, mut reader) = Reader::new(&data[..cut as usize]).unwrap();
            let count = reader.by_ref().count();
            let complete = ends.partition_point(|&end| end <= cut);
            assert_eq!(count, complete, "cut {cut}");
            let last = if complete == 0 { header_len } else { ends[complete - 1] };
            let expected =
                if last == cut { End::Complete } else { End::Truncated { offset: last } };
            assert_eq!(reader.end(), Some(&expected), "cut {cut}");
        }
    }
}
