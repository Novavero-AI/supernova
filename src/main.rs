//! supernova 0.1: a star on one line collapses and bursts, drawn in place
//! with a carriage return. Standard library only.

use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

/// Time between frames.
const FRAME: Duration = Duration::from_millis(70);
/// How far the burst reaches either side of the star, in columns.
const REACH: usize = 30;
/// The star's shapes as it collapses, from widest to a single point.
const COLLAPSE: [&str; 6] = ["(  *  )", " ( * ) ", "  (*)  ", "   *   ", "   .   ", "       "];

fn line(left: usize, centre: &str, right: usize) -> String {
    format!("{}{}{}", " ".repeat(left), centre, " ".repeat(right))
}

fn burst(radius: usize) -> String {
    let width = 2 * REACH + 1;
    (0..width)
        .map(|column| {
            let distance = column.abs_diff(REACH);
            if distance == radius {
                '*'
            } else if distance + 1 == radius {
                '+'
            } else if distance < radius && distance % 3 == radius % 3 {
                '.'
            } else {
                ' '
            }
        })
        .collect()
}

fn show(out: &mut impl Write, frame: &str) -> io::Result<()> {
    write!(out, "\r{frame}")?;
    out.flush()?;
    sleep(FRAME);
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let pad = REACH - COLLAPSE[0].len() / 2;
    for shape in COLLAPSE {
        for _ in 0..3 {
            show(&mut out, &line(pad, shape, pad))?;
        }
    }
    for radius in 0..=REACH {
        show(&mut out, &burst(radius))?;
    }
    show(&mut out, &" ".repeat(2 * REACH + 1))?;
    writeln!(out, "\rsupernova {}", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
