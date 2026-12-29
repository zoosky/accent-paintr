//! Saves all frames as one MP4 or GIF file.

use crate::{FileFormat, Result};
use anyhow::{anyhow, bail};
use gif::{Encoder, Frame, Repeat};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{BufWriter, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::{self, JoinHandle},
};

/// Browsers show faster GIF files at 10 frames per second.
const GIF_FRAMERATE: usize = 50;

/// A video that is being saved. It has another name until it is finished, so that an error does not
/// destroy an older one.
pub struct Video {
    file: PathBuf,
    unfinished: PathBuf,
    size: (u32, u32),
    framerate: usize,
    frames: usize,
    writer: Writer,
}

enum Writer {
    Gif(Encoder<BufWriter<File>>),
    Mp4(Ffmpeg),
    Finished,
}

/// The program that writes MP4 files. It is not included here, but installed by the user.
struct Ffmpeg {
    child: Child,
    /// Reads the error messages.
    errors: Option<JoinHandle<String>>,
}

impl Video {
    /// The texts say how the video was painted.
    pub fn new(
        format: FileFormat,
        file: PathBuf,
        size: (u32, u32),
        framerate: usize,
        texts: &[(&str, String)],
    ) -> Result<Self> {
        let texts: Vec<_> = texts
            .iter()
            .map(|(name, text)| format!("{}: {}", name, text))
            .collect();
        let texts = texts.join("\n");
        let unfinished = file.with_extension(format!("unfinished.{}", format.extension()));
        let writer = match format {
            FileFormat::Gif => Writer::Gif(start_gif(&unfinished, size, framerate, &texts)?),
            _ => Writer::Mp4(Ffmpeg::start(&unfinished, size, framerate, &texts)?),
        };
        Ok(Self {
            file,
            unfinished,
            size,
            framerate,
            frames: 0,
            writer,
        })
    }

    /// Adds a frame with three bytes per pixel, in sRGB and from the top left.
    pub fn add(&mut self, pixels: &[u8]) -> Result<()> {
        match &mut self.writer {
            Writer::Gif(encoder) => {
                let (width, height) = (self.size.0 as u16, self.size.1 as u16);
                // 10 is a good balance between the time and the choice of the 256 colors.
                let mut frame = Frame::from_rgb_speed(width, height, pixels, 10);
                frame.delay = gif_delay(self.frames, self.framerate);
                encoder
                    .write_frame(&frame)
                    .map_err(|e| anyhow!("could not save {}: {}", self.file.display(), e))?;
            }
            Writer::Mp4(ffmpeg) => ffmpeg.add(pixels)?,
            Writer::Finished => {}
        }
        self.frames += 1;
        Ok(())
    }

    /// Returns the finished file.
    pub fn finish(mut self) -> Result<PathBuf> {
        let error = |e: std::io::Error| anyhow!("could not save {}: {}", self.file.display(), e);
        match std::mem::replace(&mut self.writer, Writer::Finished) {
            Writer::Gif(encoder) => {
                let mut file = encoder
                    .into_inner()
                    .map_err(|e| anyhow!("could not save {}: {}", self.file.display(), e))?;
                file.flush().map_err(error)?;
            }
            Writer::Mp4(ffmpeg) => ffmpeg.finish()?,
            Writer::Finished => {}
        }
        fs::rename(&self.unfinished, &self.file).map_err(error)?;
        Ok(self.file.clone())
    }
}

/// Removes what is left after an error.
impl Drop for Video {
    fn drop(&mut self) {
        // Windows cannot remove open files.
        self.writer = Writer::Finished;
        let _ = fs::remove_file(&self.unfinished);
    }
}

fn start_gif(
    file: &Path,
    (width, height): (u32, u32),
    framerate: usize,
    texts: &str,
) -> Result<Encoder<BufWriter<File>>> {
    if framerate > GIF_FRAMERATE {
        bail!(
            "GIF files can have at most {} frames per second, but --frames_per_second is {}",
            GIF_FRAMERATE,
            framerate
        );
    }
    let (Ok(width), Ok(height)) = (u16::try_from(width), u16::try_from(height)) else {
        bail!("GIF files can have at most {0} by {0} pixels", u16::MAX);
    };
    let error = |e: &dyn std::fmt::Display| anyhow!("could not save {}: {}", file.display(), e);
    let output = BufWriter::new(File::create(file).map_err(|e| error(&e))?);
    let mut encoder = Encoder::new(output, width, height, &[]).map_err(|e| error(&e))?;
    encoder
        .set_repeat(Repeat::Infinite)
        .map_err(|e| error(&e))?;
    encoder
        .write_raw_extension(gif::Extension::Comment.into(), &[texts.as_bytes()])
        .map_err(|e| error(&e))?;
    Ok(encoder)
}

/// Returns how long a frame is shown, in hundredths of a second. They are not all the same, or else
/// the whole animation would have another length.
fn gif_delay(frame: usize, framerate: usize) -> u16 {
    let end = |frame: usize| (frame * 100 + framerate / 2) / framerate;
    (end(frame + 1) - end(frame)).min(u16::MAX.into()) as u16
}

impl Ffmpeg {
    fn start(
        file: &Path,
        (width, height): (u32, u32),
        framerate: usize,
        texts: &str,
    ) -> Result<Self> {
        if width < 2 || height < 2 {
            bail!("MP4 files need at least 2 by 2 pixels");
        }
        let mut command = Command::new("ffmpeg");
        command.args(["-hide_banner", "-loglevel", "error", "-y"]);
        command.args(["-f", "rawvideo", "-pixel_format", "rgb24"]);
        command.args(["-video_size", &format!("{}x{}", width, height)]);
        command.args(["-framerate", &framerate.to_string(), "-i", "pipe:0"]);
        // Most players need colors that are stored for 2 by 2 pixels, so odd sizes lose a pixel. The
        // tags are needed, or else players guess how the colors are stored.
        command.args([
            "-vf",
            "crop=trunc(iw/2)*2:trunc(ih/2)*2:0:0,\
             scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,\
             setparams=color_primaries=bt709:color_trc=iec61966-2-1:colorspace=bt709",
        ]);
        if has_x264()? {
            command.args(["-c:v", "libx264", "-crf", "16"]);
        } else {
            command.args(["-b:v", "20M"]);
        }
        command.args(["-movflags", "+faststart"]);
        command.args(["-metadata", &format!("comment={}", texts)]);
        // The name could look like an option or an address.
        let mut output = OsString::from("file:");
        output.push(file);
        let mut child = command
            .arg(output)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(describe_start)?;
        let mut stderr = child.stderr.take().expect("it is piped");
        let errors = thread::spawn(move || {
            let mut text = vec![];
            let _ = stderr.read_to_end(&mut text);
            String::from_utf8_lossy(&text).trim().to_string()
        });
        Ok(Self {
            child,
            errors: Some(errors),
        })
    }

    fn add(&mut self, pixels: &[u8]) -> Result<()> {
        let input = self.child.stdin.as_mut().expect("it is piped");
        // If ffmpeg has ended, its messages say why.
        input.write_all(pixels).or_else(|e| {
            self.end()?;
            Err(anyhow!("could not send a frame to ffmpeg: {}", e))
        })
    }

    fn finish(mut self) -> Result<()> {
        self.end()
    }

    /// Waits until ffmpeg has written everything.
    fn end(&mut self) -> Result<()> {
        drop(self.child.stdin.take());
        let status = self.child.wait()?;
        let errors = self.errors.take().and_then(|errors| errors.join().ok());
        if !status.success() {
            bail!(
                "ffmpeg could not save the video: {}",
                errors.unwrap_or_default()
            );
        }
        Ok(())
    }
}

/// Ends ffmpeg after an error in the painting.
impl Drop for Ffmpeg {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Whether ffmpeg has the best encoder. Some builds leave it out because of its license.
fn has_x264() -> Result<bool> {
    let output = Command::new("ffmpeg")
        .args(["-hide_banner", "-encoders"])
        .stdin(Stdio::null())
        .output()
        .map_err(describe_start)?;
    Ok(String::from_utf8_lossy(&output.stdout).contains(" libx264 "))
}

fn describe_start(error: std::io::Error) -> anyhow::Error {
    if error.kind() != ErrorKind::NotFound {
        return anyhow!("could not start ffmpeg: {}", error);
    }
    let install = if cfg!(target_os = "macos") {
        "brew install ffmpeg"
    } else if cfg!(windows) {
        "winget install ffmpeg"
    } else {
        "sudo apt install ffmpeg"
    };
    anyhow!(
        "MP4 files need the program ffmpeg, which was not found. Install it, for example with `{}`, \
         or use --format gif",
        install
    )
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn gif_files_have_the_right_length() {
        let length = |frames, framerate| -> usize {
            (0..frames)
                .map(|frame| usize::from(gif_delay(frame, framerate)))
                .sum()
        };
        assert_eq!(length(120, 24), 500);
        assert_eq!(length(90, 30), 300);
        assert_eq!(length(50, 50), 100);
        assert_eq!(length(2, 1), 200);
    }
}
