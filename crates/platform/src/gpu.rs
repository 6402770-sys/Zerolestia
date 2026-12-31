//! How busy the graphics card is, and how warm. The driver model of Windows says so to anybody who asks.
use std::time::Instant;
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::LUID;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Gpu {
    /// 0–1: its busiest engine, as in Task Manager.
    pub load: f32,
    /// In °C, if the driver tells.
    pub heat: Option<f32>,
}

struct Card {
    id: LUID,
    /// For how long each engine has been at work, in 100 ns.
    engines: Vec<i64>,
}
#[derive(Default)]
pub struct Watch {
    cards: Vec<Card>,
    at: Option<Instant>,
}

fn ask(id: LUID, what: D3DKMT_QUERYSTATISTICS_TYPE, engine: u32) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
    let mut q = D3DKMT_QUERYSTATISTICS { Type: what, AdapterLuid: id, ..Default::default() };
    q.Anonymous.QueryNode = D3DKMT_QUERYSTATISTICS_QUERY_NODE { NodeId: engine };
    // It is written to, whatever the declaration says.
    unsafe { D3DKMTQueryStatistics(&raw mut q).is_ok().then(|| std::ptr::read_volatile(&raw const q.QueryResult)) }
}
/// Every card, open. They have to be closed.
fn cards() -> Vec<D3DKMT_ADAPTERINFO> {
    let mut all = D3DKMT_ENUMADAPTERS2::default();
    unsafe {
        if D3DKMTEnumAdapters2(&mut all).is_err() || all.NumAdapters == 0 {
            return vec![];
        }
        let mut list = vec![D3DKMT_ADAPTERINFO::default(); all.NumAdapters as usize];
        all.pAdapters = list.as_mut_ptr();
        if D3DKMTEnumAdapters2(&mut all).is_err() {
            return vec![];
        }
        list.truncate(all.NumAdapters as usize);
        list
    }
}
fn heat(card: u32) -> Option<f32> {
    let mut p = D3DKMT_ADAPTER_PERFDATA::default();
    let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: card, Type: KMTQAITYPE_ADAPTERPERFDATA, pPrivateDriverData: &mut p as *mut _ as _, PrivateDriverDataSize: size_of_val(&p) as u32 };
    let told = unsafe { D3DKMTQueryAdapterInfo(&mut q).is_ok() };
    // In tenths of a degree.
    (told && (1..1500).contains(&p.Temperature)).then(|| p.Temperature as f32 / 10.0)
}

fn tell<T: Default>(card: u32, what: KMTQUERYADAPTERINFOTYPE) -> Option<T> {
    let mut p = T::default();
    let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: card, Type: what, pPrivateDriverData: &mut p as *mut _ as _, PrivateDriverDataSize: size_of::<T>() as u32 };
    unsafe { D3DKMTQueryAdapterInfo(&mut q).is_ok() }.then_some(p)
}
/// What the card with the most memory is called, and that memory: in use, and all.
pub fn card() -> Option<(String, Option<(u64, u64)>)> {
    let mut best: Option<(u64, u64, String)> = None;
    for c in cards() {
        let all = tell::<D3DKMT_SEGMENTSIZEINFO>(c.hAdapter, KMTQAITYPE_GETSEGMENTSIZE).map_or(0, |s| s.DedicatedVideoMemorySize);
        let name = tell::<D3DKMT_ADAPTERREGISTRYINFO>(c.hAdapter, KMTQAITYPE_ADAPTERREGISTRYINFO).map_or(String::new(), |n| crate::util::text(&n.AdapterString));
        unsafe {
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: c.hAdapter });
        }
        if best.as_ref().is_some_and(|b| b.1 >= all) {
            continue;
        }
        let parts = ask(c.AdapterLuid, D3DKMT_QUERYSTATISTICS_ADAPTER, 0).map_or(0, |r| unsafe { r.AdapterInformation.NbSegments }).min(32);
        // What it borrows from the computer is not its own.
        let own = (0..parts).filter_map(|n| ask(c.AdapterLuid, D3DKMT_QUERYSTATISTICS_SEGMENT, n)).map(|r| unsafe { r.SegmentInformation }).filter(|s| s.Aperture == 0);
        let used = own.map(|s| s.BytesResident).sum::<u64>();
        best = Some((used.min(all), all, name));
    }
    best.map(|(used, all, name)| (name, (all > 0).then_some((used, all))))
}

impl Watch {
    /// How it has been since the last time. `None`: there is no card, or nothing is known of it.
    pub fn look(&mut self) -> Option<Gpu> {
        let (now, was) = (Instant::now(), std::mem::take(&mut self.cards));
        let time = self.at.replace(now).map_or(0.0, |t| (now - t).as_secs_f64() * 1e7);
        let mut best: Option<Gpu> = None;
        for c in cards() {
            let engines = ask(c.AdapterLuid, D3DKMT_QUERYSTATISTICS_ADAPTER, 0).map_or(0, |r| unsafe { r.AdapterInformation.NodeCount }).min(64);
            let engines: Vec<i64> = (0..engines).filter_map(|n| Some(unsafe { ask(c.AdapterLuid, D3DKMT_QUERYSTATISTICS_NODE, n)?.NodeInformation.GlobalInformation.RunningTime })).collect();
            let heat = heat(c.hAdapter);
            unsafe {
                let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: c.hAdapter });
            }
            if engines.is_empty() {
                continue;
            }
            let old = was.iter().find(|w| w.id == c.AdapterLuid && w.engines.len() == engines.len());
            let work = old.map_or(0, |o| o.engines.iter().zip(&engines).map(|(a, b)| b - a).max().unwrap_or(0));
            let g = Gpu { load: if time > 0.0 { (work as f64 / time).clamp(0.0, 1.0) as f32 } else { 0.0 }, heat };
            // The one that has something to do; the picture Windows draws without a card is none.
            if best.is_none_or(|b| (g.heat.is_some(), g.load) > (b.heat.is_some(), b.load)) {
                best = Some(g);
            }
            self.cards.push(Card { id: c.AdapterLuid, engines });
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whatever_is_told_makes_sense() {
        let mut w = Watch::default();
        for _ in 0..3 {
            if let Some(g) = w.look() {
                println!("{g:?}, {} cards", w.cards.len());
                assert!((0.0..=1.0).contains(&g.load) && g.heat.is_none_or(|h| (0.0..150.0).contains(&h)));
            }
            std::thread::sleep(std::time::Duration::from_millis(120));
        }
    }
}
