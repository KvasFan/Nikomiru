// SPDX-License-Identifier: GPL-3.0-only

//! Where an audio track sounds like speech (SUB-018, SUB-064): ffmpeg decodes
//! it to 8 kHz mono PCM on its standard output, which is read here as it
//! comes; nothing is written to disk.
//!
//! Loudness alone does not tell a line from the music under it. Speech stands
//! out by three things together, each against what surrounds it: energy from
//! 250 to 3400 Hz, bands that change within a few hundredths of a second, and
//! bands that go up and down within a second, a syllable at a time.

use std::ffi::OsString;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::process::{Cancel, JobError, file_arg, spawn};

/// The sample rate the audio is decoded at: speech is below 4 kHz.
pub const RATE: i64 = 8_000;

/// How long decoding twenty minutes may take; longer audio has more.
pub const TIMEOUT: Duration = Duration::from_secs(120);

/// The time given to decode `limit_ms` of audio.
fn timeout(limit_ms: i64) -> Duration {
    let limit = u64::try_from(limit_ms / 10).unwrap_or(0);
    TIMEOUT.max(Duration::from_millis(limit))
}

/// The ffmpeg arguments that write `limit_ms` of the stream `stream` (an
/// ff-index; `None`: the first audio stream) of `input` as 8 kHz mono signed
/// 16-bit PCM on the standard output.
pub fn args(input: &Path, stream: Option<i64>, limit_ms: i64) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["-nostdin", "-hide_banner", "-loglevel", "error", "-t"]
        .iter()
        .map(OsString::from)
        .collect();
    args.push(format!("{}.{:03}", limit_ms / 1000, limit_ms % 1000).into());
    args.push("-i".into());
    args.push(file_arg(input));
    args.extend(["-vn", "-sn", "-map"].iter().map(OsString::from));
    args.push(match stream {
        Some(i) => format!("0:{i}").into(),
        None => "0:a:0".into(),
    });
    args.extend(
        ["-ac", "1", "-ar", "8000", "-f", "s16le", "-"]
            .iter()
            .map(OsString::from),
    );
    args
}

/// A bin of the result, in milliseconds.
pub const BIN_MS: i64 = 100;

/// The samples between two spectra, and those of one.
const HOP: usize = 160;
const WINDOW: usize = 256;

/// The spectra in a bin.
const PER_BIN: usize = (RATE * BIN_MS / 1000) as usize / HOP;

/// The bands of a spectrum, and where they start and end in it.
const BANDS: usize = 12;
const FIRST: usize = 250 * WINDOW / RATE as usize;
const LAST: usize = 3_400 * WINDOW / RATE as usize;

/// What a spectrum is compared with to see it change: three before it.
const BEFORE: usize = 3;

/// Half of the time syllables are looked for in, in spectra.
const SYLLABLES: usize = 12;

/// Each measure is relative to what is around it this far, in bins.
const AROUND: usize = 100;

/// The spectra's bands, in decades, a frame at a time as the audio comes.
#[derive(Debug)]
struct Bands {
    window: Vec<f32>,
    /// The samples not yet used by every spectrum.
    left: Vec<f32>,
    frames: Vec<[f32; BANDS]>,
}

impl Bands {
    fn new() -> Self {
        let window = (0..WINDOW)
            .map(|i| {
                let x = std::f32::consts::TAU * i as f32 / WINDOW as f32;
                0.5 - 0.5 * x.cos()
            })
            .collect();
        Self {
            window,
            left: Vec::new(),
            frames: Vec::new(),
        }
    }

    fn push(&mut self, samples: impl Iterator<Item = i16>) {
        self.left.extend(samples.map(|s| f32::from(s) / 32_768.0));
        let mut at = 0;
        while let Some(part) = self.left.get(at..at + WINDOW) {
            let mut re: Vec<f32> = part.iter().zip(&self.window).map(|(s, w)| s * w).collect();
            let mut im = vec![0.0; WINDOW];
            fft(&mut re, &mut im);
            let mut bands = [0.0f32; BANDS];
            for k in FIRST..LAST {
                let band = (k - FIRST) * BANDS / (LAST - FIRST);
                bands[band] += re[k] * re[k] + im[k] * im[k];
            }
            self.frames.push(bands.map(|e| (e + 1e-6).log10()));
            at += HOP;
        }
        self.left.drain(..at);
    }

    /// How much each bin sounds like speech: about 0 on average, positive
    /// where it does.
    fn speech(&self) -> Vec<f32> {
        let frames = &self.frames;
        let mean = |b: &[f32; BANDS]| b.iter().sum::<f32>() / BANDS as f32;
        let energy: Vec<f32> = frames.iter().map(mean).collect();
        let change: Vec<f32> = (0..frames.len())
            .map(|i| match i.checked_sub(BEFORE) {
                Some(j) => {
                    let pairs = frames[i].iter().zip(&frames[j]);
                    pairs.map(|(a, b)| (a - b).abs()).sum::<f32>() / BANDS as f32
                }
                None => 0.0,
            })
            .collect();
        let mut syllables = vec![0.0f32; frames.len()];
        for band in 0..BANDS {
            let of: Vec<f32> = frames.iter().map(|f| f[band]).collect();
            for (sum, d) in syllables.iter_mut().zip(around(&of, SYLLABLES)) {
                *sum += d.1 / BANDS as f32;
            }
        }
        let mut out = vec![0.0f32; frames.len() / PER_BIN];
        for measure in [energy, change, syllables] {
            let bins: Vec<f32> = measure
                .as_chunks::<PER_BIN>()
                .0
                .iter()
                .map(|c| c.iter().sum::<f32>() / PER_BIN as f32)
                .collect();
            for ((sum, v), (mean, deviation)) in
                out.iter_mut().zip(&bins).zip(around(&bins, AROUND))
            {
                // silence, or a sound that never changes, says nothing
                if deviation > 1e-3 {
                    *sum += ((v - mean) / deviation).clamp(-2.0, 2.0);
                }
            }
        }
        out
    }
}

/// The mean and the standard deviation of the values up to `reach` places
/// from each one.
fn around(values: &[f32], reach: usize) -> Vec<(f32, f32)> {
    let mut sums = vec![(0.0f64, 0.0f64)];
    let mut total = (0.0, 0.0);
    for &v in values {
        let v = f64::from(v);
        total = (total.0 + v, total.1 + v * v);
        sums.push(total);
    }
    (0..values.len())
        .map(|i| {
            let (from, to) = (i.saturating_sub(reach), (i + reach + 1).min(values.len()));
            let n = (to - from) as f64;
            let mean = (sums[to].0 - sums[from].0) / n;
            let square = (sums[to].1 - sums[from].1) / n;
            let deviation = (square - mean * mean).max(0.0).sqrt();
            (mean as f32, deviation as f32)
        })
        .collect()
}

/// The Fourier transform in place, of a power of two of values.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= n {
        let half = size / 2;
        for k in 0..half {
            let (s, c) = (-std::f32::consts::PI * k as f32 / half as f32).sin_cos();
            for a in (k..n).step_by(size) {
                let b = a + half;
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        size *= 2;
    }
}

/// How much each [`BIN_MS`] of the 8 kHz `samples` sounds like speech.
pub fn of_samples(samples: &[i16]) -> Vec<f32> {
    let mut bands = Bands::new();
    bands.push(samples.iter().copied());
    bands.speech()
}

/// How much `limit_ms` of an audio stream sound like speech, every
/// [`BIN_MS`]: about 0 on average, positive where they do. Killed after [`TIMEOUT`] (more for a long audio) or when `cancel` fires.
pub fn speech(
    ffmpeg: &Path,
    input: &Path,
    stream: Option<i64>,
    limit_ms: i64,
    cancel: &Cancel,
) -> Result<Vec<f32>, JobError> {
    let program = ffmpeg.to_path_buf();
    let timeout = timeout(limit_ms);
    let mut child = spawn(
        Command::new(ffmpeg)
            .args(args(input, stream, limit_ms))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )
    .map_err(|source| JobError::Spawn {
        program: program.clone(),
        source,
    })?;
    let (Some(mut stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(JobError::Failed {
            program,
            status: "no pipes".into(),
            stderr: String::new(),
        });
    };
    let errors = std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = stderr.read_to_end(&mut text);
        let start = text.len().saturating_sub(2048);
        String::from_utf8_lossy(&text[start..]).trim().to_string()
    });
    // the reading below blocks: a watcher kills ffmpeg on a timeout or a cancel
    let watcher = {
        let cancel = cancel.clone();
        let program = program.clone();
        std::thread::spawn(move || {
            let deadline = Instant::now() + timeout;
            loop {
                if let Ok(Some(status)) = child.try_wait() {
                    return Ok(status);
                }
                let stop = if cancel.is_cancelled() {
                    Some(JobError::Cancelled {
                        program: program.clone(),
                    })
                } else if Instant::now() >= deadline {
                    Some(JobError::Timeout {
                        program: program.clone(),
                        timeout,
                    })
                } else {
                    None
                };
                if let Some(error) = stop {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(error);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        })
    };
    let mut bands = Bands::new();
    let read = (|| {
        let mut bytes = vec![0; 1 << 16];
        let mut kept = 0;
        loop {
            let n = stdout.read(&mut bytes[kept..])?;
            if n == 0 {
                return Ok::<(), std::io::Error>(());
            }
            let (samples, odd) = bytes[..kept + n].as_chunks::<2>();
            bands.push(samples.iter().map(|&b| i16::from_le_bytes(b)));
            let odd = odd.first().copied();
            kept = usize::from(odd.is_some());
            if let Some(odd) = odd {
                bytes[0] = odd;
            }
        }
    })();
    let status = watcher.join().unwrap_or_else(|_| {
        Err(JobError::Failed {
            program: program.clone(),
            status: "watcher".into(),
            stderr: String::new(),
        })
    })?;
    let stderr = errors.join().unwrap_or_default();
    if !status.success() || read.is_err() {
        return Err(JobError::Failed {
            program,
            status: status.to_string(),
            stderr,
        });
    }
    Ok(bands.speech())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Syllables: a harmonic tone going up and down five times a second.
    fn voice(seconds: f32, out: &mut Vec<i16>) {
        for i in 0..(seconds * 8_000.0) as usize {
            let t = i as f32 / 8_000.0;
            let up = (std::f32::consts::TAU * 5.0 * t).sin().max(0.0);
            let tone: f32 = (1..12)
                .map(|h| (std::f32::consts::TAU * (180.0 + 40.0 * up) * h as f32 * t).sin())
                .sum();
            out.push((tone * up * 1_500.0) as i16);
        }
    }

    /// A chord that is held, louder than the voice.
    fn music(seconds: f32, out: &mut Vec<i16>) {
        for i in 0..(seconds * 8_000.0) as usize {
            let t = i as f32 / 8_000.0;
            let chord: f32 = [220.0, 277.0, 330.0, 660.0, 990.0]
                .iter()
                .map(|f| (std::f32::consts::TAU * f * t).sin())
                .sum();
            out.push((chord * 5_000.0) as i16);
        }
    }

    // T-SUB-064
    #[test]
    fn speech_stands_out_of_louder_music() {
        let mut samples = Vec::new();
        for _ in 0..4 {
            music(3.0, &mut samples);
            voice(2.0, &mut samples);
        }
        let speech = of_samples(&samples);
        assert!((195..=200).contains(&speech.len()), "{}", speech.len());
        let mean =
            |from: usize, to: usize| speech[from..to].iter().sum::<f32>() / (to - from) as f32;
        for k in 0..3 {
            let at = 50 * k;
            let (music, voice) = (mean(at + 5, at + 25), mean(at + 33, at + 47));
            assert!(voice > music + 1.0, "{k}: {voice} {music}");
        }
        assert!(of_samples(&[0; 80_000]).iter().all(|&v| v == 0.0));
        assert!(of_samples(&[1; 10]).is_empty());
    }

    // T-SUB-018
    #[test]
    fn the_arguments_of_ffmpeg() {
        let a = args(Path::new("-v.mkv"), Some(2), 61_500);
        let a: Vec<String> = a.iter().map(|s| s.to_string_lossy().into_owned()).collect();
        assert_eq!(
            a.join(" "),
            "-nostdin -hide_banner -loglevel error -t 61.500 -i file:-v.mkv -vn -sn -map 0:2 -ac 1 -ar 8000 -f s16le -"
        );
    }
}
