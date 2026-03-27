use std::fs::File;
use std::io::Write;
use svg_fmt::*;

fn main() -> std::io::Result<()> {
    let mut file = File::create("carre.svg")?;

    writeln!(file, "{}", BeginSvg { w: 400.0, h: 400.0 })?;

    writeln!(
        file,
        "{}",
        rectangle(150.0, 150.0, 100.0, 100.0)
            .fill(Fill::None)
            .stroke(Stroke::Color(black(), 3.0))
    )?;

    writeln!(file, "{}", EndSvg)?;
    Ok(())
}
