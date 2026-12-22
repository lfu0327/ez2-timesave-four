//! Prints the results page's JSON for a project: `page <project> [language]`. It only reads.
//! `EZ2_AIB_HOME` says whose record. All four plugins are taken to be on.

use aib_timesave::ledger::now_ms;
use aib_timesave::page::{all_on, page};
use aib_timesave::words::Lang;
use aib_timesave::{aib_home, project_dir};

fn main() -> std::process::ExitCode {
    let mut args = std::env::args().skip(1);
    let root = std::path::PathBuf::from(args.next().unwrap_or_else(|| ".".into()));
    let lang = Lang::of(&args.next().unwrap_or_default());
    let dir = aib_home().and_then(|h| project_dir(&h, &root).ok());
    let Some(dir) = dir else {
        eprintln!("no such project, or no home folder is known");
        return std::process::ExitCode::from(2);
    };
    println!("{}", page(&dir, &root, &all_on(), now_ms(), lang));
    std::process::ExitCode::SUCCESS
}
