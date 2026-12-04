mod routes;

use axum_autodoc::OpenApi;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Counting;
static CUR: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let c = CUR.fetch_add(l.size(), Relaxed) + l.size();
            PEAK.fetch_max(c, Relaxed);
            ALLOCS.fetch_add(1, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) };
        CUR.fetch_sub(l.size(), Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, l, n) };
        if !q.is_null() {
            if n > l.size() {
                let c = CUR.fetch_add(n - l.size(), Relaxed) + (n - l.size());
                PEAK.fetch_max(c, Relaxed);
            } else {
                CUR.fetch_sub(l.size() - n, Relaxed);
            }
            ALLOCS.fetch_add(1, Relaxed);
        }
        q
    }
}
#[global_allocator]
static A: Counting = Counting;

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

struct Mem { peak_delta: usize, retained: usize, allocs: usize }
fn measure<R>(f: impl FnOnce() -> R) -> (R, Mem) {
    let base = CUR.load(Relaxed);
    PEAK.store(base, Relaxed);
    let a0 = ALLOCS.load(Relaxed);
    let r = f();
    let m = Mem { peak_delta: PEAK.load(Relaxed) - base, retained: CUR.load(Relaxed).saturating_sub(base), allocs: ALLOCS.load(Relaxed) - a0 };
    (r, m)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let sizes: Vec<usize> = args.get(1).map_or(vec![10, 100, 1000], |s| s.split(',').map(|x| x.parse().unwrap()).collect());
    let reps: usize = args.get(2).map_or(7, |s| s.parse().unwrap());
    let nested_modes: Vec<bool> = match args.get(3).map(String::as_str) { Some("flat") => vec![false], Some("nested") => vec![true], _ => vec![false, true] };
    if std::env::var_os("DUMP").is_some() {
        let n = sizes[0];
        let api = routes::build(n, nested_modes[0]);
        let spec = serde_json::to_string_pretty(&api.document()).unwrap();
        std::fs::write(std::env::var("DUMP").unwrap() + ".json", spec).unwrap();
        let ts = std::env::var("DUMP").unwrap() + ".ts";
        let _ = routes::build(n, nested_modes[0]).openapi(OpenApi::new().export_ts(&ts).export_in_release(true)).try_finish(()).unwrap();
        return;
    }
    if std::env::var_os("DOCONLY").is_some() {
        for &nested in &nested_modes { for &n in &sizes {
            let mut d = vec![]; let mut b = vec![];
            for _ in 0..reps { let t = Instant::now(); let api = routes::build(n, nested); b.push(ms(t)); let t = Instant::now(); let doc = api.document(); d.push(ms(t)); drop(doc); }
            println!("{},{n},build {:.2},document {:.2}", if nested {"nested"} else {"flat"}, median(b), median(d));
        }}
        return;
    }
    let tmp = std::env::temp_dir().join("autodoc-bench-client.ts");
    let tmp = tmp.to_str().unwrap().to_string();
    println!("mode,n,build_ms,document_ms,finish_noclient_ms,finish_default_ms,finish_export_ts_ms,spec_bytes,components,paths,finish_default_peak_kib,finish_default_retained_kib,finish_default_allocs,document_peak_kib,router_kib");
    for &nested in &nested_modes {
        for &n in &sizes {
            let (mut b, mut d, mut f0, mut f1, mut f2) = (vec![], vec![], vec![], vec![], vec![]);
            let mut info = (0, 0, 0);
            let (mut fmem, mut dmem, mut rkib) = (None, None, 0);
            for _ in 0..reps {
                let t = Instant::now();
                let (api, rm) = measure(|| routes::build(n, nested));
                b.push(ms(t));
                rkib = rm.retained / 1024;
                let t = Instant::now();
                let (doc, dm) = measure(|| api.document());
                d.push(ms(t));
                let spec = serde_json::to_string_pretty(&doc).unwrap();
                info = (spec.len(), doc.components.schemas.len(), doc.paths.len());
                drop(doc);
                dmem = Some(dm);
                drop(api);

                let api = routes::build(n, nested).openapi(OpenApi::new().client_path(None));
                let t = Instant::now();
                let r = api.finish(());
                f0.push(ms(t));
                drop(r);

                let before = CUR.load(Relaxed);
                let api = routes::build(n, nested);
                let t = Instant::now();
                let (r, mut fm) = measure(|| api.finish(()));
                fm.retained = CUR.load(Relaxed).saturating_sub(before);
                f1.push(ms(t));
                fmem = Some(fm);
                drop(r);

                let api = routes::build(n, nested).openapi(OpenApi::new().export_ts(&tmp).export_in_release(true));
                let t = Instant::now();
                let r = api.finish(());
                f2.push(ms(t));
                drop(r);
            }
            let fm = fmem.unwrap();
            let dm = dmem.unwrap();
            println!(
                "{},{n},{:.2},{:.2},{:.2},{:.2},{:.2},{},{},{},{},{},{},{},{}",
                if nested { "nested" } else { "flat" },
                median(b), median(d), median(f0), median(f1), median(f2),
                info.0, info.1, info.2,
                fm.peak_delta / 1024, fm.retained / 1024, fm.allocs, dm.peak_delta / 1024, rkib
            );
        }
    }
}
