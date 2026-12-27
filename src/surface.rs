//! Decoded pictures that stay where the decoder put them.
//!
//! A hardware decoder writes its pictures into buffers it owns — memory
//! a display or a graphics processor can usually read as it is. A
//! [`VideoFrame`] can only hold bytes, so handing such a picture on as
//! one means copying it out of the decoder's buffer, even when the
//! consumer would have been able to use the buffer itself. A
//! [`SurfaceFrame`] hands on the buffer instead: an opaque,
//! reference-counted handle with a tag saying what kind of handle it
//! is, and a way to read the picture back into a `VideoFrame` for
//! whoever needs the bytes after all.
//!
//! This module names the **general mechanism** only. It knows nothing
//! about any platform: a kind is a name ([`SurfaceKind`]), a handle is
//! a pointer-sized value whose meaning the kind defines, and all the
//! platform code lives with whoever created the surface (a hardware
//! bridge crate) and whoever binds it (a renderer). A `CVPixelBuffer`
//! handed out by a VideoToolbox bridge is one example of a handle kind;
//! a VA-API surface id, a Vulkan image or a DMA-BUF descriptor would be
//! others.
//!
//! # Opt-in: only a consumer that asked ever sees one
//!
//! Production is strictly opt-in. A consumer that can use surfaces
//! lists the kinds it takes, in order of preference, in
//! [`CodecParameters::accepted_surfaces`](crate::CodecParameters::accepted_surfaces)
//! of the parameters it builds the decoder from. The list is empty by
//! default, and a decoder **never** returns a
//! [`Frame::Surface`](crate::Frame::Surface) of a kind that is not in
//! it — so code that never asked (every existing caller, and every
//! crate that matches on [`Frame`](crate::Frame) and skips the kinds it
//! does not know) sees exactly the frames it saw before. A decoder
//! that does not know a listed kind ignores it and returns ordinary
//! [`Frame::Video`](crate::Frame::Video) frames; asking is never an
//! error.
//!
//! A consumer that asked must still accept `Frame::Video` (the decoder
//! may not support surfaces, or may fall back for one stream), and can
//! always turn whatever it got into bytes with
//! [`Frame::into_video_frame`](crate::Frame::into_video_frame) /
//! [`Frame::to_video_frame`](crate::Frame::to_video_frame).
//!
//! # Nothing per frame
//!
//! A surface frame carries a timestamp and the handle, nothing else.
//! Everything that describes the stream — picture size, pixel format,
//! colour signal — stays where it is for every other frame kind: on
//! the stream, answered by
//! [`Decoder::output_params`](crate::Decoder::output_params), and
//! re-stated only when it changes
//! ([`Frame::StreamParams`](crate::Frame::StreamParams)). Those
//! parameters describe the picture [`SurfaceFrame::to_video_frame`]
//! reads back, which is the picture the decoder would have returned as
//! `Frame::Video` had nobody asked for surfaces.
//!
//! # A held surface pins a decoder buffer
//!
//! While any clone of a [`SurfaceFrame`] is alive, the buffer behind it
//! cannot be reused by the decoder. Decoders draw their output buffers
//! from a pool that is finite, or that grows without bound — either
//! way, holding many surfaces costs decoder memory (a 4K 10-bit picture
//! is about 25 MB), and a pool that is finite may stall the decoder
//! until one is released. Consumers therefore keep their queues of
//! surfaces **bounded** and short — a few pictures of look-ahead, not a
//! buffer of seconds — and count them in whatever memory accounting
//! they do ([`SurfaceFrame::pinned_bytes`] is the creator's estimate of
//! what one pins). Dropping the last clone releases the buffer, exactly
//! once.

use std::any::Any;
use std::ffi::c_void;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use crate::error::Result;
use crate::frame::VideoFrame;

/// The name of a kind of surface handle — what
/// [`SurfaceFrame::raw_handle`] points at and how it may be used.
///
/// A kind is defined by the crate that creates such surfaces (a
/// hardware bridge), which documents the handle's type and ownership
/// rules next to the constant it exports. Names are lower-case ASCII
/// with dashes, after the platform object (`"cv-pixel-buffer"` for a
/// CoreVideo `CVPixelBufferRef`, say). Two kinds are the same when
/// their names are equal, so a consumer can ask for a kind by name
/// without depending on the crate that produces it.
///
/// ```
/// # use oxideav_core::SurfaceKind;
/// const MINE: SurfaceKind = SurfaceKind::new("cv-pixel-buffer");
/// assert_eq!(MINE, SurfaceKind::new("cv-pixel-buffer"));
/// assert_eq!(MINE.as_str(), "cv-pixel-buffer");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SurfaceKind(&'static str);

impl SurfaceKind {
    /// The kind named `name`.
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// The kind's name.
    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl std::fmt::Display for SurfaceKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// The buffer behind a [`SurfaceFrame`], implemented by whoever
/// creates surfaces (a hardware bridge crate).
///
/// The implementing type owns one reference to the platform buffer and
/// gives it up in its `Drop` — the only place it is released. A
/// [`SurfaceFrame`] shares the value through an [`Arc`], so however
/// many clones of the frame exist, the buffer is released exactly once,
/// when the last one goes.
///
/// `Send + Sync` because frames cross threads (decode stage → queue →
/// presenting thread) and clones may be read concurrently: every
/// method takes `&self` and must be callable from any thread, including
/// two at once.
pub trait SurfaceBuffer: Send + Sync + 'static {
    /// What kind of handle [`raw_handle`](Self::raw_handle) is.
    fn kind(&self) -> SurfaceKind;

    /// The platform handle, **borrowed**: valid for as long as this
    /// value is alive, and still owned by it. Its type and the rules
    /// for using it are those the [`kind`](Self::kind) defines; a
    /// consumer that needs the buffer beyond the surface's lifetime
    /// takes its own reference with the platform's retain call. For
    /// kinds whose handle is an integer id rather than a pointer, the
    /// id is carried in the pointer's value.
    fn raw_handle(&self) -> *mut c_void;

    /// Read the picture back into memory: the planes the decoder would
    /// have returned as [`Frame::Video`](crate::Frame::Video) had no
    /// surface been asked for — the layout and size the stream's
    /// parameters state, tightly packed. The timestamp is left `None`
    /// ([`SurfaceFrame::to_video_frame`] fills it in). May be called
    /// any number of times, and leaves the surface usable.
    fn read_back(&self) -> Result<VideoFrame>;

    /// An estimate of the decoder memory this surface keeps from being
    /// reused, in bytes, for the queue accounting of whoever holds it.
    /// `0` — the default — when the creator cannot tell.
    fn pinned_bytes(&self) -> usize {
        0
    }

    /// The value as [`Any`], so a consumer that links the creating
    /// crate can get at the concrete type
    /// ([`SurfaceFrame::downcast_ref`]) for what the kind's raw handle
    /// alone does not tell. Implement as `self`.
    fn as_any(&self) -> &dyn Any;
}

/// One decoded picture left in the decoder's own buffer: a presentation
/// timestamp and a shared, reference-counted handle to the buffer. See
/// the [module docs](self) for the contract — who gets one (only a
/// consumer that asked), what describes it (the stream's parameters)
/// and what holding it costs (a decoder buffer).
///
/// Cloning is cheap and shares the buffer; the buffer is released when
/// the last clone is dropped.
///
/// ```
/// # use std::any::Any;
/// # use std::ffi::c_void;
/// # use oxideav_core::{Frame, Result, SurfaceBuffer, SurfaceFrame, SurfaceKind};
/// # use oxideav_core::{VideoFrame, VideoPlane};
/// const KIND: SurfaceKind = SurfaceKind::new("example-buffer");
///
/// /// A creator's buffer type (a real one wraps a platform object and
/// /// releases it in `Drop`).
/// struct Buffer(Vec<u8>);
///
/// impl SurfaceBuffer for Buffer {
///     fn kind(&self) -> SurfaceKind {
///         KIND
///     }
///     fn raw_handle(&self) -> *mut c_void {
///         self.0.as_ptr() as *mut c_void
///     }
///     fn read_back(&self) -> Result<VideoFrame> {
///         Ok(VideoFrame {
///             pts: None,
///             planes: vec![VideoPlane { stride: 2, data: self.0.clone() }],
///         })
///     }
///     fn as_any(&self) -> &dyn Any {
///         self
///     }
/// }
///
/// // The decoder side: only because the consumer listed `KIND`.
/// let frame = Frame::Surface(SurfaceFrame::new(Buffer(vec![1, 2, 3, 4])).with_pts(Some(7)));
///
/// // A consumer that needs bytes, whatever kind of frame it holds.
/// let picture = frame.into_video_frame()?.expect("a picture");
/// assert_eq!(picture.pts, Some(7));
/// assert_eq!(picture.planes[0].data, [1, 2, 3, 4]);
/// # Ok::<(), oxideav_core::Error>(())
/// ```
pub struct SurfaceFrame {
    /// Presentation timestamp in the stream's time base; `None` if
    /// unknown.
    pub pts: Option<i64>,
    /// The shared buffer. A surface is an opaque handle: nothing of its
    /// state is observable through a frame beyond what `SurfaceBuffer`
    /// exposes, which is why holding one does not make `Frame` lose the
    /// unwind-safety markers it always had.
    buffer: AssertUnwindSafe<Arc<dyn SurfaceBuffer>>,
}

impl Clone for SurfaceFrame {
    fn clone(&self) -> Self {
        Self {
            pts: self.pts,
            buffer: AssertUnwindSafe(Arc::clone(&self.buffer)),
        }
    }
}

impl SurfaceFrame {
    /// A surface frame owning `buffer`, without a timestamp.
    pub fn new<B: SurfaceBuffer>(buffer: B) -> Self {
        Self::from_shared(Arc::new(buffer))
    }

    /// A surface frame sharing an already reference-counted buffer,
    /// without a timestamp.
    pub fn from_shared(buffer: Arc<dyn SurfaceBuffer>) -> Self {
        Self {
            pts: None,
            buffer: AssertUnwindSafe(buffer),
        }
    }

    /// Builder: set the presentation timestamp.
    pub fn with_pts(mut self, pts: Option<i64>) -> Self {
        self.pts = pts;
        self
    }

    /// What kind of handle this surface carries.
    pub fn kind(&self) -> SurfaceKind {
        self.buffer.kind()
    }

    /// The platform handle, borrowed for as long as this frame (or any
    /// clone of it) is alive. See [`SurfaceBuffer::raw_handle`].
    pub fn raw_handle(&self) -> *mut c_void {
        self.buffer.raw_handle()
    }

    /// Read the picture back into an ordinary [`VideoFrame`] with this
    /// frame's timestamp — one full copy of the picture, the same bytes
    /// the decoder would have returned as
    /// [`Frame::Video`](crate::Frame::Video). The surface stays usable.
    pub fn to_video_frame(&self) -> Result<VideoFrame> {
        let mut frame = self.buffer.read_back()?;
        frame.pts = self.pts;
        Ok(frame)
    }

    /// The creator's estimate of the decoder memory this surface pins,
    /// in bytes (`0` when unknown). See [`SurfaceBuffer::pinned_bytes`].
    pub fn pinned_bytes(&self) -> usize {
        self.buffer.pinned_bytes()
    }

    /// The shared buffer itself.
    pub fn buffer(&self) -> &Arc<dyn SurfaceBuffer> {
        &self.buffer
    }

    /// The buffer as the creator's concrete type `B`, or `None` when it
    /// is something else.
    pub fn downcast_ref<B: SurfaceBuffer>(&self) -> Option<&B> {
        self.buffer.as_any().downcast_ref::<B>()
    }
}

impl std::fmt::Debug for SurfaceFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SurfaceFrame")
            .field("pts", &self.pts)
            .field("kind", &self.kind().as_str())
            .field("handle", &self.raw_handle())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, Frame, VideoPlane};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const KIND: SurfaceKind = SurfaceKind::new("test-buffer");

    /// A stand-in for a decoder buffer: counts read-backs and releases.
    struct Mock {
        bytes: Vec<u8>,
        reads: Arc<AtomicUsize>,
        releases: Arc<AtomicUsize>,
        fail: bool,
    }

    impl Drop for Mock {
        fn drop(&mut self) {
            self.releases.fetch_add(1, Ordering::SeqCst);
        }
    }

    impl SurfaceBuffer for Mock {
        fn kind(&self) -> SurfaceKind {
            KIND
        }
        fn raw_handle(&self) -> *mut c_void {
            self.bytes.as_ptr() as *mut c_void
        }
        fn read_back(&self) -> Result<VideoFrame> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            if self.fail {
                return Err(Error::other("buffer is gone"));
            }
            Ok(VideoFrame {
                pts: None,
                planes: vec![VideoPlane {
                    stride: 2,
                    data: self.bytes.clone(),
                }],
            })
        }
        fn pinned_bytes(&self) -> usize {
            self.bytes.len()
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    fn mock(fail: bool) -> (SurfaceFrame, Arc<AtomicUsize>, Arc<AtomicUsize>) {
        let reads = Arc::new(AtomicUsize::new(0));
        let releases = Arc::new(AtomicUsize::new(0));
        let s = SurfaceFrame::new(Mock {
            bytes: vec![9, 8, 7, 6],
            reads: reads.clone(),
            releases: releases.clone(),
            fail,
        });
        (s, reads, releases)
    }

    #[test]
    fn kinds_compare_by_name() {
        let other_crate = SurfaceKind::new("test-buffer");
        assert_eq!(KIND, other_crate);
        assert_ne!(KIND, SurfaceKind::new("other-buffer"));
        assert_eq!(KIND.to_string(), "test-buffer");
    }

    #[test]
    fn the_buffer_is_released_exactly_once_whatever_the_clones() {
        let (s, _, releases) = mock(false);
        let a = s.clone();
        let b = Frame::Surface(s.clone());
        let c = b.clone();
        drop(s);
        drop(a);
        drop(b);
        assert_eq!(releases.load(Ordering::SeqCst), 0, "a clone is alive");
        drop(c);
        assert_eq!(releases.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn released_once_when_dropped_on_another_thread() {
        let (s, _, releases) = mock(false);
        let t = s.clone();
        std::thread::spawn(move || drop(t)).join().unwrap();
        assert_eq!(releases.load(Ordering::SeqCst), 0);
        drop(s);
        assert_eq!(releases.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn readback_carries_the_timestamp_and_leaves_the_surface_usable() {
        let (s, reads, releases) = mock(false);
        let s = s.with_pts(Some(42));
        let v = s.to_video_frame().unwrap();
        assert_eq!(v.pts, Some(42));
        assert_eq!(v.planes[0].data, [9, 8, 7, 6]);
        let again = s.to_video_frame().unwrap();
        assert_eq!(again.planes[0].data, v.planes[0].data);
        assert_eq!(reads.load(Ordering::SeqCst), 2);
        assert_eq!(releases.load(Ordering::SeqCst), 0);
        assert_eq!(s.pinned_bytes(), 4);
        assert_eq!(s.kind(), KIND);
        assert!(!s.raw_handle().is_null());
    }

    #[test]
    fn downcast_reaches_the_creators_type_only() {
        struct Other;
        impl SurfaceBuffer for Other {
            fn kind(&self) -> SurfaceKind {
                KIND
            }
            fn raw_handle(&self) -> *mut c_void {
                std::ptr::null_mut()
            }
            fn read_back(&self) -> Result<VideoFrame> {
                Err(Error::unsupported("no read-back"))
            }
            fn as_any(&self) -> &dyn Any {
                self
            }
        }
        let (s, _, _) = mock(false);
        assert!(s.downcast_ref::<Mock>().is_some());
        assert!(s.downcast_ref::<Other>().is_none());
        assert_eq!(SurfaceFrame::new(Other).pinned_bytes(), 0);
    }

    #[test]
    fn frame_helpers_turn_any_picture_into_bytes() {
        let (s, reads, _) = mock(false);
        let frame = Frame::Surface(s.with_pts(Some(3)));
        assert_eq!(frame.pts(), Some(3));
        assert!(frame.is_surface());
        // By reference: a copy for a surface …
        let v = frame.to_video_frame().unwrap().expect("a picture");
        assert_eq!(v.pts, Some(3));
        assert_eq!(reads.load(Ordering::SeqCst), 1);
        // … and by value.
        let v = frame.into_video_frame().unwrap().expect("a picture");
        assert_eq!(v.planes[0].data, [9, 8, 7, 6]);

        // A memory frame is lent / moved, never copied.
        let mem = Frame::Video(VideoFrame {
            pts: Some(1),
            planes: vec![VideoPlane {
                stride: 1,
                data: vec![5],
            }],
        });
        let ptr = match &mem {
            Frame::Video(v) => v.planes[0].data.as_ptr(),
            _ => unreachable!(),
        };
        let lent = mem.to_video_frame().unwrap().unwrap();
        assert!(matches!(lent, std::borrow::Cow::Borrowed(_)));
        assert_eq!(lent.planes[0].data.as_ptr(), ptr);
        let moved = mem.into_video_frame().unwrap().unwrap();
        assert_eq!(moved.planes[0].data.as_ptr(), ptr);

        // Not a picture at all.
        let audio = Frame::Audio(crate::AudioFrame {
            samples: 0,
            pts: None,
            data: Vec::new(),
        });
        assert!(audio.to_video_frame().unwrap().is_none());
        assert!(audio.into_video_frame().unwrap().is_none());
    }

    #[test]
    fn a_failed_readback_is_an_error_not_a_lost_picture() {
        let (s, _, _) = mock(true);
        assert!(s.to_video_frame().is_err());
        assert!(Frame::Surface(s).into_video_frame().is_err());
    }

    #[test]
    fn nobody_asks_by_default_and_the_request_survives_a_merge() {
        use crate::{CodecId, CodecParameters};
        for p in [
            CodecParameters::video(CodecId::new("x")),
            CodecParameters::audio(CodecId::new("x")),
            CodecParameters::subtitle(CodecId::new("x")),
            CodecParameters::data(CodecId::new("x")),
        ] {
            assert!(p.accepted_surfaces.is_empty());
            assert!(!p.accepts_surface(KIND));
        }
        let mut asked = CodecParameters::video(CodecId::new("x"))
            .with_accepted_surfaces([KIND, SurfaceKind::new("other-buffer")]);
        assert!(asked.accepts_surface(KIND));
        assert!(!asked.accepts_surface(SurfaceKind::new("third")));
        // A decoder's answer never carries, and never clears, the
        // consumer's request.
        let mut decoded = CodecParameters::video(CodecId::new("x"));
        decoded.width = Some(4);
        assert!(asked.merge_output_params(&decoded));
        assert_eq!(asked.accepted_surfaces.len(), 2);
        // Nor is it part of what makes two streams "the same".
        assert!(CodecParameters::video(CodecId::new("x")).matches_core(
            &CodecParameters::video(CodecId::new("x")).with_accepted_surfaces([KIND])
        ));
    }

    /// The arena path of a decoder that hands out surfaces reads them
    /// back rather than refusing them.
    #[test]
    fn default_arena_frame_reads_a_surface_back() {
        use crate::{CodecId, Decoder, Packet};
        struct Dec(CodecId, Option<SurfaceFrame>);
        impl Decoder for Dec {
            fn codec_id(&self) -> &CodecId {
                &self.0
            }
            fn send_packet(&mut self, _: &Packet) -> Result<()> {
                Ok(())
            }
            fn receive_frame(&mut self) -> Result<Frame> {
                self.1.take().map(Frame::Surface).ok_or(Error::NeedMore)
            }
            fn flush(&mut self) -> Result<()> {
                Ok(())
            }
        }
        let (s, reads, _) = mock(false);
        let mut d = Dec(CodecId::new("x"), Some(s));
        let f = d.receive_arena_frame().unwrap();
        assert_eq!(reads.load(Ordering::SeqCst), 1);
        assert_eq!(f.plane(0).unwrap(), [9, 8, 7, 6]);
    }

    /// `Frame` moves between threads and across unwind boundaries in
    /// consumer code; the surface variant must not take that away, and
    /// must not make every frame bigger.
    #[test]
    fn frame_keeps_its_markers_and_its_size() {
        fn markers<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
        markers::<Frame>();
        markers::<SurfaceFrame>();
        assert!(std::mem::size_of::<SurfaceFrame>() <= std::mem::size_of::<VideoFrame>());
    }
}
