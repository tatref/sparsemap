//!
//! Port of sparsemap from https://pypi.org/project/sparseutils/
//!

use nix::errno::Errno;
use nix::unistd::lseek64;
use nix::unistd::Whence;
use std::os::fd::AsRawFd;

fn print_whence(whence: Whence) -> &'static str {
    match whence {
        Whence::SeekData => "Data",
        Whence::SeekHole => "Hole",
        _ => "",
    }
}

fn print_info(pos: i64, whence: Whence, size: i64) {
    println!("{:015} {} {}", pos, print_whence(whence), size);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_name = std::env::args().nth(1).unwrap();
    let f = std::fs::File::open(&file_name)?;
    let fd = f.as_raw_fd();

    let eof = lseek64(fd, 0, Whence::SeekEnd)?;
    let mut pos = lseek64(fd, 0, Whence::SeekHole)?;

    println!("offset Data/Hole size");

    let mut what = match pos {
        0 => Whence::SeekData,
        x if x == eof => {
            print_info(pos, Whence::SeekData, eof);
            return Ok(());
        }
        _ => {
            pos = 0;
            Whence::SeekHole
        }
    };

    while pos < eof {
        let current = match what {
            Whence::SeekData => Whence::SeekHole,
            Whence::SeekHole => Whence::SeekData,
            _ => unreachable!(),
        };

        // TODO: handle error end?
        let next_pos = match lseek64(fd, pos, what) {
            Ok(x) => x,
            Err(e) if e == Errno::ENXIO => {
                print_info(pos, current, eof - pos);
                return Ok(());
            }
            Err(e) => panic!("Error: {:?}", e),
        };

        print_info(pos, current, next_pos - pos);

        pos = next_pos;
        what = match what {
            Whence::SeekData => Whence::SeekHole,
            Whence::SeekHole => Whence::SeekData,
            _ => unreachable!(),
        };
    }

    Ok(())
}
