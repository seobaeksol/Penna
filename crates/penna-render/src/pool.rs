use std::collections::HashSet;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::cache::RenderCache;
use crate::image_decode::decode_image_bytes;
use crate::math::{MathRenderSpec, MathRenderer};
use crate::mermaid::render_mermaid_rgba;
use crate::svg::SvgRasterizer;
use crate::types::{RenderAssetKey, RenderError, RenderOutcome, RgbaImage};

/// Work payload dispatched to `penna-render` background threads (`TECH-02` Section 4).
#[derive(Debug, Clone)]
pub enum RenderRequest {
    /// Mermaid diagram source text.
    Mermaid {
        /// Raw Mermaid syntax.
        source: String,
    },
    /// LaTeX expression.
    Math {
        /// Raw LaTeX expression without delimiters.
        latex: String,
        /// `true` for block display math, `false` for inline math.
        display: bool,
        /// Base point size.
        font_size_pt: i64,
    },
    /// Local raster or SVG image bytes.
    ImageBytes {
        /// Raw file bytes.
        bytes: Vec<u8>,
        /// `true` for `.svg`, `false` for PNG/JPEG/WEBP/GIF.
        is_svg: bool,
        /// `true` for lightbox full resolution; `false` for inline downsampled width.
        full_resolution: bool,
    },
}

/// Completion event emitted by background worker threads.
#[derive(Debug, Clone)]
pub struct RenderEvent {
    /// Cache key identifying the completed render request.
    pub key: RenderAssetKey,
    /// Rasterized RGBA image or graceful source fallback.
    pub outcome: RenderOutcome,
}

struct RenderJob {
    key: RenderAssetKey,
    request: RenderRequest,
}

/// Asynchronous background worker pool backed by a memory-bounded LRU cache (`TECH-02`).
#[derive(Debug)]
pub struct RenderWorkerPool {
    cache: Arc<Mutex<RenderCache>>,
    in_flight: Arc<Mutex<HashSet<RenderAssetKey>>>,
    job_tx: Option<mpsc::Sender<RenderJob>>,
    event_rx: mpsc::Receiver<RenderEvent>,
    workers: Vec<JoinHandle<()>>,
}

impl RenderWorkerPool {
    /// Spawns `worker_count` background threads sharing a `max_cache_bytes` LRU cache.
    pub fn new(worker_count: usize, max_cache_bytes: usize) -> Self {
        let count = worker_count.clamp(1, 8);
        let cache = Arc::new(Mutex::new(RenderCache::new(max_cache_bytes)));
        let in_flight = Arc::new(Mutex::new(HashSet::new()));
        let (job_tx, job_rx) = mpsc::channel::<RenderJob>();
        let job_rx = Arc::new(Mutex::new(job_rx));
        let (event_tx, event_rx) = mpsc::channel::<RenderEvent>();

        let rasterizer = Arc::new(SvgRasterizer::new());
        let math_renderer = Arc::new(MathRenderer::new());

        let mut workers = Vec::with_capacity(count);
        for idx in 0..count {
            let rx = Arc::clone(&job_rx);
            let tx = event_tx.clone();
            let cache_ref = Arc::clone(&cache);
            let flight_ref = Arc::clone(&in_flight);
            let rast = Arc::clone(&rasterizer);
            let math = Arc::clone(&math_renderer);

            let builder = thread::Builder::new().name(format!("penna-render-{idx}"));
            let handle = builder.spawn(move || {
                worker_loop(&rx, &tx, &cache_ref, &flight_ref, &rast, &math);
            });
            if let Ok(h) = handle {
                workers.push(h);
            }
        }

        Self {
            cache,
            in_flight,
            job_tx: Some(job_tx),
            event_rx,
            workers,
        }
    }

    /// Synchronously checks the LRU cache for an already-rasterized asset (`< 2 ms`).
    pub fn get_cached(&self, key: &RenderAssetKey) -> Option<Arc<RgbaImage>> {
        let Ok(mut guard) = self.cache.lock() else {
            return None;
        };
        guard.get(key)
    }

    /// Returns a cached bitmap immediately if present, or queues background rendering.
    ///
    /// Deduplicates identical in-flight keys.
    pub fn submit(&self, key: RenderAssetKey, request: RenderRequest) -> Option<Arc<RgbaImage>> {
        if let Some(hit) = self.get_cached(&key) {
            return Some(hit);
        }

        if let Ok(mut flight) = self.in_flight.lock()
            && !flight.insert(key)
        {
            return None;
        }

        if let Some(tx) = &self.job_tx
            && tx.send(RenderJob { key, request }).is_err()
            && let Ok(mut flight) = self.in_flight.lock()
        {
            flight.remove(&key);
        }
        None
    }

    /// Non-blocking poll for completed background renders.
    pub fn try_recv(&self) -> Option<RenderEvent> {
        self.event_rx.try_recv().ok()
    }

    /// Waits up to `timeout` for the next completed background render event.
    pub fn recv_timeout(&self, timeout: Duration) -> Option<RenderEvent> {
        self.event_rx.recv_timeout(timeout).ok()
    }
}

impl Drop for RenderWorkerPool {
    fn drop(&mut self) {
        self.job_tx.take();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

fn worker_loop(
    job_rx: &Arc<Mutex<mpsc::Receiver<RenderJob>>>,
    event_tx: &mpsc::Sender<RenderEvent>,
    cache: &Arc<Mutex<RenderCache>>,
    in_flight: &Arc<Mutex<HashSet<RenderAssetKey>>>,
    rasterizer: &SvgRasterizer,
    math_renderer: &MathRenderer,
) {
    loop {
        let next_job = {
            let Ok(guard) = job_rx.lock() else {
                break;
            };
            guard.recv().ok()
        };

        let Some(job) = next_job else {
            break;
        };

        let outcome = execute_job(&job.key, &job.request, rasterizer, math_renderer);
        if let RenderOutcome::Ready(ref img) = outcome
            && let Ok(mut guard) = cache.lock()
        {
            guard.insert(job.key, Arc::clone(img));
        }

        if let Ok(mut flight) = in_flight.lock() {
            flight.remove(&job.key);
        }

        let _ = event_tx.send(RenderEvent {
            key: job.key,
            outcome,
        });
    }
}

fn execute_job(
    key: &RenderAssetKey,
    request: &RenderRequest,
    rasterizer: &SvgRasterizer,
    math_renderer: &MathRenderer,
) -> RenderOutcome {
    let scale = f32::from(key.scale_x100) / 100.0;
    let res: Result<RgbaImage, RenderError> = match request {
        RenderRequest::Mermaid { source } => render_mermaid_rgba(
            rasterizer,
            source,
            key.theme_variant,
            scale,
            key.max_width_px,
        ),
        RenderRequest::Math {
            latex,
            display,
            font_size_pt,
        } => math_renderer.render_latex_rgba(
            rasterizer,
            latex,
            MathRenderSpec {
                display: *display,
                theme: key.theme_variant,
                font_size_pt: *font_size_pt,
                scale_factor: scale,
                max_width_px: key.max_width_px,
            },
        ),
        RenderRequest::ImageBytes {
            bytes,
            is_svg,
            full_resolution,
        } => decode_image_bytes(
            bytes,
            *is_svg,
            rasterizer,
            key.max_width_px,
            scale,
            *full_resolution,
        ),
    };

    match res {
        Ok(img) => RenderOutcome::Ready(Arc::new(img)),
        Err(err) => {
            let raw_source = match request {
                RenderRequest::Mermaid { source } => source.clone(),
                RenderRequest::Math { latex, .. } => latex.clone(),
                RenderRequest::ImageBytes { .. } => String::new(),
            };
            RenderOutcome::Fallback {
                reason: err.to_string(),
                raw_source,
            }
        }
    }
}
