//! The file names of a PCSX2 replacement texture, the shape the game accepts (engine `formats\texname.rs parse_file_name`, ported as a
//! yes / no check): `<tex0>[-<clut>][-r<W>x<H> | -r<hex>]-<bits>.png|dds`, hex parts up to 16 digits, bits up to 8 digits; a `-mipN`
//! dump does not match. Used by `holds_textures` so the launcher lists a folder without mod.json as a texture pack exactly when the game does.

struct Cur<'a> {
    s: &'a [u8],
    i: usize,
}

impl Cur<'_> {
    fn hex(&mut self, max: usize) -> Option<()> {
        let start = self.i;
        while self.i < self.s.len() && self.s[self.i].is_ascii_hexdigit() && self.i - start < max {
            self.i += 1;
        }
        (self.i > start).then_some(())
    }
    /// `%u`: up to 10 digits, and the value must fit a u32 (the game's `dec` refuses `4294967296`).
    fn dec(&mut self) -> Option<()> {
        let start = self.i;
        let mut v = 0u64;
        while self.i < self.s.len() && self.s[self.i].is_ascii_digit() && self.i - start < 10 {
            v = v * 10 + (self.s[self.i] - b'0') as u64;
            self.i += 1;
        }
        (self.i > start && v <= u32::MAX as u64).then_some(())
    }
    fn lit(&mut self, c: u8) -> Option<()> {
        (self.s.get(self.i) == Some(&c)).then(|| self.i += 1)
    }
}

#[derive(Clone, Copy)]
enum Region {
    None,
    New,
    Old,
}

fn pattern(file: &str, clut: bool, region: Region) -> Option<()> {
    let mut c = Cur { s: file.as_bytes(), i: 0 };
    c.hex(16)?;
    if clut {
        c.lit(b'-')?;
        c.hex(16)?;
    }
    match region {
        Region::None => {}
        Region::New => {
            c.lit(b'-')?;
            c.lit(b'r')?;
            c.dec()?;
            c.lit(b'x')?;
            c.dec()?;
        }
        Region::Old => {
            c.lit(b'-')?;
            c.lit(b'r')?;
            c.hex(16)?;
        }
    }
    c.lit(b'-')?;
    c.hex(8)?;
    c.lit(b'.')
}

/// Whether PCSX2 (and the game) would load a file of this bare name as a replacement texture.
pub fn is_replacement_name(file: &str) -> bool {
    let Some((_, e)) = file.rsplit_once('.') else { return false };
    if !(e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("dds")) {
        return false;
    }
    [(true, Region::New), (false, Region::New), (true, Region::Old), (false, Region::Old), (true, Region::None), (false, Region::None)].iter().any(|&(clut, r)| pattern(file, clut, r).is_some())
}

#[cfg(test)]
mod tests {
    use super::is_replacement_name as ok;

    #[test]
    fn the_names_the_game_loads() {
        assert!(ok("1a077a665f7258d-bddb5bfecca73b34-00005dd3.dds"));
        assert!(ok("1c75d8b383dcc2ff-5d46340bd88b677e-r51004000210010-00005e13.dds"));
        assert!(ok("abc-def-r64x32-00001993.png") && ok("abc-r64x32-00001993.PNG") && ok("123456789abcdef0-00001993.dds"));
        assert!(!ok("preview.png") && !ok("icon.png") && !ok("1-2-00001993.jpg") && !ok("1-2-00001993"));
        assert!(!ok("1a077a665f7258d-bddb5bfecca73b34-00005dd3-mip1.png"), "mip dumps do not load");
        assert!(!ok("1-2-0000199300.dds"));
        assert!(ok("abc-r4294967295x1-00001993.png") && !ok("abc-r4294967296x1-00001993.png"), "a size above u32 is no name (REVIEW_B65 n2)");
    }
}
