//! What is inside this computer, and how it is doing: the names of the parts, their clock, the memory of the graphics card,
//! the drives. All of it without rights, and only while somebody looks.
use crate::util;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::Performance::*;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drive {
    pub name: String,
    pub letters: String,
    pub free: u64,
    pub total: u64,
    /// Bytes per second.
    pub read: f64,
    pub write: f64,
    /// In °C.
    pub heat: Option<f32>,
    /// How much of its life is left, 0–1.
    pub health: Option<f32>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inside {
    pub cpu: String,
    pub cores: usize,
    /// In MHz, as it is now.
    pub clock: Option<f32>,
    pub gpu: String,
    /// Bytes of its own memory: in use, and all.
    pub gpu_memory: Option<(u64, u64)>,
    pub drives: Vec<Drive>,
}

/// These change slowly, and a drive should not be asked all the time.
const SLOW: Duration = Duration::from_secs(15);

struct Known {
    name: String,
    heat: Option<f32>,
    health: Option<f32>,
    at: Instant,
    moved: Option<(i64, i64, Instant)>,
}
pub struct Watch {
    cpu: String,
    cores: usize,
    base: f32,
    query: Option<(PDH_HQUERY, PDH_HCOUNTER)>,
    drives: HashMap<u32, Known>,
}
// A query is only a number, used by whoever has it.
unsafe impl Send for Watch {}

const CPU: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";

/// Without what makes the name long and says nothing.
fn short(name: &str) -> String {
    let name = name.replace("(R)", "").replace("(TM)", "").replace("(tm)", "");
    let name = name.split(" @ ").next().unwrap_or_default();
    let words = name.split_whitespace().filter(|w| !matches!(*w, "CPU" | "Processor") && !w.ends_with("-Core"));
    words.collect::<Vec<_>>().join(" ")
}
fn cores() -> usize {
    let mut n = 0u32;
    unsafe {
        let _ = GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut n);
        let mut b = vec![0u8; n as usize];
        if GetLogicalProcessorInformationEx(RelationProcessorCore, Some(b.as_mut_ptr() as _), &mut n).is_err() {
            return 0;
        }
        let (mut at, mut found) = (0usize, 0);
        // Each entry begins with what it is and how long it is.
        while let Some(size) = b.get(at + 4..at + 8).map(|s| u32::from_le_bytes(s.try_into().unwrap()) as usize).filter(|s| *s > 0) {
            found += 1;
            at += size;
        }
        found
    }
}

impl Default for Watch {
    fn default() -> Self {
        let query = unsafe {
            let (mut q, mut c) = (PDH_HQUERY::default(), PDH_HCOUNTER::default());
            let open = PdhOpenQueryW(None, 0, &mut q) == 0;
            if open && PdhAddEnglishCounterW(q, w!(r"\Processor Information(_Total)\% Processor Performance"), 0, &mut c) == 0 {
                PdhCollectQueryData(q);
                Some((q, c))
            } else {
                if open {
                    PdhCloseQuery(q);
                }
                None
            }
        };
        let base = util::reg_bytes(HKEY_LOCAL_MACHINE, CPU, "~MHz").and_then(|b| Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?))).unwrap_or(0);
        Watch { cpu: short(&util::reg_text(HKEY_LOCAL_MACHINE, CPU, "ProcessorNameString").unwrap_or_default()), cores: cores(), base: base as f32, query, drives: HashMap::new() }
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        if let Some((q, _)) = self.query {
            unsafe { PdhCloseQuery(q) };
        }
    }
}
impl Watch {
    fn clock(&self) -> Option<f32> {
        let (q, c) = self.query?;
        let mut v = PDH_FMT_COUNTERVALUE::default();
        let told = unsafe { PdhCollectQueryData(q) == 0 && PdhGetFormattedCounterValue(c, PDH_FMT_DOUBLE, None, &mut v) == 0 };
        let part = unsafe { v.Anonymous.doubleValue };
        (told && part > 0.0 && self.base > 0.0).then_some(self.base * part as f32 / 100.0)
    }
    pub fn look(&mut self) -> Inside {
        let (gpu, gpu_memory) = crate::gpu::card().unwrap_or_default();
        Inside { cpu: self.cpu.clone(), cores: self.cores, clock: self.clock(), gpu: short(&gpu), gpu_memory, drives: self.drives() }
    }
    fn drives(&mut self) -> Vec<Drive> {
        let mut by_number: Vec<(u32, Drive)> = vec![];
        for d in crate::stats::disks() {
            let Some(n) = crate::stats::drive(d.letter) else { continue };
            let i = by_number.iter().position(|x| x.0 == n).unwrap_or_else(|| {
                by_number.push((n, Drive::default()));
                by_number.len() - 1
            });
            let at = &mut by_number[i].1;
            at.letters.push(d.letter);
            at.free += d.free;
            at.total += d.total;
        }
        self.drives.retain(|n, _| by_number.iter().any(|d| d.0 == *n));
        for (n, d) in &mut by_number {
            let Some(h) = Handle::open(*n) else { continue };
            let known = self.drives.entry(*n).or_insert_with(|| Known { name: h.name().unwrap_or_default(), heat: None, health: None, at: Instant::now() - SLOW * 2, moved: None });
            if known.at.elapsed() >= SLOW {
                known.at = Instant::now();
                let (heat, health) = h.nvme().map_or((None, None), |(a, b)| (Some(a), Some(b)));
                (known.heat, known.health) = (heat.or_else(|| h.heat()), health);
            }
            if let Some((r, w)) = h.moved() {
                let now = Instant::now();
                if let Some((r0, w0, at)) = known.moved.replace((r, w, now)) {
                    let s = (now - at).as_secs_f64().max(0.001);
                    (d.read, d.write) = ((r - r0).max(0) as f64 / s, (w - w0).max(0) as f64 / s);
                }
            }
            (d.name, d.heat, d.health) = (known.name.clone(), known.heat, known.health);
        }
        by_number.into_iter().map(|d| d.1).collect()
    }
}

/// A drive, to be asked and not to be read.
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
impl Handle {
    fn open(n: u32) -> Option<Handle> {
        unsafe { CreateFileW(&HSTRING::from(format!(r"\\.\PhysicalDrive{n}")), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok().map(Handle) }
    }
    /// `more` follows the question. The answer, as long as it was.
    fn ask(&self, what: STORAGE_PROPERTY_ID, more: &[u32], room: usize) -> Option<Vec<u8>> {
        let mut q: Vec<u8> = [what.0 as u32, PropertyStandardQuery.0 as u32].iter().chain(more).flat_map(|x| x.to_le_bytes()).collect();
        q.resize(q.len().max(12), 0);
        let (mut out, mut n) = (vec![0u8; room], 0u32);
        unsafe { DeviceIoControl(self.0, IOCTL_STORAGE_QUERY_PROPERTY, Some(q.as_ptr() as _), q.len() as u32, Some(out.as_mut_ptr() as _), room as u32, Some(&mut n), None).ok()? };
        out.truncate(n as usize);
        Some(out)
    }
    fn name(&self) -> Option<String> {
        let b = self.ask(StorageDeviceProperty, &[], 1024)?;
        let at = u32::from_le_bytes(b.get(16..20)?.try_into().ok()?) as usize;
        let text = b.get(at..).filter(|_| at > 0)?;
        let text = String::from_utf8_lossy(text.split(|c| *c == 0).next()?).trim().to_string();
        (!text.is_empty()).then_some(text)
    }
    fn heat(&self) -> Option<f32> {
        let b = self.ask(StorageDeviceTemperatureProperty, &[], 256)?;
        let i16_at = |i: usize| Some(i16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?));
        // The first sensor; after what is critical, a warning, how many there are and room to spare.
        i16_at(26).filter(|t| i16_at(12).is_some_and(|n| n > 0) && (1..150).contains(t)).map(f32::from)
    }
    /// The health page of an NVMe drive: how warm it is, and how much of it is left.
    fn nvme(&self) -> Option<(f32, f32)> {
        const HEAD: u32 = 40;
        // Its own language, a page of its log, the page on health, all of the drive, where the answer goes, how long it is.
        let b = self.ask(StorageDeviceProtocolSpecificProperty, &[ProtocolTypeNvme.0 as u32, NVMeDataTypeLogPage.0 as u32, 2, 0, HEAD, 512, 0, 0, 0, 0], 8 + HEAD as usize + 512)?;
        health(b.get(8 + HEAD as usize..)?)
    }
    fn moved(&self) -> Option<(i64, i64)> {
        let (mut p, mut n) = (DISK_PERFORMANCE::default(), 0u32);
        unsafe { DeviceIoControl(self.0, IOCTL_DISK_PERFORMANCE, None, 0, Some(&mut p as *mut _ as _), size_of_val(&p) as u32, Some(&mut n), None).ok()? };
        Some((p.BytesRead, p.BytesWritten))
    }
}
/// It begins with warnings, then come the temperature in K, what is spare, and how much was used up, which can be more than all.
fn health(page: &[u8]) -> Option<(f32, f32)> {
    let kelvin = u16::from_le_bytes(page.get(1..3)?.try_into().ok()?) as f32;
    let used = *page.get(5)? as f32;
    (250.0..450.0).contains(&kelvin).then(|| (kelvin - 273.0, (100.0 - used).max(0.0) / 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_say_what_it_is() {
        assert_eq!(short("AMD Ryzen 7 9800X3D 8-Core Processor           "), "AMD Ryzen 7 9800X3D");
        assert_eq!(short("Intel(R) Core(TM) i7-11700 CPU @ 2.50GHz"), "Intel Core i7-11700");
        assert_eq!(short("NVIDIA GeForce RTX 5080"), "NVIDIA GeForce RTX 5080");
        assert_eq!(short(""), "");
    }
    #[test]
    fn a_drive_tells_how_much_is_left() {
        let mut page = [0u8; 512];
        assert_eq!(health(&page), None);
        (page[1], page[2], page[5]) = ((313u16 & 255) as u8, (313u16 >> 8) as u8, 9);
        assert_eq!(health(&page), Some((40.0, 0.91)));
        page[5] = 130;
        assert_eq!(health(&page), Some((40.0, 0.0)));
        assert_eq!(health(&page[..4]), None);
    }
    #[test]
    fn whatever_is_told_makes_sense() {
        let mut w = Watch::default();
        w.look();
        std::thread::sleep(Duration::from_millis(200));
        let i = w.look();
        println!("{i:?}");
        assert!(i.cores > 0 && i.clock.is_none_or(|c| (100.0..12_000.0).contains(&c)));
        assert!(i.gpu_memory.is_none_or(|(a, b)| a <= b));
        for d in &i.drives {
            assert!(d.free <= d.total && !d.letters.is_empty() && d.health.is_none_or(|h| (0.0..=1.0).contains(&h)));
        }
    }
}
