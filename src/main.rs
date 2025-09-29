use std::{env::current_dir, fs::File, io::Read, path::PathBuf, time::Instant};

use clap::Parser;
use csv_parser::{CsvParser, multithreaded_csv::MultithreadCsvParserBuilder};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    file: PathBuf,
}

fn main() {
    let args = Args::parse();

    let now = Instant::now();

    let csv_builder = MultithreadCsvParserBuilder::new().build();

    let this_dir = current_dir().unwrap();

    let this_dir = dbg!(this_dir.join(args.file));

    let mut file = File::open(this_dir).unwrap();

    let mut contents = String::new();

    file.read_to_string(&mut contents).unwrap();

    let file_parsed = csv_builder.parse_file(&contents).unwrap();

    println!("file proccesed : {:#?}", file_parsed.last());

    println!("time passed: {}", now.elapsed().as_secs_f64());
}
