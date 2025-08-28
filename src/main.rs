use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use clap::builder::{PathBufValueParser, RangedU64ValueParser};
use clap::{Arg, Command};

fn main() {
    let matches = Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .arg(Arg::new("file")
            .help("Input file to scan")
            .value_parser(PathBufValueParser::default())
        )
        .arg(Arg::new("blocksize")
            .help("Chunk size in KiB in which to read and check data")
            .short('b')
            .long("blocksize")
            .default_value("8")
            .value_parser(RangedU64ValueParser::<u32>::default())
        )
        .arg(Arg::new("skip")
            .help("Number of bytes to skip initially")
            .short('s')
            .long("skip")
            .value_parser(RangedU64ValueParser::<usize>::default())
        )
        .get_matches();

    let path = matches.get_one::<PathBuf>("file").expect("Input file is required");
    let buf_size = (matches.get_one::<u32>("blocksize").unwrap() * 1024u32) as usize;
    let skip = matches.get_one::<usize>("skip");
    println!("Reading {} in {buf_size} byte chunks", path.to_str().unwrap());

    let mut f = File::open(path).expect("failed to open file");
    let mut buf = vec![0u8; buf_size];
    let _ = f.read(&mut buf); // initial read to prime the underlying device (e.g. have an HDD spin up)

    let skipped = match skip {
        None => {0usize}
        Some(x) => {*x}
    };
    f.seek(SeekFrom::Start(skipped as u64)).expect("seek failed");
    println!("Starting as position {skipped}");

    let start_time = SystemTime::now();
    let mut last_progress = start_time;
    let mut position = 0;
    loop {
        let read_bytes = f.read(&mut buf);
        if read_bytes.is_err() {
            // file probably ended
            println!("Failed to read {buf_size} bytes at position {position}: {}", read_bytes.unwrap_err());
            break;
        }
        position += read_bytes.unwrap();

        let found_index = buf.iter().find(|&b| *b != 0);
        if let Some(index) = found_index {
            // found some data, print index and what it is
            let index = usize::from(*index);
            println!("Found data at position {}: {:#?}", position + index, &buf[index..]);
        }

        if last_progress.elapsed().unwrap_or(Duration::new(0, 0)).as_secs() >= 3 {
            // print status
            let mib = position / 1024 / 1024;
            let gib = mib / 1024;
            let duration = start_time.elapsed().unwrap();
            let seconds = duration.as_secs() % 60;
            let minutes = (duration.as_secs() / 60) % 60;
            let hours = (duration.as_secs() / 60) / 60;
            let mib_per_second = (mib as u64) / duration.as_secs();
            let absolute_pos = position + skipped;
            eprintln!("{mib} MiB / {gib} GiB scanned in {hours:02}:{minutes:02}:{seconds:02} ({mib_per_second} MiB/s) @ {absolute_pos}");
            last_progress = SystemTime::now();
        }
    }

}
