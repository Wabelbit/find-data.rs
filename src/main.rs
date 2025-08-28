use std::fs::File;
use std::io::Read;
use std::time::{Duration, SystemTime};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let path = &args[1];
    let buf_size = args[2].parse::<usize>().unwrap() * 1024;
    println!("Reading {path} in {buf_size} byte chunks");

    let mut f = File::open(path).expect("failed to open file");
    let mut buf = vec![0u8; buf_size];

    let start = SystemTime::now();
    let mut last_progress = start;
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
        if found_index.is_some() {
            // found some data, print index and what it is
            let index = usize::from(*found_index.unwrap());
            println!("Found data at position {}: {:#?}", position + index, &buf[index..]);
        }

        if last_progress.elapsed().unwrap_or(Duration::new(0, 0)).as_secs() >= 3 {
            // print status
            let mib = position / 1024 / 1024;
            let duration = start.elapsed().unwrap();
            let seconds = duration.as_secs() % 60;
            let minutes = (duration.as_secs() / 60) % 60;
            let hours = (duration.as_secs() / 60) / 60;
            eprintln!("{position} bytes scanned ({} MiB / {} GiB) in {hours:02}:{minutes:02}:{seconds:02} ({} MiB/s)",
                      mib, mib / 1024, (mib as u64) / duration.as_secs());
            last_progress = SystemTime::now();
        }
    }

}
