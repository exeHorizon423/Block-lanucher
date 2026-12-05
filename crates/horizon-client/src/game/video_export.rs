//! Video frames and the Android hardware H.264 / MP4 bindings (`libmediandk`,
//! resolved at runtime like the Android DNS bindings) shared by the Volt
//! Recorder (`recorder.rs`).

/// One read-back frame: tightly packed 4-byte pixels, row after row, with
/// the presentation time the capture clock assigned.
pub struct Frame {
    pub size: [u32; 2],
    /// The surface was BGRA: red and blue arrive swapped.
    pub bgra: bool,
    pub pts_us: i64,
    pub pixels: Vec<[u8; 4]>,
}

/// Box-averages `frame` down to `w`×`h` (both at most the source size);
/// the Volt Recorder's resolution setting. Runs on the encoder thread.
pub(super) fn downscale(frame: &Frame, w: u32, h: u32) -> Frame {
    let (sw, sh) = (frame.size[0] as usize, frame.size[1] as usize);
    let (w, h) = (w as usize, h as usize);
    if w == 0 || h == 0 || sw == 0 || sh == 0 || (w == sw && h == sh) {
        return Frame {
            size: frame.size,
            bgra: frame.bgra,
            pts_us: frame.pts_us,
            pixels: frame.pixels.clone(),
        };
    }
    let mut pixels = Vec::with_capacity(w * h);
    for oy in 0..h {
        // The source rows/columns this output pixel covers.
        let y0 = oy * sh / h;
        let y1 = (((oy + 1) * sh).div_ceil(h)).clamp(y0 + 1, sh);
        for ox in 0..w {
            let x0 = ox * sw / w;
            let x1 = (((ox + 1) * sw).div_ceil(w)).clamp(x0 + 1, sw);
            let mut sum = [0u32; 4];
            for y in y0..y1 {
                for x in x0..x1 {
                    let px = frame.pixels[y * sw + x];
                    for (acc, c) in sum.iter_mut().zip(px) {
                        *acc += u32::from(c);
                    }
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            pixels.push(sum.map(|c| ((c + n / 2) / n) as u8));
        }
    }
    Frame {
        size: [w as u32, h as u32],
        bgra: frame.bgra,
        pts_us: frame.pts_us,
        pixels,
    }
}

#[cfg(target_os = "android")]
pub(super) mod media {
    use super::Frame;
    use std::ffi::{CStr, c_char, c_int, c_void};

    /// `AMediaCodecBufferInfo`.
    #[repr(C)]
    pub(in crate::game) struct BufferInfo {
        pub offset: i32,
        pub size: i32,
        pub presentation_time_us: i64,
        pub flags: u32,
    }

    #[link(name = "dl")]
    unsafe extern "C" {
        fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        pub(in crate::game) fn close(fd: c_int) -> c_int;
    }

    /// `off_t` in Bionic: 32-bit on armeabi-v7a, 64-bit on arm64-v8a.
    #[cfg(target_pointer_width = "64")]
    pub(in crate::game) type OffT = i64;
    #[cfg(target_pointer_width = "32")]
    pub(in crate::game) type OffT = i32;

    // Every signature matches media/NdkMediaCodec.h, NdkMediaFormat.h and
    // NdkMediaMuxer.h in the NDK (API 21+).
    pub(in crate::game) type CreateEncoder = unsafe extern "C" fn(*const c_char) -> *mut c_void;
    pub(in crate::game) type Configure =
        unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, u32) -> c_int;
    pub(in crate::game) type Simple = unsafe extern "C" fn(*mut c_void) -> c_int;
    pub(in crate::game) type DequeueIn = unsafe extern "C" fn(*mut c_void, i64) -> isize;
    pub(in crate::game) type GetBuf =
        unsafe extern "C" fn(*mut c_void, usize, *mut usize) -> *mut u8;
    pub(in crate::game) type QueueIn =
        unsafe extern "C" fn(*mut c_void, usize, OffT, usize, u64, u32) -> c_int;
    pub(in crate::game) type DequeueOut =
        unsafe extern "C" fn(*mut c_void, *mut BufferInfo, i64) -> isize;
    pub(in crate::game) type ReleaseOut = unsafe extern "C" fn(*mut c_void, usize, bool) -> c_int;
    pub(in crate::game) type GetFormat = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
    pub(in crate::game) type FormatNew = unsafe extern "C" fn() -> *mut c_void;
    pub(in crate::game) type FormatSetString =
        unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char);
    pub(in crate::game) type FormatSetInt = unsafe extern "C" fn(*mut c_void, *const c_char, i32);
    pub(in crate::game) type FormatGetInt =
        unsafe extern "C" fn(*mut c_void, *const c_char, *mut i32) -> bool;
    pub(in crate::game) type MuxerNew = unsafe extern "C" fn(c_int, c_int) -> *mut c_void;
    pub(in crate::game) type MuxerAddTrack =
        unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize;
    pub(in crate::game) type MuxerWrite =
        unsafe extern "C" fn(*mut c_void, usize, *const u8, *const BufferInfo) -> c_int;

    pub(in crate::game) const CONFIGURE_ENCODE: u32 = 1;
    pub(in crate::game) const FLAG_CODEC_CONFIG: u32 = 2;
    pub(in crate::game) const FLAG_END_OF_STREAM: u32 = 4;
    pub(in crate::game) const INFO_TRY_AGAIN: isize = -1;
    pub(in crate::game) const INFO_FORMAT_CHANGED: isize = -2;
    pub(in crate::game) const INFO_BUFFERS_CHANGED: isize = -3;
    /// `COLOR_FormatYUV420SemiPlanar` (NV12) and `...Planar` (I420): tried
    /// in that order, whichever the device's encoder accepts.
    pub(in crate::game) const COLOR_FORMATS: [i32; 2] = [21, 19];
    pub(in crate::game) const MUXER_MPEG_4: c_int = 0;

    pub(in crate::game) struct Lib {
        pub(in crate::game) create: CreateEncoder,
        pub(in crate::game) configure: Configure,
        pub(in crate::game) start: Simple,
        pub(in crate::game) stop: Simple,
        pub(in crate::game) delete: Simple,
        pub(in crate::game) dq_in: DequeueIn,
        pub(in crate::game) in_buf: GetBuf,
        pub(in crate::game) q_in: QueueIn,
        pub(in crate::game) dq_out: DequeueOut,
        pub(in crate::game) out_buf: GetBuf,
        pub(in crate::game) rel_out: ReleaseOut,
        pub(in crate::game) out_fmt: GetFormat,
        pub(in crate::game) in_fmt: GetFormat,
        pub(in crate::game) fmt_new: FormatNew,
        pub(in crate::game) fmt_del: Simple,
        pub(in crate::game) fmt_str: FormatSetString,
        pub(in crate::game) fmt_i32: FormatSetInt,
        pub(in crate::game) fmt_get: FormatGetInt,
        pub(in crate::game) mux_new: MuxerNew,
        pub(in crate::game) mux_track: MuxerAddTrack,
        pub(in crate::game) mux_start: Simple,
        pub(in crate::game) mux_stop: Simple,
        pub(in crate::game) mux_del: Simple,
        pub(in crate::game) mux_write: MuxerWrite,
    }

    impl Lib {
        pub(in crate::game) fn open() -> Result<Lib, String> {
            unsafe {
                let lib = dlopen(c"libmediandk.so".as_ptr(), 2);
                if lib.is_null() {
                    return Err("libmediandk.so is unavailable".to_string());
                }
                let sym = |name: &CStr| -> Result<*mut c_void, String> {
                    let p = dlsym(lib, name.as_ptr());
                    if p.is_null() {
                        Err(format!("{} is missing", name.to_string_lossy()))
                    } else {
                        Ok(p)
                    }
                };
                Ok(Lib {
                    create: std::mem::transmute::<*mut c_void, CreateEncoder>(sym(
                        c"AMediaCodec_createEncoderByType",
                    )?),
                    configure: std::mem::transmute::<*mut c_void, Configure>(sym(
                        c"AMediaCodec_configure",
                    )?),
                    start: std::mem::transmute::<*mut c_void, Simple>(sym(c"AMediaCodec_start")?),
                    stop: std::mem::transmute::<*mut c_void, Simple>(sym(c"AMediaCodec_stop")?),
                    delete: std::mem::transmute::<*mut c_void, Simple>(sym(c"AMediaCodec_delete")?),
                    dq_in: std::mem::transmute::<*mut c_void, DequeueIn>(sym(
                        c"AMediaCodec_dequeueInputBuffer",
                    )?),
                    in_buf: std::mem::transmute::<*mut c_void, GetBuf>(sym(
                        c"AMediaCodec_getInputBuffer",
                    )?),
                    q_in: std::mem::transmute::<*mut c_void, QueueIn>(sym(
                        c"AMediaCodec_queueInputBuffer",
                    )?),
                    dq_out: std::mem::transmute::<*mut c_void, DequeueOut>(sym(
                        c"AMediaCodec_dequeueOutputBuffer",
                    )?),
                    out_buf: std::mem::transmute::<*mut c_void, GetBuf>(sym(
                        c"AMediaCodec_getOutputBuffer",
                    )?),
                    rel_out: std::mem::transmute::<*mut c_void, ReleaseOut>(sym(
                        c"AMediaCodec_releaseOutputBuffer",
                    )?),
                    out_fmt: std::mem::transmute::<*mut c_void, GetFormat>(sym(
                        c"AMediaCodec_getOutputFormat",
                    )?),
                    in_fmt: std::mem::transmute::<*mut c_void, GetFormat>(sym(
                        c"AMediaCodec_getInputFormat",
                    )?),
                    fmt_new: std::mem::transmute::<*mut c_void, FormatNew>(sym(
                        c"AMediaFormat_new",
                    )?),
                    fmt_del: std::mem::transmute::<*mut c_void, Simple>(sym(
                        c"AMediaFormat_delete",
                    )?),
                    fmt_str: std::mem::transmute::<*mut c_void, FormatSetString>(sym(
                        c"AMediaFormat_setString",
                    )?),
                    fmt_i32: std::mem::transmute::<*mut c_void, FormatSetInt>(sym(
                        c"AMediaFormat_setInt32",
                    )?),
                    fmt_get: std::mem::transmute::<*mut c_void, FormatGetInt>(sym(
                        c"AMediaFormat_getInt32",
                    )?),
                    mux_new: std::mem::transmute::<*mut c_void, MuxerNew>(sym(c"AMediaMuxer_new")?),
                    mux_track: std::mem::transmute::<*mut c_void, MuxerAddTrack>(sym(
                        c"AMediaMuxer_addTrack",
                    )?),
                    mux_start: std::mem::transmute::<*mut c_void, Simple>(sym(
                        c"AMediaMuxer_start",
                    )?),
                    mux_stop: std::mem::transmute::<*mut c_void, Simple>(sym(c"AMediaMuxer_stop")?),
                    mux_del: std::mem::transmute::<*mut c_void, Simple>(sym(
                        c"AMediaMuxer_delete",
                    )?),
                    mux_write: std::mem::transmute::<*mut c_void, MuxerWrite>(sym(
                        c"AMediaMuxer_writeSampleData",
                    )?),
                })
            }
        }
    }

    /// Converts `frame`'s packed pixels (cropped to `w`×`h`) into the
    /// encoder's YUV 4:2:0 layout inside `out` (BT.601 limited range).
    pub(in crate::game) fn fill_yuv(
        out: &mut [u8],
        frame: &Frame,
        w: usize,
        h: usize,
        stride: usize,
        slice: usize,
        semi_planar: bool,
    ) {
        let src_w = frame.size[0] as usize;
        let (ri, bi) = if frame.bgra {
            (2usize, 0usize)
        } else {
            (0usize, 2usize)
        };
        let pixels = &frame.pixels;
        // One luma row from the packed source into `dst` (stride-wide).
        let luma_row = |row: usize, dst: &mut [u8]| {
            let src = &pixels[row * src_w..row * src_w + w];
            for (d, px) in dst[..w].iter_mut().zip(src) {
                let (r, g, b) = (px[ri] as i32, px[1] as i32, px[bi] as i32);
                *d = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16).clamp(0, 255) as u8;
            }
        };
        // One chroma value pair for the subsampled pixel at (`row`, `col`).
        let uv_at = |row: usize, col: usize| {
            let px = pixels[row * 2 * src_w + col * 2];
            let (r, g, b) = (px[ri] as i32, px[1] as i32, px[bi] as i32);
            let u = (((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
            let v = (((112 * r - 94 * g - 18 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
            (u, v)
        };
        // The convert was the recorder thread's bottleneck above 720p (one
        // scalar pass per pixel): band the disjoint luma and chroma rows
        // across a few cores. Small frames stay single-threaded.
        let bands = if h >= 540 {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
                .clamp(1, 4)
        } else {
            1
        };
        let (y_plane, chroma) = out.split_at_mut(stride * slice);
        let c_h = h / 2;
        let cs = stride / 2;
        let plane = cs * slice.div_ceil(2);
        std::thread::scope(|scope| {
            let y_rows = h.div_ceil(bands);
            for (band, chunk) in y_plane[..stride * h]
                .chunks_mut(stride * y_rows)
                .enumerate()
            {
                let mut work = move || {
                    for (r, dst) in chunk.chunks_mut(stride).enumerate() {
                        luma_row(band * y_rows + r, dst);
                    }
                };
                if bands > 1 {
                    scope.spawn(work);
                } else {
                    work();
                }
            }
            if c_h == 0 {
                return;
            }
            let c_rows = c_h.div_ceil(bands);
            if semi_planar {
                for (band, chunk) in chroma[..stride * c_h]
                    .chunks_mut(stride * c_rows)
                    .enumerate()
                {
                    let mut work = move || {
                        for (r, dst) in chunk.chunks_mut(stride).enumerate() {
                            let row = band * c_rows + r;
                            for col in 0..w / 2 {
                                let (u, v) = uv_at(row, col);
                                dst[col * 2] = u;
                                dst[col * 2 + 1] = v;
                            }
                        }
                    };
                    if bands > 1 {
                        scope.spawn(work);
                    } else {
                        work();
                    }
                }
            } else {
                let (u_plane, v_plane) = chroma.split_at_mut(plane);
                let u_chunks = u_plane[..cs * c_h].chunks_mut(cs * c_rows);
                let v_chunks = v_plane[..cs * c_h].chunks_mut(cs * c_rows);
                for (band, (uc, vc)) in u_chunks.zip(v_chunks).enumerate() {
                    let mut work = move || {
                        for (r, (ud, vd)) in uc.chunks_mut(cs).zip(vc.chunks_mut(cs)).enumerate() {
                            let row = band * c_rows + r;
                            for col in 0..w / 2 {
                                let (u, v) = uv_at(row, col);
                                ud[col] = u;
                                vd[col] = v;
                            }
                        }
                    };
                    if bands > 1 {
                        scope.spawn(work);
                    } else {
                        work();
                    }
                }
            }
        });
    }
}
