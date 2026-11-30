//! Захват экрана на Wayland: системный портал даёт поток PipeWire, кадры уходят в FFmpeg.
use ashpd::desktop::screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType};
use ashpd::desktop::PersistMode;
use blsr_core::{Error, FrameSink};
use pipewire as pw;
use pw::spa;
use spa::param::video::{VideoFormat, VideoInfoRaw};
use std::io::Write;
use std::os::fd::OwnedFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Frame {
    width: u32,
    height: u32,
    pixel_format: &'static str,
    data: Vec<u8>,
}

pub struct Capture {
    pub width: u32,
    pub height: u32,
    pub pixel_format: String,
    frame: Arc<Mutex<Frame>>,
    stop: Arc<AtomicBool>,
    quit: pw::channel::Sender<()>,
    // Сессия портала должна жить, пока идёт захват.
    session: ashpd::desktop::Session<Screencast>,
}

fn portal_error(e: impl std::fmt::Display) -> Error {
    Error::new("portal", e)
}

impl Capture {
    /// Открывает системное окно выбора экрана и ждёт первый кадр.
    pub async fn open(cursor: bool) -> Result<Self, Error> {
        let proxy = Screencast::new().await.map_err(portal_error)?;
        let session = proxy.create_session(Default::default()).await.map_err(portal_error)?;
        let options = SelectSourcesOptions::default()
            .set_cursor_mode(if cursor { CursorMode::EMBEDDED } else { CursorMode::HIDDEN })
            .set_sources(SourceType::MONITOR | SourceType::WINDOW)
            .set_multiple(false)
            .set_persist_mode(PersistMode::DoNot);
        proxy.select_sources(&session, options).await.map_err(portal_error)?;
        let streams = proxy.start(&session, None, Default::default()).await.map_err(portal_error)?.response().map_err(portal_error)?;
        let node = streams.streams().first().ok_or_else(|| portal_error("no stream"))?.pipe_wire_node_id();
        let fd = proxy.open_pipe_wire_remote(&session, Default::default()).await.map_err(portal_error)?;

        let frame: Arc<Mutex<Frame>> = Arc::default();
        let (quit, quit_rx) = pw::channel::channel();
        let (failed_tx, failed) = mpsc::channel();
        let shared = frame.clone();
        thread::spawn(move || {
            if let Err(e) = pipewire_loop(fd, node, shared, quit_rx) {
                let _ = failed_tx.send(e.to_string());
            }
        });

        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            {
                let f = frame.lock().unwrap_or_else(|e| e.into_inner());
                if !f.data.is_empty() {
                    let (width, height, pixel_format) = (f.width, f.height, f.pixel_format.to_string());
                    drop(f);
                    return Ok(Self { width, height, pixel_format, frame, stop: Arc::default(), quit, session });
                }
            }
            if let Ok(e) = failed.try_recv() {
                return Err(portal_error(e));
            }
            if Instant::now() > deadline {
                let _ = quit.send(());
                return Err(portal_error("no frames"));
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Пишет последний кадр с постоянной частотой, даже если картинка не менялась.
    pub fn feed(&self, sink: FrameSink, fps: u32) {
        let (frame, stop) = (self.frame.clone(), self.stop.clone());
        let (width, height) = (self.width, self.height);
        thread::spawn(move || {
            let step = Duration::from_secs(1) / fps.max(1);
            let mut next = Instant::now();
            while !stop.load(Ordering::Relaxed) {
                let data = {
                    let f = frame.lock().unwrap_or_else(|e| e.into_inner());
                    // Кадр другого размера пропускаем: FFmpeg ждёт прежние стороны.
                    (f.width == width && f.height == height).then(|| f.data.clone())
                };
                if let (Some(data), Some(pipe)) = (data, sink.lock().unwrap_or_else(|e| e.into_inner()).as_mut()) {
                    let _ = pipe.write_all(&data);
                }
                next += step;
                match next.checked_duration_since(Instant::now()) {
                    Some(wait) => thread::sleep(wait),
                    None => next = Instant::now(),
                }
            }
        });
    }

    pub async fn close(self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.quit.send(());
        let _ = self.session.close().await;
    }
}

struct State {
    format: VideoInfoRaw,
    frame: Arc<Mutex<Frame>>,
}

fn pipewire_loop(fd: OwnedFd, node: u32, frame: Arc<Mutex<Frame>>, quit: pw::channel::Receiver<()>) -> Result<(), pw::Error> {
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let core = context.connect_fd_rc(fd, None)?;
    let handle = mainloop.clone();
    let _quit = quit.attach(mainloop.loop_(), move |_| handle.quit());

    let stream = pw::stream::StreamBox::new(&core, "blScreenRecorder", pw::properties::properties! {
        *pw::keys::MEDIA_TYPE => "Video",
        *pw::keys::MEDIA_CATEGORY => "Capture",
        *pw::keys::MEDIA_ROLE => "Screen",
    })?;

    let _listener = stream
        .add_local_listener_with_user_data(State { format: Default::default(), frame })
        .param_changed(|_, state, id, param| {
            if let Some(param) = param {
                if id == spa::param::ParamType::Format.as_raw() {
                    let _ = state.format.parse(param);
                }
            }
        })
        .process(|stream, state| {
            let Some(mut buffer) = stream.dequeue_buffer() else { return };
            let Some(data) = buffer.datas_mut().first_mut() else { return };
            let (offset, size, stride) = {
                let c = data.chunk();
                (c.offset() as usize, c.size() as usize, c.stride().max(0) as usize)
            };
            let pixel_format = match state.format.format() {
                VideoFormat::BGRx => "bgr0",
                VideoFormat::BGRA => "bgra",
                VideoFormat::RGBx => "rgb0",
                VideoFormat::RGBA => "rgba",
                _ => return,
            };
            let (width, height) = (state.format.size().width, state.format.size().height);
            let row = width as usize * 4;
            let stride = if stride == 0 { row } else { stride };
            let Some(bytes) = data.data() else { return };
            if size == 0 || row == 0 || stride < row || offset + stride * (height as usize).saturating_sub(1) + row > bytes.len() {
                return;
            }
            let mut f = state.frame.lock().unwrap_or_else(|e| e.into_inner());
            f.width = width;
            f.height = height;
            f.pixel_format = pixel_format;
            f.data.clear();
            for y in 0..height as usize {
                let start = offset + y * stride;
                f.data.extend_from_slice(&bytes[start..start + row]);
            }
        })
        .register()?;

    let object = spa::pod::object!(
        spa::utils::SpaTypes::ObjectParamFormat,
        spa::param::ParamType::EnumFormat,
        spa::pod::property!(spa::param::format::FormatProperties::MediaType, Id, spa::param::format::MediaType::Video),
        spa::pod::property!(spa::param::format::FormatProperties::MediaSubtype, Id, spa::param::format::MediaSubtype::Raw),
        spa::pod::property!(spa::param::format::FormatProperties::VideoFormat, Choice, Enum, Id,
            VideoFormat::BGRx, VideoFormat::BGRx, VideoFormat::BGRA, VideoFormat::RGBx, VideoFormat::RGBA),
        spa::pod::property!(spa::param::format::FormatProperties::VideoSize, Choice, Range, Rectangle,
            spa::utils::Rectangle { width: 1920, height: 1080 },
            spa::utils::Rectangle { width: 1, height: 1 },
            spa::utils::Rectangle { width: 8192, height: 8192 }),
        spa::pod::property!(spa::param::format::FormatProperties::VideoFramerate, Choice, Range, Fraction,
            spa::utils::Fraction { num: 60, denom: 1 },
            spa::utils::Fraction { num: 0, denom: 1 },
            spa::utils::Fraction { num: 240, denom: 1 }),
    );
    let values = spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &spa::pod::Value::Object(object))
        .map_err(|_| pw::Error::CreationFailed)?
        .0
        .into_inner();
    let mut params = [spa::pod::Pod::from_bytes(&values).ok_or(pw::Error::CreationFailed)?];
    stream.connect(spa::utils::Direction::Input, Some(node), pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS, &mut params)?;
    mainloop.run();
    Ok(())
}
