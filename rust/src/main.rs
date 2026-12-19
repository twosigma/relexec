use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::os::unix::process::CommandExt;


/// Give up after this many links, as the kernel does (MAXSYMLINKS on Linux),
/// so that a symlink loop is reported instead of spinning forever.
const MAX_LINK_HOPS: usize = 40;

/// Follow symlinks starting with `link`, until a real file is found.
///
/// Returns an error if more than `MAX_LINK_HOPS` links have to be followed,
/// which almost always means the links form a loop.
fn walk_symlink(link: &Path) -> Result<PathBuf, String> {
    let mut p = PathBuf::from(link);
    let mut hops = 0;

    while let Ok(dest) = p.read_link() {
        hops += 1;
        if hops > MAX_LINK_HOPS {
            return Err(format!(
                "Error reading {}: Too many levels of symbolic links",
                link.display()
            ));
        }
        p = p.parent().unwrap_or(&p).join(dest);
    };

    Ok(p)
}

/// Exec a script `script` using an interpreter `relcmd` relative to script
///
/// If successful, do not return (the target process has been exec()ed).
fn exec_relative(relcmd: OsString, script: OsString, argv: &[OsString]) -> Result<(), String> {
    let relcmd = Path::new(&relcmd);
    let origin_script = match walk_symlink(Path::new(&script)) {
        Ok(p) => p,
        Err(msg) => {
            eprintln!("{}", msg);
            process::exit(2);
        }
    };

    let dir = origin_script.parent().unwrap_or(&origin_script);
    let target_interp = dir.join(relcmd);

    let mut cmd = Command::new(&target_interp);
    cmd.arg(&script).args(argv);

    let err = cmd.exec();
    Err(format!(
        "Error executing {}: {}",
        target_interp.display(),
        err
    ))
}

/// Entry point for the program
fn main() {
    let mut argv = env::args_os();

    match argv.len() {
        0..=2 => {
            let program = argv.next().unwrap_or_else(|| "relexec".into());
            eprintln!(
                "Usage: {} <interpreter> <file> ...",
                Path::new(&program).display()
            );
            process::exit(2);
        }
        _ => {
            argv.next();
            if let Err(msg) = exec_relative(
                argv.next().unwrap(),
                argv.next().unwrap(),
                &argv.collect::<Vec<_>>(),
            ) {
                eprintln!("{}", msg);
                process::exit(127);
            }
        }
    };
}
