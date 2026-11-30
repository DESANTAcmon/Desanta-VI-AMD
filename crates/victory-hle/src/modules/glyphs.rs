//! PlayStation button prompts, ported from ProjectLeonida/mandy (`d3d12/crates/leonida-hle/src/modules/glyphs.rs`,
//! GPL-3.0-or-later). The title has one set of button glyphs, an Xbox one: a Scaleform movie of 38 vector sprites
//! that sits in `data.rpf` as one zlib stream. With `VICTORY_PROMPTS=playstation`, the title's read of that stream
//! is answered with `ps_prompt_glyphs.gfx` (built on the player's PC by mandy's `tools/ps_prompt_glyphs.py
//! --from-archive <package>/data.rpf`), or the file `VICTORY_PS_GLYPHS` names.
//!
//! How the read is found without the archive's (encrypted) table of contents: the title asks DirectStorage for a
//! zlib request on `data.rpf` at the stream's offset with the inflated size it knows, so a request for that file at
//! that offset and that size is the movie. The replacement is served inflated and the archive is not touched. The
//! title reads the movie once, a few seconds after it starts. A movie that is missing or not usable leaves the
//! title's Xbox glyphs.
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The archive the movie is in.
pub const ARCHIVE: &str = "data.rpf";
/// Where its zlib stream starts in the archive, and what it inflates to.
pub const MOVIE_OFFSET: u64 = 0x117d_7000;
pub const MOVIE_SIZE: u32 = 28_148;
/// The built movie's name, looked for beside the runtime and up to six folders above it.
const FILE: &str = "ps_prompt_glyphs.gfx";

/// Whether the PlayStation prompts are asked for (`VICTORY_PROMPTS=playstation`, or `ps`).
fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("VICTORY_PROMPTS").is_ok_and(|v| {
            let v = v.trim();
            v.eq_ignore_ascii_case("playstation") || v.eq_ignore_ascii_case("ps")
        })
    })
}

/// Whether a read of `file` at `offset` inflating to `size` bytes is the title's glyph movie.
pub fn is_movie(file: &str, offset: u64, size: u32) -> bool {
    offset == MOVIE_OFFSET && size == MOVIE_SIZE && {
        let name = file.rsplit(['\\', '/']).next().unwrap_or(file);
        name.eq_ignore_ascii_case(ARCHIVE)
    }
}

/// A movie that can stand in for the title's: Scaleform's or Flash's header (`GFX`/`FWS`, uncompressed) whose
/// length field is the whole file, as long as the one it replaces.
fn valid(movie: &[u8]) -> Result<(), String> {
    if movie.len() != MOVIE_SIZE as usize {
        return Err(format!("{} bytes, not {MOVIE_SIZE}", movie.len()));
    }
    if !(movie.starts_with(b"GFX") || movie.starts_with(b"FWS")) {
        return Err("not an uncompressed GFX movie".into());
    }
    let length = u32::from_le_bytes([movie[4], movie[5], movie[6], movie[7]]);
    if length != MOVIE_SIZE {
        return Err(format!("its header says {length} bytes"));
    }
    Ok(())
}

/// Where the movie is looked for: the file `VICTORY_PS_GLYPHS` names, else beside the runtime and up to six folders
/// above it, then the working folder.
fn candidates() -> Vec<PathBuf> {
    if let Some(named) = std::env::var_os("VICTORY_PS_GLYPHS").filter(|v| !v.is_empty()) {
        return vec![PathBuf::from(named)];
    }
    let mut found = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut at = exe.parent().map(Path::to_path_buf);
        for _ in 0..7 {
            let Some(dir) = at else { break };
            found.push(dir.join(FILE));
            at = dir.parent().map(Path::to_path_buf);
        }
    }
    found.push(PathBuf::from(FILE));
    found
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    let movie = std::fs::read(path).map_err(|error| format!("cannot be read: {error}"))?;
    valid(&movie).map(|()| movie)
}

/// The PlayStation movie, read once.
fn movie() -> Option<&'static [u8]> {
    static MOVIE: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    MOVIE
        .get_or_init(|| {
            let Some(path) = candidates().into_iter().find(|p| p.is_file()) else {
                tracing::warn!("prompt glyphs: no {FILE} found (VICTORY_PS_GLYPHS names one): the title's Xbox glyphs stay");
                return None;
            };
            match read(&path) {
                Ok(movie) => {
                    tracing::info!(path = %path.display(), "prompt glyphs: PlayStation movie loaded");
                    Some(movie)
                }
                Err(why) => {
                    tracing::warn!(path = %path.display(), "prompt glyphs: the PlayStation movie is not usable: {why}");
                    None
                }
            }
        })
        .as_deref()
}

/// The movie to serve for a read of `file` at `offset` (inflating to `size` bytes): `None` leaves the read to the
/// archive.
pub fn replacement(file: &str, offset: u64, size: u32) -> Option<&'static [u8]> {
    if !wanted() || !is_movie(file, offset, size) {
        return None;
    }
    let served = movie();
    tracing::info!(
        glyphs = if served.is_some() { "PlayStation" } else { "the title's own" },
        "prompt glyphs: the title reads its glyph movie"
    );
    served
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movie(len: usize, header: &[u8; 4], length: u32) -> Vec<u8> {
        let mut m = vec![0u8; len];
        m[..4].copy_from_slice(header);
        m[4..8].copy_from_slice(&length.to_le_bytes());
        m
    }

    #[test]
    fn the_title_s_read_is_recognised_by_file_offset_and_size() {
        assert!(is_movie(r"G:\data.rpf", MOVIE_OFFSET, MOVIE_SIZE));
        assert!(is_movie("C:/Games/GTA6/DATA.RPF", MOVIE_OFFSET, MOVIE_SIZE));
        assert!(!is_movie(r"G:\data.rpf", MOVIE_OFFSET + 0x1000, MOVIE_SIZE));
        assert!(!is_movie(r"G:\data.rpf", MOVIE_OFFSET, MOVIE_SIZE + 1));
        assert!(!is_movie(r"G:\script.rpf", MOVIE_OFFSET, MOVIE_SIZE));
        assert!(!is_movie("", MOVIE_OFFSET, MOVIE_SIZE));
    }

    #[test]
    fn a_replacement_must_be_the_size_of_the_movie_it_replaces() {
        assert!(valid(&movie(MOVIE_SIZE as usize, b"GFX*", MOVIE_SIZE)).is_ok());
        assert!(valid(&movie(MOVIE_SIZE as usize, b"FWS\x09", MOVIE_SIZE)).is_ok());
        assert!(valid(&movie(MOVIE_SIZE as usize - 1, b"GFX*", MOVIE_SIZE)).is_err());
        assert!(valid(&movie(MOVIE_SIZE as usize, b"GFX*", 100)).is_err());
        assert!(valid(&movie(MOVIE_SIZE as usize, b"CWS\x09", MOVIE_SIZE)).is_err());
        assert!(valid(&[]).is_err());
    }
}
