use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;


/// Follow symlinks starting with `link`, until a real file is found.
fn walk_symlink(link: &Path) -> PathBuf {
    let mut p = PathBuf::from(link);

    while let Ok(dest) = p.read_link() {
        p = p.parent().unwrap_or(&p).join(dest);
    };

    p
}

/// Exec a script `script` using an interpreter `relcmd` relative to script
///
/// If successful, do not return (the target process has been exec()ed).
fn exec_relative(relcmd: OsString, script: OsString, argv: &[OsString]) -> Result<(), String> {
    let relcmd = Path::new(&relcmd);
    let origin_script = walk_symlink(Path::new(&script));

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
            let relcmd = argv.next().unwrap();

            // On Linux the kernel passes everything after the interpreter
            // path in the shebang as a single argument, while other systems
            // split it on spaces. Refuse to guess, so that we keep the option
            // of parsing arguments ourselves in future (see issue #4).
            if relcmd.as_bytes().iter().any(|&b| b == b' ' || b == b'\t') {
                eprintln!(
                    "relexec: interpreter path must not contain spaces or tabs: '{}'",
                    Path::new(&relcmd).display()
                );
                process::exit(2);
            }

            if let Err(msg) = exec_relative(
                relcmd,
                argv.next().unwrap(),
                &argv.collect::<Vec<_>>(),
            ) {
                eprintln!("{}", msg);
                process::exit(127);
            }
        }
    };
}
