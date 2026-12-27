# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0](https://github.com/OxideAV/oxideav-core/compare/v0.2.0...v0.3.0) - 2026-12-27

### Other

- release v0.2.0 ([#47](https://github.com/OxideAV/oxideav-core/pull/47))
- Surface frames: a decoded picture may stay in the decoder's buffer
- release v0.1.44 ([#45](https://github.com/OxideAV/oxideav-core/pull/45))
- link PacketFlags to its public definition
- state the arithmetic composite formula as the specification gives it
- :primitive_subregions; GaplessInfo::keep_range / rescaled
- DisplayMatrix::then, display-aspect conversions; merge fast path + stream_params bench
- Vector scene: filter-effect nodes, shapes with markers / non-scaling stroke / paint order
- :ConicGradient: conic (sweep) gradient paint
- Video stream geometry + gapless trim record on CodecParameters
- SharedBytes + SharedPacket: cheaply clonable shared-buffer packet payloads
- ChannelPosition wide / top-side / top-centre / bottom / LFE2 + immersive ChannelLayout names (5.1.2 … 9.1.6)
- release v0.1.43 ([#44](https://github.com/OxideAV/oxideav-core/pull/44))
- :StreamParams: in-band event for mid-stream output-shape changes
- release v0.1.42 ([#43](https://github.com/OxideAV/oxideav-core/pull/43))
- :output_params + output_params_generation: decoder-reported stream parameters, frames stay lean
- edition 2024, MSRV 1.95
- release v0.1.41 ([#42](https://github.com/OxideAV/oxideav-core/pull/42))
- :output_pixel_format: document its precedence over the container's pixel_format claim
- the <producer>-<chunk> rule for custom kinds — format_native, producer, follows_naming_rule; the names in use documented
- :embedded_blob_kinds: encoders declare which metadata blob kinds they embed
- :set_metadata / carries_metadata_key: the write side of container text metadata
- packed 16-bit 5-5-5 / 5-6-5 RGB+BGR in both byte orders, padded 32-bit RGB (Rgbx/Bgrx/Xrgb/Xbgr), is_packed_rgb / is_rgb
- the semver job's comment no longer refers to a release-plz override (removed in 0bdaad9)
- re-enable its semver check (user call); the CI cargo-semver-checks job stays
- release v0.1.40 ([#41](https://github.com/OxideAV/oxideav-core/pull/41))
- disable its semver check (baseline was the yanked 0.2.0); CI gains a cargo-semver-checks job
- Metadata blobs: named opaque payloads on CodecParameters and VideoFrame
- VideoFrame palette alpha: per-entry alpha side-channel next to the palette
- release v0.1.39 ([#40](https://github.com/OxideAV/oxideav-core/pull/40))
- CodecCapabilities is #[non_exhaustive]; subtitle constructor + with_media_type
- release v0.1.38 ([#39](https://github.com/OxideAV/oxideav-core/pull/39))
- :output_pixel_format: advertise the emitted layout up front
- accepted_sample_rates / accepted_sample_formats for audio encoders
- fix stale oxideav_codec trait links in execution module docs
- release v0.1.37 ([#38](https://github.com/OxideAV/oxideav-core/pull/38))
- LayerIdentity per frame + LayerInfo per stream for multi-layer / multi-view video
- ColorSignal (range + H.273 primaries/transfer/matrix) on streams and frames
- release v0.1.36 ([#37](https://github.com/OxideAV/oxideav-core/pull/37))
- document the register! dispatch contract + pin it with nested-module tests
- registration-ordered enumerations (names, ids, implementations, tags, schemes)
- "Resolution order" section in README + crate docs; CHANGELOG [Unreleased]
- extension-hint resolution priority + extension_candidates
- codec claim resolution priority + ranked tag / payload-magic candidates
- deterministic container-probe resolution + probe priority + probe_candidates
- release v0.1.35 ([#36](https://github.com/OxideAV/oxideav-core/pull/36))
- 4:4:0 YUV ladder + scene-referred float family + plane-geometry helpers
- release v0.1.34 ([#35](https://github.com/OxideAV/oxideav-core/pull/35))
- README + CHANGELOG: r431 pixel-format family-hole audit
- Ya16Le + CmykInverted — gray+alpha ladder end and the reserved inverted-ink CMYK
- Gbrap8 — 8-bit planar GBR + alpha (discriminant 58)
- release v0.1.33 ([#34](https://github.com/OxideAV/oxideav-core/pull/34))
- generalize codec magic claims — payload_magic replaces the Ogg-named surface
- README + CHANGELOG: GBR depth-ladder ends, deep 4:2:0 Yuva, Ogg BOS-magic resolution
- Ogg BOS-magic codec claims + prefix-matched resolution
- 8/16-bit planar GBR(A) + deep 4:2:0 Yuva pixel formats
- release v0.1.32 ([#33](https://github.com/OxideAV/oxideav-core/pull/33))
- threading contract — ExecutionContext::auto() + effective_workers clamp
- release v0.1.31 ([#32](https://github.com/OxideAV/oxideav-core/pull/32))
- README + CHANGELOG: deep Yuva formats and the significant-bits side-channel
- per-plane significant-bits side-channel on VideoFrame
- add deep alpha-carrying planar YUV (Yuva 4:2:2/4:4:4 at 10/12/16-bit)
- release v0.1.30 ([#31](https://github.com/OxideAV/oxideav-core/pull/31))
- reflect 16-bit YUV, Yuva 4:2:2/4:4:4, and the palette side-channel
- add palette side-channel to VideoFrame
- add alpha-carrying planar YUV at 4:2:2 and 4:4:4 (Yuva422P/Yuva444P)
- add 16-bit planar YUV pixel formats (Yuv420P16Le/Yuv422P16Le/Yuv444P16Le)
- reword a historical entry to describe the GBR plane layout on its own terms
- README numeric-core/bits/error refresh + CHANGELOG for the r399 hardening round
- fix all broken intra-doc links — docs.rs-strict (RUSTDOCFLAGS=-D warnings) now clean
- crate-wide missing_docs sweep + #![warn(missing_docs)] lock-in
- criterion harness for the hot primitives (bits / rescale / Rational)
- taxonomy contract docs + constructors and classification predicates
- LSB reader/writer surface parity with the MSB pair
- property harness for Rational / rescale / bit-I/O foundations
- total rescale core — saturate instead of wrap, checked + rounding-mode variants
- total overflow-safe arithmetic — i64::MIN-safe reduce/neg/abs/cmp + checked_* ops + approximate-instead-of-wrap narrowing
- add CI / crates.io / docs.rs / MIT-license badges
- release v0.1.29 ([#30](https://github.com/OxideAV/oxideav-core/pull/30))
- TimeBase named constants + Timestamp arithmetic + ticks_of inverse
- drop release-plz.toml — use release-plz defaults across the workspace
- add PictureType::to_u8/is_known + AttachedPicture builders
- add flag builders + end_pts accessor
- release v0.1.28 ([#29](https://github.com/OxideAV/oxideav-core/pull/29))
- add MultiTitleSource trait + SourceOutput::MultiTitle variant
- add CodecParameters::language for per-track BCP-47 / ISO 639 tag
- release v0.1.27 ([#28](https://github.com/OxideAV/oxideav-core/pull/28))
- add arithmetic ops + value comparison; fix rescale rounding doc
- release v0.1.26 ([#27](https://github.com/OxideAV/oxideav-core/pull/27))
- remove tag_for_codec; tags are stream-level via CodecParameters::tag
- release v0.1.25 ([#26](https://github.com/OxideAV/oxideav-core/pull/26))
- add CodecResolver::tag_for_codec inverse-lookup
- release v0.1.24 ([#25](https://github.com/OxideAV/oxideav-core/pull/25))
- drop linkme, swap macro to wrapper-fn dispatch
- propagate CodecInfo engine_id + engine_probe to CodecImplementation
- release v0.1.23 ([#24](https://github.com/OxideAV/oxideav-core/pull/24))
- collapse assert!(...) layout in device_index tests (rustfmt)
- add CodecParameters::device_index for HW device selection
- release v0.1.22 ([#23](https://github.com/OxideAV/oxideav-core/pull/23))
- add HwDeviceInfo / HwCodecCaps types + CodecInfo engine_id / engine_probe
- release v0.1.21 ([#22](https://github.com/OxideAV/oxideav-core/pull/22))
- apply cargo fmt to registry/codec.rs (rustfmt CI fix)
- trim core API to registration + first-match lookups; selection policy moves to oxideav-pipeline
- release v0.1.20 ([#21](https://github.com/OxideAV/oxideav-core/pull/21))
- add require_hardware to disable SW fallback
- release v0.1.19 ([#20](https://github.com/OxideAV/oxideav-core/pull/20))
- add Gbrp10/12/14Le + Gbrap10/12/14Le PixelFormat variants
- release v0.1.18
- add linkme-based distributed-slice auto-registration (REGISTRARS + register! macro)
- release v0.1.17
- add structured chapters() / attachments() API
- add VectorFrame::default() + small DX wins ([#367](https://github.com/OxideAV/oxideav-core/pull/367))
- release v0.1.16
- add Node::SoftMask + MaskKind enum
- release v0.1.15
- add Group::cache_key + fix missing Frame::Vector match arm
- add VectorFrame + SVG-PDF intersection primitives
- release v0.1.13
- add Yuv411P (8-bit YUV 4:1:1 planar)
- drop duplicate semver_check key
- replace never-match regex with semver_check = false
- drop enable_miri input (miri now manual-only via workflow_dispatch)
- release v0.1.12
- replace int-to-ptr sentinel with aligned static for strict-provenance
- migrate to centralized OxideAV/.github reusable workflows
- release v0.1.11
- fix four UB issues surfaced by miri audit
- typed-source traits (Bytes / Packets / Frames)
- Walk back 0.2.0 -> 0.1.10 (yanked)

## [0.2.0](https://github.com/OxideAV/oxideav-core/compare/v0.1.44...v0.2.0) - 2026-12-27

### Other

- Surface frames: a decoded picture may stay in the decoder's buffer

### Added

- **Surface frames** — `Frame::Surface(SurfaceFrame)`: a decoded
  picture left in the decoder's own buffer, as an opaque
  reference-counted handle with a kind tag and a read-back to
  `VideoFrame`. New module `surface` (`SurfaceKind`, `SurfaceBuffer`,
  `SurfaceFrame`); no platform code and no new dependency.
  - Opt-in only: `CodecParameters::accepted_surfaces` (empty by
    default; `with_accepted_surfaces`, `accepts_surface`) lists the
    kinds the consumer building a decoder takes. A decoder never
    returns a surface of a kind that is not listed, so existing callers
    see no new frame kind.
  - `Frame::into_video_frame()` / `Frame::to_video_frame()` — the
    picture of a frame as a `VideoFrame` whichever kind it is (`Video`
    moved / lent without a copy, `Surface` read back, `Ok(None)` for
    non-pictures); `Frame::is_surface()`.
  - `Decoder::receive_arena_frame`'s default reads a surface back.
  - Nothing is added to `VideoFrame`, `Packet` or any per-frame path;
    `Frame` keeps its size and its `Send` / `Sync` / unwind markers.

## [0.1.44](https://github.com/OxideAV/oxideav-core/compare/v0.1.43...v0.1.44) - 2026-12-13

### Documentation

- Fixed the README link to `PacketFlags`.
- Clarified how `CompositeOperator::Arithmetic` combines input channels
  and clamps the result to `[0, 1]`.

### Added

- `FilterEffect::primitive_subregions(bounds)` — the concrete
  subregion of every primitive per Filter Effects §9.4 (filter region,
  or the union of the referenced primitives' subregions, with explicit
  components applied in the effect's primitive units).
- `GaplessInfo::keep_range(frame_start, frame_len, decoded_total)` —
  the part of one decoded frame to keep while trimming a playing
  stream — and `GaplessInfo::rescaled(from_rate, to_rate)` for stages
  that change the sample rate.
- `DisplayMatrix::then` (track matrix ∘ movie matrix, exact in the
  stored fixed-point formats, rounding to nearest, saturating),
  `VideoGeometry::pixel_aspect_for_display` and
  `VideoGeometry::display_aspect` (sample shape ↔ display size / frame
  aspect ratio).
- `stream_params` group in the `primitives` bench
  (`CodecParameters::clone`, `merge_output_params` changed /
  unchanged).
- **Filter effects in the vector scene** — `Node::Filter(FilterNode)`
  applies a `FilterEffect` (filter region + units, ordered
  `FilterPrimitive` list, the paints behind the fill / stroke inputs)
  to a subtree. Each primitive carries a typed `FilterPrimitiveKind`
  (`Blend`, `ColorMatrix`, `ComponentTransfer`, `Composite`,
  `ConvolveMatrix`, `DiffuseLighting`, `DisplacementMap`, `DropShadow`,
  `Flood`, `GaussianBlur`, `Image`, `Merge`, `Morphology`, `Offset`,
  `SpecularLighting`, `Tile`, `Turbulence`), its `FilterInput`s
  (`Previous`, the six standard inputs, `Result(index)`), a
  `FilterSubregion` and a `ColorInterpolation` space. Supporting types
  `BlendMode`, `ColorMatrixKind`, `TransferFunction` (with `apply`),
  `CompositeOperator`, `EdgeMode`, `ColorChannel`,
  `MorphologyOperator`, `TurbulenceKind`, `LightSource`, `FilterUnits`.
  `FilterEffect::validate` checks arity / reference order / kernel
  shape; `resolve_input`, `reads` and `region_in` serve rasterisers.
  Model and defaults follow the W3C Filter Effects Module Level 1.
- **Shapes with stroke extras** — `Node::Shape(ShapeNode)` wraps a
  `PathNode` and adds `non_scaling_stroke`, vertex `Markers` (`start` /
  `mid` / `end`, each an `Arc<Marker>` with content, view box,
  reference point, viewport size, `MarkerUnits`, `MarkerOrient`, clip
  flag, and `Marker::placement` composing the SVG 2 §13.7.4 transform
  chain) and a `PaintOrder` of `PaintLayer`s. `ShapeNode::into_node`
  degrades to `Node::Path` when nothing extra is set. These live on a
  new node rather than on `Stroke` / `PathNode` because sibling crates
  build both with struct literals.
- `vector::PreserveAspectRatio` / `AspectAlign` with
  `viewport_transform` (SVG 2 §8.2), shared by markers and the image
  filter primitive.
- **Conic (sweep) gradient paint** — `vector::ConicGradient` (`center`,
  `start_angle`, `stops`, `spread`, a gradient-space → user-space
  `transform`; `offset_at(point)` defines the angle → offset mapping)
  and the `Paint::ConicGradient` variant. `Paint` was already
  `#[non_exhaustive]`; consumers that do not know the variant fall
  through their wildcard arm.
- **Video stream geometry** — new module `geometry` and
  `CodecParameters::geometry: VideoGeometry` (all parts optional,
  default unspecified): `pixel_aspect: Option<Rational>`;
  `clean_aperture: Option<CleanAperture>` (the four fractions of the
  ISO/IEC 14496-12 §12.1.4 `clap` box, with `centered`, `from_crop`,
  `is_valid`, `rect_in` → `ApertureRect` / `to_integer`);
  `field_order: FieldOrder` (`Unspecified` / `Progressive` / `TopFirst`
  / `BottomFirst` / `TopDisplayedBottomStored` /
  `BottomDisplayedTopStored` / `Interlaced`, with `Field`,
  `first_displayed`, `first_stored`, `from_fields`, and
  `from_field_atom` / `to_field_atom` for the QuickTime `fiel` byte
  pair); `display_matrix: Option<DisplayMatrix>` (the §6.2.2 3×3 matrix
  in stored fixed-point form: `from_fixed` / `to_fixed`, `apply`,
  `linear`, `translation`, `rotation_degrees_cw`, `is_affine`,
  `orientation`) and `DisplayOrientation` (mirror + clockwise quarter
  turns: `then`, `inverse`, `output_size`, `from_degrees_cw`,
  `DisplayMatrix::from_orientation[_in]`). `VideoGeometry::or` merges
  field-wise and `display_size(w, h)` resolves aperture + aspect ratio
  + orientation.
- **Gapless trim record** — new module `gapless` and
  `CodecParameters::gapless: GaplessInfo` (`priming`, `padding`,
  `valid_samples`, all optional; `valid_range`,
  `resolved_valid_samples`, `resolved_padding`, `or`).
- `CodecParameters` builders `with_geometry`, `with_pixel_aspect`,
  `with_clean_aperture`, `with_field_order`, `with_display_matrix`,
  `with_gapless`, `with_priming_samples`, `with_padding_samples`, and
  `display_size()`. `merge_output_params` folds both records in
  field-wise (decoder's specified parts over the container's), so they
  travel through `OutputParamsWatch` and the `Frame::StreamParams`
  event unchanged; `matches_core` ignores them. `CodecParameters` was
  already `#[non_exhaustive]`.

- **Height, wide, bottom and second-LFE speaker positions** on
  `ChannelPosition`: `WideLeft` / `WideRight` (Lw / Rw), `TopSideLeft` /
  `TopSideRight` (Tsl / Tsr), `TopFrontCenter`, `TopCenter`,
  `TopBackCenter`, `LowFrequency2`, `BottomFrontLeft` /
  `BottomFrontRight` / `BottomFrontCenter`. Names and labels follow ETSI
  TS 103 190-2 Table A.30 (the same labels as TS 103 420 Table B.10).
  New helpers `ChannelPosition::label()`, `is_lfe()`, `is_height()`.
- **Immersive channel layouts** on `ChannelLayout`: `Surround512`,
  `Surround514`, `Surround712`, `Surround714`, `Surround912`,
  `Surround914`, `Surround916` (`"5.1.2"` … `"9.1.6"` through `Display` /
  `FromStr`, plus `surround512`-form aliases). Canonical order: the
  existing 5.1 / 7.1 bed order, then `Lw, Rw`, then the top pairs front →
  side → back (two tops = `Tsl, Tsr`; four = `Tfl, Tfr, Tbl, Tbr`).
- `ChannelLayout::from_positions(&[ChannelPosition])` (exact-order
  lookup), `ChannelLayout::NAMED`, `has_height()`, `index_of(position)`.

- **Shared-bytes packet payload.** `SharedBytes` — an immutable, cheaply
  clonable view of a range of a shared buffer (`From<Vec<u8>>` /
  `From<Arc<[u8]>>` / `From<Arc<Vec<u8>>>` without a copy, `from_owner`
  for any `AsRef<[u8]> + Send + Sync` owner, `slice` / `try_slice`,
  `range`, `buffer`, `shares_buffer_with`, `into_vec`, derefs to
  `[u8]`) — and `SharedPacket`, a `Packet` whose `data` is such a view
  (`Packet::into_shared`, `SharedPacket::into_packet` / `to_packet`,
  `From` both ways; `Packet` → `SharedPacket` → `Packet` moves the
  payload).
- Provided trait methods `Demuxer::next_shared_packet`,
  `PacketSource::next_shared_packet`, `Decoder::send_shared_packet` and
  `Muxer::write_shared_packet`. Each defaults to the `Packet` method, so
  existing implementations and callers are unaffected; a demuxer that
  holds its input in memory overrides `next_shared_packet` to hand out
  views of that one buffer, and a decoder overrides `send_shared_packet`
  to keep the view. `Packet` itself is unchanged (its `data` stays a
  public `Vec<u8>`).

Both enums were already `#[non_exhaustive]`; existing variants, orders
and names are unchanged, and `ChannelLayout::from_count` still answers
`DiscreteN` for every count above 8.

## [0.1.43](https://github.com/OxideAV/oxideav-core/compare/v0.1.42...v0.1.43) - 2026-10-25

### Other

- :StreamParams: in-band event for mid-stream output-shape changes

### Added

- **In-band `Frame::StreamParams(Box<CodecParameters>)` event** for
  mid-stream changes of a decoder's output shape (frames stay lean — no
  format fields per frame). A decoder whose output can change returns it
  from `receive_frame` immediately before the first frame of the new
  shape; never for the first shape (still announced by `output_params()`).
  When it is returned, `output_params()` already answers the new shape and
  `output_params_generation()` has already moved, so counter and event
  agree; at most one event per change; same rule after `reset()` and while
  draining after `flush()`. Boxed so `Frame` does not grow.
- `Frame::stream_params() -> Option<&CodecParameters>` and
  `Frame::is_stream_params()`; `Frame::pts()` answers `None` for the event.
- `OutputParamsWatch::observe_frame(&Frame, &mut CodecParameters) -> bool`:
  merges a `StreamParams` event into the stream, no-op for media frames;
  mixing it with `observe()` reports each change once.
- Contract docs: filters receiving the event re-plan (forwarding their own
  event when their output shape changes) or reject with
  `Error::Unsupported`; `Encoder::send_frame` rejects it with
  `Error::Unsupported` unless the encoder can re-configure.

### Changed

- `Decoder::receive_arena_frame`'s default skips `StreamParams` events
  (no arena representation) and returns the next frame.

## [0.1.42](https://github.com/OxideAV/oxideav-core/compare/v0.1.41...v0.1.42) - 2026-10-25

### Other

- :output_params + output_params_generation: decoder-reported stream parameters, frames stay lean
- edition 2024, MSRV 1.95

### Changed

- edition 2024, MSRV 1.95.

### Added

- **Decoder-reported stream parameters** — stream properties stay off the
  frames (no width / height / format / rate repeated on every
  `VideoFrame` / `AudioFrame`); the decoder states them once:
  - `Decoder::output_params() -> Option<CodecParameters>` (default
    method): the resolved description of the frames the decoder emits —
    video width / height (the frames' cropped size), pixel format, frame
    rate, colour signal, layers; audio sample rate, channels, sample
    format, layout. Authoritative over the container's claim. The default
    derives from `output_pixel_format()` (one-way — `output_params` reads
    `output_pixel_format`, never the reverse), so decoders implementing
    the narrow query are described for free; new decoders implement
    `output_params` and forward `output_pixel_format` to it.
  - `Decoder::output_params_generation() -> u64` (default `0`): a change
    counter for mid-stream shape changes, bumped (wrapping) at a frame
    boundary — visible together with the new `output_params()` when
    `receive_frame` returns the first frame of the new shape. Resolving
    the description before / at the first frame is not a change.
  - `CodecParameters::merge_output_params(&CodecParameters) -> bool`:
    folds the decoder's answer into a stream's parameters — the decoder's
    `Some` wins for output-describing fields, the colour signal merges
    field-wise, a stale channel count / layout is re-derived, container
    fields (`codec_id`, `extradata`, `bit_rate`, `tag`, `language`,
    `blobs`, …) are kept; returns whether anything changed.
  - `OutputParamsWatch`: the consumer side in one call —
    `observe(&decoder, &mut stream)` after every `receive_frame` reads the
    description the first time and again only when the generation moved;
    `prime` merges what is known before the first frame; `reset`.
- `VideoFrame` / `AudioFrame` docs explain why frames carry no
  stream-level properties and point to the decoder contract.

## [0.1.41](https://github.com/OxideAV/oxideav-core/compare/v0.1.40...v0.1.41) - 2026-10-20

### Other

- :output_pixel_format: document its precedence over the container's pixel_format claim
- the <producer>-<chunk> rule for custom kinds — format_native, producer, follows_naming_rule; the names in use documented
- :embedded_blob_kinds: encoders declare which metadata blob kinds they embed
- :set_metadata / carries_metadata_key: the write side of container text metadata
- packed 16-bit 5-5-5 / 5-6-5 RGB+BGR in both byte orders, padded 32-bit RGB (Rgbx/Bgrx/Xrgb/Xbgr), is_packed_rgb / is_rgb
- the semver job's comment no longer refers to a release-plz override (removed in 0bdaad9)
- re-enable its semver check (user call); the CI cargo-semver-checks job stays

### Added

- **Packed 16-bit and padded 32-bit RGB `PixelFormat`s** (discriminants
  70–81, appended): `Rgb555Le` / `Rgb555Be` / `Bgr555Le` / `Bgr555Be`
  (5-5-5 in one 16-bit word, the top bit unused — never alpha) and
  `Rgb565Le` / `Rgb565Be` / `Bgr565Le` / `Bgr565Be` (5-6-5), the name
  listing the components from the word's most significant bits downward
  and the suffix giving the word's byte order; `Rgbx` / `Bgrx` / `Xrgb` /
  `Xbgr` (8-bit RGB plus one padding byte at the position the name spells,
  the alpha-less twins of `Rgba` / `Bgra` / `Argb` / `Abgr`). All are
  single-plane, `has_alpha() == false`, `plane_row_bytes` 2 × / 4 × width,
  `bits_per_pixel_approx` 16 / 32. Native pixels of 16-bit bitmap files,
  15/16-bit and attribute-less 32-bit TGA, and framebuffers; until now
  such sources had to widen to `Rgb24` on the registry.
- `PixelFormat::is_packed_rgb()` (single-plane interleaved RGB, alpha or
  padding included) and `is_rgb()` (packed RGB or the planar GBR(A)
  family), completing the family predicates next to `is_planar` /
  `has_alpha` / `is_float` / `is_palette`.
- **Muxer metadata hook**: `Muxer::set_metadata(&[(String, String)])`
  (default-implemented, returns `Error::Unsupported` = the format carries
  no text metadata, nothing stored) takes the ordered pairs
  `Demuxer::metadata()` reports — same vocabulary, same slice type, so
  `mux.set_metadata(demux.metadata())` is a remux — before `write_header`;
  an overriding muxer keeps the pairs it has a field for and drops the rest
  without error. `Muxer::carries_metadata_key(&str) -> bool` (default
  `false`) answers "will this key survive the save?" before anything is
  written. Format-native text (a comment extension, an annotation chunk, an
  author field) now has a home other than a custom blob.
- **Encoder blob declaration**: `CodecCapabilities::embedded_blob_kinds:
  Vec<BlobKind>` (new field on the `#[non_exhaustive]` struct, empty by
  default) with `with_embedded_blob_kind` / `with_embedded_blob_kinds`
  (deduplicating), `embeds_blob(&BlobKind)` and `declares_embedded_blobs()`.
  Empty means "nothing declared" (a gateway reports pass-through); a
  populated list is a promise both ways — listed kinds are embedded when
  present on the input, unlisted kinds dropped — so a caller can say
  whether ICC / Exif / XMP survive a save before encoding.
- **Custom blob-kind naming rule** `<producer>-<chunk>` documented on
  `blob` (lower-case ASCII letters / digits / hyphens, the producing
  crate's format name first) with the established names listed
  (`gif-comment`, `tga-extension-area`, `tga-developer-area`,
  `iff-<chunk>`); `BlobKind::format_native(producer, chunk)` builds one,
  `producer()` reads the prefix back (`None` for well-known kinds),
  `follows_naming_rule()` is the lexical check (every well-known constant
  passes).

### Changed

- `Decoder::output_pixel_format` docs state its precedence: `Some` is a
  fact about the frames to come and overrides the container's
  `CodecParameters::pixel_format` claim; `None` means "not known yet",
  not "the container was right". Behaviour unchanged (default `None`).

## [0.1.40](https://github.com/OxideAV/oxideav-core/compare/v0.1.39...v0.1.40) - 2026-10-15

### Other

- disable its semver check (baseline was the yanked 0.2.0); CI gains a cargo-semver-checks job
- Metadata blobs: named opaque payloads on CodecParameters and VideoFrame
- VideoFrame palette alpha: per-entry alpha side-channel next to the palette

### Added

- **Palette alpha** on `VideoFrame`: a fifth in-band side-channel record
  (`stride == usize::MAX - 3`, one alpha byte per palette entry, may be
  shorter than the palette — uncovered entries are opaque) so indexed
  images with transparent entries (GIF transparent index, PNG `tRNS` on
  colour type 3, TGA / BMP alpha palettes) no longer render opaque through
  the registry. `palette_alpha()` / `set_palette_alpha` /
  `with_palette_alpha` / `take_palette_alpha`, the combined
  `palette_rgba(index) -> Option<[u8; 4]>` (alpha `255` when absent) and
  `set_palette_rgba(&[[u8; 4]])` / `with_palette_rgba` writing both
  records. A record longer than the palette, or one without a palette,
  reads as `None`; `image_planes()` / `image_plane_count()` exclude it
  like every other record. The existing palette record is unchanged.
- **Metadata blobs** (`oxideav_core::blob`, re-exported at the root):
  `MetadataBlob { kind: BlobKind, mime: Option<String>, data: Vec<u8> }`
  (`#[non_exhaustive]`, `new` / `with_mime` / `is`) and `BlobKind`, a
  byte-compared name newtype with the well-known constants `ICC`,
  `EXIF`, `XMP`, `IPTC`, `COVER_ART` (+ `WELL_KNOWN`, `from_static`,
  `custom`, `as_str`, `is_well_known`, `Display`, `From<&'static str>` /
  `From<String>`) and a documented format-neutral payload convention per
  kind. The mechanism is generic — the kinds are examples; nothing in it
  names a medium or a container.
- `CodecParameters::blobs: Vec<MetadataBlob>` (new field on the
  `#[non_exhaustive]` struct, empty by default) with `blobs()` /
  `blob(&kind)` / `blobs_of(&kind)` / `push_blob` / `with_blob` /
  `with_blobs` / `take_blobs`. Not part of `matches_core`.
- `VideoFrame::blobs()` / `blob(&kind)` / `set_blobs` / `push_blob` /
  `with_blob` / `with_blobs` / `take_blobs` — a sixth in-band
  side-channel record (`stride == usize::MAX - 4`) holding the whole
  list in the strict length-prefixed wire form `blob::encode_blobs` /
  `blob::decode_blobs`, for per-picture metadata (multi-page TIFF Exif
  per page, HEIF burst items with their own profile). A malformed record
  reads as the empty list.

### Fixed

- `CodecParameters` docs no longer suggest functional-update
  `CodecParameters { ..base }` syntax, which `#[non_exhaustive]` forbids
  outside this crate.

## [0.1.39](https://github.com/OxideAV/oxideav-core/compare/v0.1.38...v0.1.39) - 2026-10-06

### Other

- CodecCapabilities is #[non_exhaustive]; subtitle constructor + with_media_type

### Changed

- `CodecCapabilities` is `#[non_exhaustive]`: construct it with `audio` / `video` / the new `subtitle` constructor and the `with_*` builders (new: `with_media_type`). Adding a field (as 0.1.38 did) no longer breaks downstream struct literals — it already broke the published ass / sub-image crates once.

## [0.1.38](https://github.com/OxideAV/oxideav-core/compare/v0.1.37...v0.1.38) - 2026-10-04

### Other

- :output_pixel_format: advertise the emitted layout up front
- accepted_sample_rates / accepted_sample_formats for audio encoders
- fix stale oxideav_codec trait links in execution module docs

## [0.1.37](https://github.com/OxideAV/oxideav-core/compare/v0.1.36...v0.1.37) - 2026-09-27

### Other

- LayerIdentity per frame + LayerInfo per stream for multi-layer / multi-view video
- ColorSignal (range + H.273 primaries/transfer/matrix) on streams and frames

### Added

- **Colour-signal description** (`oxideav_core::signal`, re-exported at
  the root): `ColorSignal { range, primaries, transfer, matrix }` with
  `ColorRange { Unspecified, Limited, Full }` and the three H.273 |
  ISO/IEC 23091-2 code points as raw-`u8` newtypes
  (`ColorPrimaries`, `TransferCharacteristics`, `MatrixCoefficients`)
  carrying named constants for every value the 07/2024 edition
  defines; reserved values round-trip untouched. Constructors
  `new` / `from_code_points` / `unspecified` / `srgb` /
  `bt709_limited`, `with_*` builders, `is_unspecified`, field-wise
  `or(fallback)`, a fixed 4-byte `to_bytes` / `from_bytes` wire form,
  `Display`. `Default` is fully unspecified.
- `CodecParameters::color_signal` (new field on the `#[non_exhaustive]`
  struct, default unspecified) + `with_color_signal` /
  `with_color_range` builders and `resolved_color_range()` (explicit
  signal, then the pixel-format label, else `Unspecified`). Not part of
  `matches_core`.
- `PixelFormat::implied_color_range()` — `Some(Full)` for the legacy
  `YuvJ420P` / `YuvJ422P` / `YuvJ444P` labels, `None` for every other
  format (their range is a property of the signal, not the layout).
- `VideoFrame::color_signal()` / `set_color_signal` /
  `with_color_signal` / `take_color_signal` — a third in-band
  side-channel record (`stride == usize::MAX - 1`) so per-picture
  colour signalling rides on frames without changing the
  struct-literal-constructible `VideoFrame`.
- **Layer / view identity** (`oxideav_core::layer`, re-exported at the
  root) for scalable and multi-view video: `LayerIdentity
  { layer_id: u16, view_id: Option<u16>, access_unit: Option<u64> }`
  (`new` / `base` / `with_view_id` / `with_access_unit` /
  `is_base_layer`, 13-byte `to_bytes` / `from_bytes`, `Display`) and
  the stream-level `LayerInfo { layer_id, view_id, depends_on }`
  (`new` / `with_view_id` / `with_depends_on` / `identity`).
- `VideoFrame::layer()` / `layer_or_base()` / `set_layer` /
  `with_layer` / `take_layer` — a fourth side-channel record
  (`stride == usize::MAX - 2`) tagging a decoded frame with its layer.
- `CodecParameters::layers: Vec<LayerInfo>` (new field, default empty)
  + `with_layers` / `layer(id)` / `is_multi_layer()`.
- Side-channel classification generalised: any `VideoPlane` with
  non-empty data and a stride above `isize::MAX` (impossible for an
  image plane) is a side-channel record, so future record tags need no
  classifier change. `stride == isize::MAX` with one row is still an
  image plane.

All of the above is additive — no removed / renamed / re-typed item,
no new required trait method, no new field on a struct constructible
by literal outside the crate (`cargo semver-checks` against 0.1.36:
223 checks pass in `--release-type patch` mode).

## [0.1.36](https://github.com/OxideAV/oxideav-core/compare/v0.1.35...v0.1.36) - 2026-09-06

### Other

- document the register! dispatch contract + pin it with nested-module tests
- registration-ordered enumerations (names, ids, implementations, tags, schemes)
- "Resolution order" section in README + crate docs; CHANGELOG [Unreleased]
- extension-hint resolution priority + extension_candidates
- codec claim resolution priority + ranked tag / payload-magic candidates
- deterministic container-probe resolution + probe priority + probe_candidates

### Fixed

- `ContainerRegistry::probe_input` resolved equal top scores in
  `HashMap` iteration order, so an input that two content probes scored
  identically opened as a different container from one process to the
  next. Probes are now kept in registration order and ranked by the
  documented resolution rule (score desc, priority asc, registration
  order asc). Default-priority registrations now resolve to the
  earlier-registered probe, deterministically.

### Added

- A single documented **resolution order** for every multi-candidate
  lookup (README / crate docs "Resolution order"): evidence descending,
  then resolution priority ascending (lower is preferred, default
  `DEFAULT_PRIORITY`), then registration order. Extension hints keep
  their most-recent-wins contract at equal priority.
- Influence hooks (all additive; existing signatures unchanged):
  `ContainerRegistry::register_probe_with_priority`,
  `ContainerRegistry::register_extension_with_priority`,
  `CodecInfo::with_resolution_priority` (+ pub field
  `CodecInfo::resolution_priority` on the `#[non_exhaustive]` struct).
  The codec-claim priority is separate from
  `CodecCapabilities::priority` on purpose.
- Observation hooks returning the full ranked candidate list:
  `ContainerRegistry::probe_candidates` → `Vec<ProbeCandidate>`,
  `ContainerRegistry::extension_candidates` → `Vec<ExtensionCandidate>`,
  `CodecRegistry::resolve_tag_candidates` → `Vec<TagCandidate>`,
  `CodecRegistry::resolve_payload_magic_candidates` →
  `Vec<PayloadMagicCandidate>`; plus `ContainerRegistry::probe_priority`.
  The four candidate types are `#[non_exhaustive]` and re-exported at
  the crate root.
- Non-finite (`NaN`) codec probe confidences are discarded like
  non-positive ones instead of being ranked unpredictably.
- Every diagnostic enumeration is now registration-ordered instead of
  `HashMap`-ordered, so listings are identical across processes without
  a sort: `ContainerRegistry::demuxer_names` / `muxer_names`,
  `CodecRegistry::all_implementations` / `decoder_ids` / `encoder_ids`
  (order of each id's first implementation) /
  `all_tag_registrations` (registration order, then tag declaration
  order), `SourceRegistry::schemes` (first-registration order).
  Re-registering a container name or scheme replaces in place and keeps
  its slot.
- `register!` dispatch contract documented (`registry::slice`): fixed
  name/signature, **crate-root path** (`oxideav_<crate>::__oxideav_entry`
  — re-export from `lib.rs` when the macro is invoked in a submodule),
  and call-twice semantics; pinned by tests that invoke the macro from
  a nested module. The expansion itself is unchanged.

## [0.1.35](https://github.com/OxideAV/oxideav-core/compare/v0.1.34...v0.1.35) - 2026-08-20

### Other

- 4:4:0 YUV ladder + scene-referred float family + plane-geometry helpers

### Added

- Two pixel-format families from consumer asks, landed additively
  (pinned discriminants, append-only):
  - The 4:4:0 planar YUV family — `Yuv440P` (61), `Yuv440P10Le` (62),
    `Yuv440P12Le` (63), `Yuv440P16Le` (64): full-width, half-height
    chroma (subsampling shifts ssx = 0, ssy = 1), with the same
    8/10/12/16 depth ladder as the other planar YUV samplings. Asked
    by a video decoder whose bitstream sampling flags allow
    vertical-only chroma decimation.
  - The scene-referred 32-bit float family — `GrayF32Le` (65),
    `RgbF32Le` (66), `RgbaF32Le` (67), `GbrpF32Le` (68), `GbrapF32Le`
    (69): IEEE 754 binary32 little-endian samples carrying linear
    light with no integer full-scale (1.0 = nominal diffuse white).
    Asked by an HDR image decoder whose native component type is
    floating point.
- `PixelFormat` plane-geometry helpers, defined for every variant:
  `is_float()`, `chroma_subsampling()` (log2 `(ssx, ssy)` shifts per
  sampling class), `plane_dimensions()` (per-plane sample grids with
  ceiling division on subsampled axes), and the tightly-packed sizing
  trio `plane_row_bytes()` / `plane_size_bytes()` /
  `frame_size_bytes()` (checked arithmetic — `None` on out-of-range
  plane or `usize` overflow).

## [0.1.34](https://github.com/OxideAV/oxideav-core/compare/v0.1.33...v0.1.34) - 2026-07-27

### Other

- README + CHANGELOG: r431 pixel-format family-hole audit
- Ya16Le + CmykInverted — gray+alpha ladder end and the reserved inverted-ink CMYK
- Gbrap8 — 8-bit planar GBR + alpha (discriminant 58)

### Added

- Pixel formats from the r431 family-hole audit (pinned discriminants,
  append-only), each with a named consumer class whose wire format
  produces the layout natively:
  - `Gbrap8` (58) — 8-bit planar GBR + alpha, one byte per sample,
    4 planes ordered G, B, R, A. Completes the planar GBR(A) family:
    every depth on the 8/10/12/14/16 ladder now has both an alpha-less
    and an alpha-carrying variant. Asked by a lossless RGB codec whose
    8-bit planar RGBA previously detoured through `Gbrap10Le`'s
    16-bit-word storage at double the memory cost.
  - `Ya16Le` (59) — packed 16-bit grayscale + alpha, LE words with all
    16 bits significant, interleaved Y then A like `Ya8`. Ends the
    gray+alpha ladder at the depth the plain gray ladder already
    reaches (`Gray16Le`); still-image wire formats carry 16-bit
    greyscale-with-alpha natively, which previously detoured through
    `Rgba64Le` at triple the gray payload.
  - `CmykInverted` (60) — packed 8-bit inverted-ink CMYK (0 = full
    ink), the variant `Cmyk` (33) reserved by name when it was added.
    Print-side corpora store ink coverage inverted on the wire;
    decoders can now hand those samples through losslessly.

  All covered by `is_planar` / `has_alpha` / `plane_count` /
  `bits_per_pixel_approx`, the pinned-discriminant test, and per-family
  metadata tests. `cargo semver-checks`: additive, no semver update
  required.

- Audit design notes — holes considered and rejected (additive re-adds
  are cheap if a consumer materialises):
  - `Gray14Le` and other odd gray(+alpha) depths: no sibling wire
    format is natively 14-bit gray; in-between depths are the job of
    the per-plane significant-bits side-channel.
  - `Yuv440P`/`YuvJ440P`: a legal JPEG sampling, but no in-workspace
    consumer on record (`Yuv411P` was added on evidence of real
    corpora; no such evidence exists here yet).
  - `Yuva411P`: no alpha-carrying 4:1:1 wire format among siblings.
  - Deep semi-planar (10/16-bit NV12-style): semi-planar exists for
    hardware interop; no pure-Rust sibling emits it natively.
  - `Bgr48Le`/`Bgra64Le`/`Argb64Le` packed swizzles: no wire format
    demands byte-order variants at 16 bits; swizzling is conversion
    work, not carriage.
  - Packed 5:5:5/5:6:5/1:5:5:5 16-bit RGB: legacy image wire formats
    carry them, but existing decoders expand losslessly to 24/32-bit
    output and none has asked for pass-through.
  - Float sample formats (e.g. 32-bit float planar GBR): the pixel
    enum has no floating-point axis at all; introducing one is a
    design decision beyond hole-filling, deferred until a consumer
    with a float-native wire format exists in the workspace.

## [0.1.33](https://github.com/OxideAV/oxideav-core/compare/v0.1.32...v0.1.33) - 2026-07-26

### Other

- generalize codec magic claims — payload_magic replaces the Ogg-named surface
- README + CHANGELOG: GBR depth-ladder ends, deep 4:2:0 Yuva, Ogg BOS-magic resolution
- Ogg BOS-magic codec claims + prefix-matched resolution
- 8/16-bit planar GBR(A) + deep 4:2:0 Yuva pixel formats

### Added

- Pixel formats closing the planar-RGB depth ladder and completing the
  deep Yuva family at 4:2:0 (pinned discriminants, append-only):
  `Gbrp8` (52) — native 8-bit planar GBR, one byte per sample;
  `Gbrp16Le` (53) / `Gbrap16Le` (54) — full-width 16-bit planar
  GBR(A), LE 16-bit words with all 16 bits significant; and
  `Yuva420P10Le` (55) / `Yuva420P12Le` (56) / `Yuva420P16Le` (57) —
  deep 4:2:0 + full-resolution alpha as plane 3, same semantics as the
  deep Yuva 4:2:2/4:4:4 sextet. All covered by `is_planar` /
  `has_alpha` / `plane_count` / `bits_per_pixel_approx` and the
  pinned-discriminant test.
- Payload-magic codec identification — a container-agnostic,
  prefix-matched resolution path beside the exact-match `CodecTag`
  index, for carriage formats that announce the codec in the payload
  itself rather than through a tag (the canonical case is an Ogg
  logical stream's first packet; raw elementary streams identified by
  a file-head magic are the same shape): `CodecInfo::payload_magics`
  field with `payload_magic()` / `payload_magics()` builders,
  `CodecRegistry::resolve_payload_magic_ref` (longest matching magic wins,
  then registration order; empty magics dropped at registration),
  `CodecRegistry::all_payload_magic_registrations` diagnostics, and a defaulted
  `CodecResolver::resolve_payload_magic` trait method (`None` by default,
  overridden by `CodecRegistry`) so demuxers resolve through
  `&dyn CodecResolver`. `CodecTag` itself is unchanged (it is not
  `#[non_exhaustive]`; growing it would be a breaking change).

## [0.1.32](https://github.com/OxideAV/oxideav-core/compare/v0.1.31...v0.1.32) - 2026-07-20

### Other

- threading contract — ExecutionContext::auto() + effective_workers clamp

### Added

- `ExecutionContext::auto()` — caller-side budget derived from
  `available_parallelism()` (fallback 1), and
  `ExecutionContext::effective_workers(work_units)` — the uniform
  codec-side clamp for every internal fan-out.
- Documented threading contract on the `execution` module: the context
  is the single threading authority; codecs run serial until granted a
  budget, bound all fan-out via `effective_workers`, and never query
  host parallelism directly.

## [0.1.31](https://github.com/OxideAV/oxideav-core/compare/v0.1.30...v0.1.31) - 2026-07-19

### Other

- README + CHANGELOG: deep Yuva formats and the significant-bits side-channel
- per-plane significant-bits side-channel on VideoFrame
- add deep alpha-carrying planar YUV (Yuva 4:2:2/4:4:4 at 10/12/16-bit)

### Added

- Deep alpha-carrying planar YUV pixel formats completing the Yuva
  family: `Yuva422P10Le` (46), `Yuva422P12Le` (47), `Yuva444P10Le`
  (48), `Yuva444P12Le` (49), `Yuva422P16Le` (50), `Yuva444P16Le` (51)
  — 4-plane planar with full-resolution alpha as plane 3, LE 16-bit
  words, pinned discriminants.
- Per-plane significant-bits side-channel on `VideoFrame`
  (`significant_bits` / `plane_significant_bits` /
  `set_significant_bits` / `with_significant_bits` /
  `take_significant_bits`): producers can express mixed per-plane bit
  depths (e.g. 12-bit luma + 10-bit chroma from a custom signal range)
  on an existing storage `PixelFormat`, LSB-anchored, composing with
  the palette side-channel on the same frame.

## [0.1.30](https://github.com/OxideAV/oxideav-core/compare/v0.1.29...v0.1.30) - 2026-07-17

### Other

- reflect 16-bit YUV, Yuva 4:2:2/4:4:4, and the palette side-channel
- add palette side-channel to VideoFrame
- add alpha-carrying planar YUV at 4:2:2 and 4:4:4 (Yuva422P/Yuva444P)
- add 16-bit planar YUV pixel formats (Yuv420P16Le/Yuv422P16Le/Yuv444P16Le)
- reword a historical entry to describe the GBR plane layout on its own terms
- README numeric-core/bits/error refresh + CHANGELOG for the r399 hardening round
- fix all broken intra-doc links — docs.rs-strict (RUSTDOCFLAGS=-D warnings) now clean
- crate-wide missing_docs sweep + #![warn(missing_docs)] lock-in
- criterion harness for the hot primitives (bits / rescale / Rational)
- taxonomy contract docs + constructors and classification predicates
- LSB reader/writer surface parity with the MSB pair
- property harness for Rational / rescale / bit-I/O foundations
- total rescale core — saturate instead of wrap, checked + rounding-mode variants
- total overflow-safe arithmetic — i64::MIN-safe reduce/neg/abs/cmp + checked_* ops + approximate-instead-of-wrap narrowing
- add CI / crates.io / docs.rs / MIT-license badges

### Fixed

- `Rational` is now total on every input — no debug-build panic, no
  release-build wrap, even with `i64::MIN` terms or zero denominators.
  Four latent overflow bugs fixed: `reduced()` overflowed negating an
  `i64::MIN` numerator (and a `u64→i64` gcd cast could go negative,
  silently skipping reduction of `i64::MIN / i64::MIN`); `Neg`
  overflowed on an `i64::MIN` numerator (the sign now moves to the
  denominator, denoting the same value); `abs()` / `signum()` /
  `cmp_value()` sign normalization overflowed on `i64::MIN` terms (now
  `i128`-wide); and the arithmetic operators narrowed the reduced
  `i128` result with a plain `as i64`, wrapping out-of-range results —
  they now return the closest representable approximation (saturated
  numerator for magnitude overflow, rescaled `i64::MAX` denominator
  for precision overflow).
- `rescale` no longer wraps: the rounded 128-bit result used to be
  narrowed `as i64` (silently corrupting e.g. `i64::MAX` seconds →
  milliseconds); it now saturates to `i64::MAX` / `i64::MIN` by sign.
  The 128-bit product itself is checked too (three near-`i64::MAX`
  terms could overflow `i128` and panic in debug builds), and
  negative-denominator conversions now round ties away from zero like
  every other sign combination (previously toward zero).
- `registry::container` docs described `ProbeData` / `ProbeScore` in
  terms of the codec-level `ProbeFn`; they now correctly reference
  `ContainerProbeFn`. All eleven broken/ambiguous intra-doc links
  fixed; `cargo doc` is clean under `RUSTDOCFLAGS="-D warnings"`.

### Added

- `PixelFormat::Yuv420P16Le` / `Yuv422P16Le` / `Yuv444P16Le` — 16-bit
  planar YUV at the three standard chroma samplings (discriminants
  41–43). Same three-plane little-endian-16-bit-word layout as the
  10/12-bit variants, but all 16 bits of every word are significant
  (full-scale is 65535). Unblocks the SMPTE VC-2 / Dirac video-format
  presets 7 and 8, whose signal range goes to 16 bits per component.
- `PixelFormat::Yuva422P` / `Yuva444P` — 8-bit planar YUV + alpha at
  4:2:2 and 4:4:4 chroma samplings (discriminants 44–45), completing
  the `Yuva420P` family. The alpha plane is always full resolution
  (never chroma-subsampled), appended after V as plane index 3.
  Closes the ProRes 4444 alpha-carriage gap.
- `VideoFrame` palette side-channel — an additive, in-band way for
  palette-indexed frames (`PixelFormat::Pal8`) to carry their color
  table: `palette()` / `palette_rgb(index)` readers, `set_palette` /
  `with_palette` / `take_palette` writers, and `image_planes()` /
  `image_plane_count()` for palette-agnostic pixel iteration. The
  table rides as a trailing `VideoPlane` with `stride == 0` and
  non-empty `data` — a shape impossible for an image plane (whose
  `data` is `stride × rows` long), so the sentinel is unambiguous and
  frames without a palette are byte-for-byte unchanged. Entries are
  packed 3-byte RGB. The generic `receive_arena_frame` conversion now
  counts only image planes for its best-effort pixel-format label.
- `Rational::checked_add` / `checked_sub` / `checked_mul` /
  `checked_div` — exact reduced results, `None` exactly where the
  operators would approximate. The overflow policy is documented on
  the type.
- `Rounding` enum (`NearestAway` default / `Floor` / `Ceil` /
  `TowardZero`, `#[non_exhaustive]`) with `rescale_rnd(value, from,
  to, rounding)`, `TimeBase::rescale_rnd`, and `Timestamp::rescale_rnd`
  — `Floor` is the DTS-safe choice, `Ceil` the end-stamp choice.
- `rescale_checked(value, from, to) -> Option<i64>`,
  `TimeBase::rescale_checked`, and `Timestamp::checked_rescale` —
  `None` on an undefined conversion factor or out-of-range result,
  for callers that must not accept a defaulted/saturated stamp.
  Root re-exports: `rescale`, `rescale_rnd`, `rescale_checked`,
  `Rounding`.
- LSB bit-I/O surface parity with the MSB pair: `BitReaderLsb` gains
  `with_position`, `byte_position`, `bits_remaining`, `align_to_byte`,
  `peek_u32`, `skip`/`consume`, `read_u1`, `read_bytes`;
  `BitWriterLsb` gains `byte_len`, `is_byte_aligned`, `write_bits`,
  `write_i32`, `write_byte`, `write_bytes`, `bytes`/`buffer`,
  `into_bytes`.
- `Error` helpers: `format_not_found` / `codec_not_found`
  constructors and `is_eof` / `is_need_more` / `is_starved` /
  `is_resource_exhausted` predicates, plus a caller-action-oriented
  variant taxonomy in the module docs.
- Property-test harness (`tests/props.rs`): 12 deterministic
  fixed-seed suites (~200k edge-biased cases) checking `Rational`
  arithmetic and `rescale` against independent `i128` oracles,
  rounding-mode bracketing, monotonicity-through-saturation, and
  bit-I/O roundtrip/position invariants.
- Criterion bench harness (`benches/primitives.rs`) covering the
  bit-I/O hot paths, the rescale kernel, and `Rational` arithmetic,
  with recorded baselines.
- Crate-wide documentation completeness: every public item now has a
  rustdoc comment and the crate root enforces
  `#![warn(missing_docs)]` (deny via CI's clippy gate).

## [0.1.29](https://github.com/OxideAV/oxideav-core/compare/v0.1.28...v0.1.29) - 2026-06-09

### Other

- TimeBase named constants + Timestamp arithmetic + ticks_of inverse
- drop release-plz.toml — use release-plz defaults across the workspace
- add PictureType::to_u8/is_known + AttachedPicture builders
- add flag builders + end_pts accessor

### Added

- `TimeBase` typed-helper round: `from_rate(u32)` constructor wrapping
  the `1/rate` convention (audio sample-clocks + 90 kHz MPEG / RTP +
  microsecond / millisecond bases); `num()` / `den()` `const`
  accessors over the underlying [`Rational`] (sugar over `tb.0.num`);
  `is_valid()` predicate (`num != 0 && den != 0`) for branching past
  the `1/0` placeholder demuxers stamp on data-only streams;
  `ticks_of(seconds: f64) -> i64` — overflow-clamped, half-away-from-zero
  inverse of the existing `seconds_of(ticks)`, so muxers that have a
  wall-clock target can land it on the stream's base without re-rolling
  the divide-and-round at every call site.
- Named `TimeBase` constants for the rates that recur across the
  workspace: `SECONDS` (`1/1`), `MILLIS` (`1/1000`), `MICROS`
  (`1/1_000_000`), `NANOS` (`1/1_000_000_000`), `MPEG_TS` (`1/90_000`,
  MPEG-TS / RTP video PTS clock), `AUDIO_48K` / `AUDIO_44K1` /
  `AUDIO_8K` (canonical audio sample-clocks). Replaces the
  `TimeBase::new(1, 90_000)` / `TimeBase::new(1, 48_000)` magic-numbers
  scattered across `oxideav-mp4` / `oxideav-mkv` / `oxideav-ts` /
  `oxideav-rtp` / dozens of audio-codec test fixtures with named
  constants, so grep for `MPEG_TS` finds every 90-kHz call site.
- `Timestamp::from_seconds(seconds: f64, base: TimeBase)` — sugar over
  `Timestamp::new(base.ticks_of(s), base)` so producers that have a
  wall-clock starting point can construct a timestamp in one call.
- `Timestamp::checked_add_ticks(i64)` / `checked_sub_ticks(i64)` —
  overflow-checked tick arithmetic that returns `Option<Timestamp>`
  rather than wrapping silently; the base is preserved across the
  operation.
- `Timestamp::checked_diff(other: Timestamp) -> Option<i64>` —
  overflow-checked difference in `self.base`'s tick units. Rescales
  `other` onto `self`'s base first, so timestamps from different
  sources (different demuxers in a remux pipeline, B-frame DTS minus
  reference-frame PTS) subtract cleanly.
- Inline test coverage for every new helper: `ticks_of` round-trips
  `seconds_of` on integer multiples; half-away-from-zero ties match
  the existing `rescale` rounding (`+0.5 → +1`, `-0.5 → -1`);
  invalid-base / non-finite-seconds inputs return `0` instead of
  panicking; `from_seconds` round-trips through `seconds()`;
  `checked_add_ticks` / `checked_sub_ticks` surface `i64::MAX` /
  `i64::MIN` overflow as `None`; `checked_diff` rescales mixed-base
  pairs correctly (1 s at 48 kHz − 500 ms at 1 kHz = 24 000 ticks).

- `PictureType::to_u8(self) -> u8` — explicit inverse of the existing
  `from_u8(b)`. Equivalent to a `self as u8` cast (the enum is
  `#[repr(u8)]` with stable spec-assigned discriminants), but the
  named method documents the round-trip contract and surfaces the
  `Unknown → 0xFF` sentinel caveat so ID3v2 / FLAC writers can decide
  whether to refuse the reserved byte rather than silently emit it.
- `PictureType::is_known(self) -> bool` — `true` for every spec-
  assigned variant (`Other` … `PublisherLogo`), `false` for `Unknown`.
  Consumer-side gate before strict-mode picture-frame serialisation.
- `AttachedPicture::new(mime_type, picture_type)` constructor +
  chainable `with_description(impl Into<String>)`,
  `with_data(Vec<u8>)`, and `with_picture_type(PictureType)` builders.
  Parser-friendly counterpart to the public-field struct literal for
  ID3v2 / FLAC / MP4 / Vorbis producers that fill the picture
  incrementally as bytes scroll past the parse position.
- `AttachedPicture::is_external_link(&self) -> bool` — sugar over the
  ID3v2 `"-->"` MIME sentinel that flags `data` as a URL string
  instead of inline image bytes. Spares consumers from re-stating the
  three-byte sentinel literal at every link-vs-inline branch.
- Inline test coverage: every `0x00..=0x14` byte round-trips through
  `from_u8 → to_u8`, the `Unknown` sentinel re-emits as `0xFF` and is
  flagged by `is_known()`, and the `AttachedPicture` builders chain
  cleanly with the `"-->"` external-link detection.

- `Packet` gains builders for the previously-unmirrored
  [`PacketFlags`](crate::packet::PacketFlags) fields:
  `with_header(bool)`, `with_corrupt(bool)`, `with_discard(bool)`,
  `with_unit_boundary(bool)`, plus a `with_flags(PacketFlags)`
  shorthand that replaces the full flag set in one call. Demuxers
  that compute every flag up front (FLV header / discard markers,
  RTMP sequence-end tags, MKV cluster boundaries) can now chain
  every flag through the builder instead of mutating
  `pkt.flags.<field>` after construction.
- `Packet::with_stream_index(u32)` and `Packet::with_time_base(TimeBase)`
  — chainable counterparts to the public fields, for remuxers that
  build packets with placeholder values and remap them downstream.
- `Packet::end_pts() -> Option<i64>` — overflow-checked
  `pts + duration` accessor. Returns `None` when either timestamp
  is unknown or when the sum would overflow `i64` (rather than
  silently wrapping). Replaces the hand-rolled `pts.zip(duration)
  .map(|(p, d)| p + d)` muxers have been duplicating.
- `Packet::is_keyframe()` / `is_header()` / `is_discard()`
  convenience accessors mirroring the matching `with_*` builders.
  Purely sugar over `pkt.flags.<field>` for the three flags
  consumers branch on most often.
- Inline test coverage for every new builder / accessor, including
  the `end_pts` overflow guard and negative-PTS branch (B-frame
  pre-roll).

## [0.1.28](https://github.com/OxideAV/oxideav-core/compare/v0.1.27...v0.1.28) - 2026-05-30

### Other

- add MultiTitleSource trait + SourceOutput::MultiTitle variant
- add CodecParameters::language for per-track BCP-47 / ISO 639 tag

## [0.1.27](https://github.com/OxideAV/oxideav-core/compare/v0.1.26...v0.1.27) - 2026-05-29

### Other

- add arithmetic ops + value comparison; fix rescale rounding doc

### Added

- `Rational` arithmetic: `impl Add / Sub / Mul / Div / Neg`. Every
  operator computes its result with `i128` intermediates and returns
  the fraction in lowest terms, so products that transiently overflow
  `i64` but reduce back into range still yield the correct answer.
- `Rational::cmp_value` / `Rational::equals_value` — value comparison
  by overflow-safe `i128` cross-product, so `30000/1001` and `30/1`
  order correctly without reducing or losing precision. These are
  deliberately *not* the `Ord` / `PartialOrd` traits: the derived
  `Eq` / `Hash` on `Rational` are **structural** (`1/2 != 2/4`) to
  preserve the exact on-wire fraction, and a value-based `Ord` would
  violate the `Ord`/`Eq` consistency contract against that structural
  `Eq`. Replaces the hand-rolled `num * d == n * den` cross-products
  that consumer crates (e.g. oxideav-prores' `frame_rate_code_*`)
  have been duplicating. Zero denominators get a defensive signed-
  infinity total order.
- `Rational::signum` (`-1` / `0` / `1`) and `Rational::abs`, both
  sign-normalizing a negative denominator onto the numerator first.

### Fixed

- `time::rescale` doc comment claimed half-to-even rounding; the code
  implements half-away-from-zero. Corrected the comment and added a
  tie-rounding regression test.

## [0.1.26](https://github.com/OxideAV/oxideav-core/compare/v0.1.25...v0.1.26) - 2026-05-06

### Other

- remove tag_for_codec; tags are stream-level via CodecParameters::tag

### Added

- `CodecParameters::tag: Option<CodecTag>` field — the on-wire tag
  for this stream, set by the **producer** (demuxer at read-time,
  encoder via `output_params()` at configure-time). Plus a
  `CodecParameters::with_tag(tag)` builder helper. Wire tags are
  per-stream state (different `mpeg4video` streams correctly
  identify as `DIVX` / `XVID` / `MP4V` / `FMP4`; different `h264`
  streams as `H264` vs `AVC1`), so a stream-level field is the
  right home — muxers read `params.tag` directly and round-trip
  the demuxed FourCC byte-for-byte instead of going through the
  registry.

### Removed (BREAKING)

- `CodecResolver::tag_for_codec(&CodecId, CodecTagKind) -> Option<CodecTag>`
  trait method (added in 0.1.25), `CodecTagKind` enum,
  `CodecTag::kind()` helper, and `CodecRegistry::tag_for_codec_ref(...)`
  inherent. The architecture was wrong: the registry's
  "first-declared tag for this codec_id" answer is arbitrary on
  multi-tag codecs and breaks round-trip preservation. Use
  `CodecParameters::tag` instead — set by whoever produced the
  stream (demuxer when parsing existing media, encoder at
  configure-time). Forward `resolve_tag` direction is unchanged.

## [0.1.25](https://github.com/OxideAV/oxideav-core/compare/v0.1.24...v0.1.25) - 2026-05-06

### Other

- add CodecResolver::tag_for_codec inverse-lookup

## [0.1.24](https://github.com/OxideAV/oxideav-core/compare/v0.1.23...v0.1.24) - 2026-05-06

### Other

- drop linkme, swap macro to wrapper-fn dispatch
- propagate CodecInfo engine_id + engine_probe to CodecImplementation

## [0.1.23](https://github.com/OxideAV/oxideav-core/compare/v0.1.22...v0.1.23) - 2026-05-06

### Other

- collapse assert!(...) layout in device_index tests (rustfmt)
- add CodecParameters::device_index for HW device selection

### Added

- `CodecParameters::device_index: Option<u32>` + `with_device_index(u32)`
  builder method. Lets callers bind a HW decoder/encoder to a specific
  physical device by index (matching `engine_probe`'s device order). SW
  codecs ignore the field; HW codecs read it as
  `params.device_index.unwrap_or(0)`.
- `CodecImplementation` gains `engine_id: Option<&'static str>` and
  `engine_probe: Option<EngineProbeFn>` fields. The registry's
  `register()` method now copies them verbatim from the originating
  `CodecInfo` (previously dropped with `_` destructure).
- This unblocks per-device iteration in pipeline bench, and lets the
  CLI `info` command drop its impl-name substring lookup table.

## [0.1.22](https://github.com/OxideAV/oxideav-core/compare/v0.1.21...v0.1.22) - 2026-05-05

### Other

- add HwDeviceInfo / HwCodecCaps types + CodecInfo engine_id / engine_probe

### Added

- `engine` module with `HwDeviceInfo`, `HwCodecCaps`, and
  `EngineProbeFn` (a `fn() -> Vec<HwDeviceInfo>` alias). Public types
  the HW-accel sibling crates use to describe per-device capability
  matrices.
- `CodecInfo::engine_id: Option<&'static str>` + `with_engine_id(&'static str)`
  builder method. Set by HW siblings to identify which backend a codec
  entry came from; consumers (CLI `info` command) group + dedupe by it.
- `CodecInfo::engine_probe: Option<EngineProbeFn>` + `with_engine_probe(fn)`
  builder method. Lets a HW sibling attach a probe function the consumer
  calls on demand to enumerate the backend's devices.
- Tests covering type roundtrip + the new `CodecInfo` builders.

### Notes

- No distributed slice, no macro: engine info travels with each
  `CodecInfo`, matching the explicit-calls pattern already used by
  `oxideav-meta`'s `register_all`.

## [0.1.21](https://github.com/OxideAV/oxideav-core/compare/v0.1.20...v0.1.21) - 2026-05-05

### Other

- apply cargo fmt to registry/codec.rs (rustfmt CI fix)
- trim core API to registration + first-match lookups; selection policy moves to oxideav-pipeline

## [0.1.20](https://github.com/OxideAV/oxideav-core/compare/v0.1.19...v0.1.20) - 2026-05-05

### Other

- add require_hardware to disable SW fallback

## [0.1.19](https://github.com/OxideAV/oxideav-core/compare/v0.1.18...v0.1.19) - 2026-05-05

### Other

- add Gbrp10/12/14Le + Gbrap10/12/14Le PixelFormat variants

### Added

- Six new `PixelFormat` variants for high-bit-depth planar GBR(A):
  `Gbrp10Le`, `Gbrap10Le`, `Gbrp12Le`, `Gbrap12Le`, `Gbrp14Le`,
  `Gbrap14Le` (discriminants 35..40, appended after `Yuv411P`). Planes
  are ordered G, B, R (and A on the alpha variants), each sample stored
  as a 16-bit little-endian word with the top bits zero. Wired into `is_planar`,
  `plane_count`, `has_alpha`, and `bits_per_pixel_approx`. Unblocks
  `oxideav-magicyuv` 12/14-bit lossless GBR returns and the JPEG 2000 /
  OpenEXR / TIFF 12-bit GBR workflows.

## [0.1.18](https://github.com/OxideAV/oxideav-core/compare/v0.1.17...v0.1.18) - 2026-05-05

### Other

- add linkme-based distributed-slice auto-registration (REGISTRARS + register! macro)

## [0.1.17](https://github.com/OxideAV/oxideav-core/compare/v0.1.16...v0.1.17) - 2026-05-04

### Other

- add structured chapters() / attachments() API
- add VectorFrame::default() + small DX wins ([#367](https://github.com/OxideAV/oxideav-core/pull/367))

### Added

- New `crate::metadata` module — `Chapter` and `Attachment` structs
  for structured container metadata (re-exported at the crate root).
  `Chapter { id, start, end, title, language }` covers MKV
  `Chapters`, MP4 chapter tracks, and Ogg `CHAPTERnn=` Vorbis
  comments; `Attachment { name, mime, description, data }` covers
  MKV `Attachments`. Both fields-public, `Clone + Debug + PartialEq`.
- `Demuxer::chapters() -> &[Chapter]` and
  `Demuxer::attachments() -> &[Attachment]` trait methods. Both have
  default implementations returning `&[]`, so every existing demuxer
  (mkv, mp4, mp3, ogg, flac, avi, wav, …) compiles unchanged. The
  legacy flat `chapter:N:*` / `attachment:N:*` metadata keys keep
  working for now; demuxers will migrate to the structured accessors
  in follow-up rounds.

## [0.1.16](https://github.com/OxideAV/oxideav-core/compare/v0.1.15...v0.1.16) - 2026-05-03

### Other

- add Node::SoftMask + MaskKind enum

### Added

- `vector::Node::SoftMask { mask, mask_kind, content }` variant +
  `MaskKind { Luminance, Alpha }` enum — covers SVG `<mask>` and PDF
  `SMask` (subtype `Luminosity` vs. `Alpha`) at the IR level so the
  rasterizer can apply per-pixel alpha modulation. The `mask` subtree
  is rasterised separately and converted to coverage (BT.709 luminance
  for `Luminance`, the mask's own alpha channel for `Alpha`); the
  `content` subtree is then composited under that coverage. Matches
  the SVG semantics where a `<mask>` rasterises into a 1-channel
  bitmap that multiplies the masked content's per-pixel alpha.
- `vector::VectorFrame::default()` — empty 0×0 frame with default root
  group, no view box, no timestamp, and a `1/1` time base. Useful for
  builder-style construction or as a `std::mem::take` placeholder.
- DX wins on the `vector` module — purely additive convenience
  constructors and builder-style chainable setters. No existing field,
  signature, or behaviour changed.
  - inherent `new()` constructors: `VectorFrame::new(width, height)`,
    `Group::new()`, `PathNode::new(path)`, `LinearGradient::new(start, end)`,
    `RadialGradient::new(center, radius)`, `Stroke::new(width, paint)`,
    `DashPattern::new(array)`, `ViewBox::new(min_x, min_y, w, h)`,
    `Rect::new(x, y, w, h)`.
  - `with_*` builders that take `self` and return `Self`:
    `VectorFrame::{with_view_box, with_root, with_pts, with_time_base}`,
    `Group::{with_transform, with_opacity, with_clip, with_child,
    with_children, with_cache_key}`,
    `PathNode::{with_fill, with_stroke, with_fill_rule}`,
    `LinearGradient::{with_stops, with_stop, with_spread}`,
    `RadialGradient::{with_focal, with_stops, with_stop, with_spread}`,
    `Stroke::{with_paint, with_cap, with_join, with_miter_limit, with_dash}`,
    `DashPattern::with_offset`.
  - `From` conversions: `From<[f32; 2]>` and `From<(f32, f32)>` for
    `Point`; `From<(u8, u8, u8, u8)>`, `From<(u8, u8, u8)>`, and
    `From<[u8; 4]>` for `Rgba`; `From<Rgba>` for `Paint` (wraps in
    `Paint::Solid`).

## [0.1.15](https://github.com/OxideAV/oxideav-core/compare/v0.1.14...v0.1.15) - 2026-05-03

### Other

- add Group::cache_key + fix missing Frame::Vector match arm

### Added

- `vector::Group::cache_key: Option<u64>` — opaque memoisation key for
  cacheable scene-graph subtrees. Producers that emit identifiable
  cacheable content (e.g. a scribe-shaped glyph at a specific
  `(face_id, glyph_id, size_q8, subpixel_x)`) compute a deterministic
  hash and put it here; downstream rasterizers can use it as a bitmap-
  cache key. Optional and namespace-agnostic — `oxideav-core` never
  inspects the value.

### Fixed

- `registry::codec::Decoder::receive_arena_frame` default impl missed
  the `Frame::Vector(_)` arm (added in 0.1.14 alongside the new variant
  but the match wasn't updated). Returns `Error::Unsupported` to match
  the audio / subtitle behaviour — no arena-backed representation for
  vector frames today.

## [0.1.14] - 2026-05-04

### Added

- New `crate::vector` module — primitive types for resolution-independent
  vector-graphics frames. The set is the SVG 1.1 / PDF 1.4 intersection
  so the same `VectorFrame` round-trips through both formats without
  lossy conversion: `Path` (move / line / quadratic / cubic / elliptic-arc
  / close commands), `PathNode` with optional fill / stroke / fill rule,
  `Group` (transform / opacity / optional clip / children), `Paint`
  (`Solid` / `LinearGradient` / `RadialGradient` with `Pad` / `Reflect`
  / `Repeat` spread), `Stroke` (cap / join / miter limit / dash),
  `Transform2D` 2D affine matrix with `identity` / `translate` /
  `scale` / `rotate` / `skew_x` / `skew_y` / `compose` / `apply`,
  `Rgba`, `Rect`, `ViewBox`, and `ImageRef` for embedded raster
  passthrough (carries a child `VideoFrame`).
- `Frame::Vector(VectorFrame)` variant. The `Frame` enum is already
  `#[non_exhaustive]`, so adding the variant is an additive change for
  downstream `match` arms with a wildcard.
- All vector types are re-exported at the crate root.

### Changed

- `Decoder::receive_arena_frame` default impl gains a `Frame::Vector`
  arm returning `Error::Unsupported` (the arena `Frame` body is
  video-only — vector frames have no arena-backed representation
  today). Required to keep the in-tree exhaustive match compiling.

### Notes

- Text nodes are intentionally deferred — they need font handling and
  scribe coupling that lands alongside `oxideav-svg` (#349).
- No rasterizer / SVG parser / PDF writer in this crate; those are
  downstream tasks (#349 / #350 / #351). Round 1 ships only the IR.

## [0.1.13](https://github.com/OxideAV/oxideav-core/compare/v0.1.12...v0.1.13) - 2026-05-03

### Other

- add Yuv411P (8-bit YUV 4:1:1 planar)
- drop duplicate semver_check key
- replace never-match regex with semver_check = false
- drop enable_miri input (miri now manual-only via workflow_dispatch)

## [0.1.12](https://github.com/OxideAV/oxideav-core/compare/v0.1.11...v0.1.12) - 2026-05-02

### Other

- replace int-to-ptr sentinel with aligned static for strict-provenance
- migrate to centralized OxideAV/.github reusable workflows

### Fixed

- `arena::Buffer::new_zeroed` no longer uses an integer-to-pointer
  cast for the `cap == 0` empty-buffer sentinel. The previous
  `MAX_ALIGN as *mut u8` synthesis was rejected by Miri's
  `-Zmiri-strict-provenance` check (the resulting pointer has no
  provenance and cannot legally be reborrowed). Replaced with the
  address of a `#[repr(align(64))]`-aligned zero-sized static
  (`EMPTY_SENTINEL`), reached via `NonNull::from(&EMPTY_SENTINEL)
  .cast::<u8>()` — same runtime properties (non-null, `MAX_ALIGN`
  -aligned, never dereferenced) but with real strict-provenance
  -compatible provenance. A `const`-eval'd assert pins the static's
  alignment to `MAX_ALIGN` so the day someone bumps `MAX_ALIGN` they
  also remember to update the `#[repr(align(N))]` literal.

## [0.1.11](https://github.com/OxideAV/oxideav-core/compare/v0.1.10...v0.1.11) - 2026-05-02

### Other

- fix four UB issues surfaced by miri audit
- typed-source traits (Bytes / Packets / Frames)

### Changed

- **Breaking**: `SourceRegistry` now returns a `SourceOutput` enum from
  `open()` instead of a bare `Box<dyn ReadSeek>`. The enum has three
  variants — `Bytes`, `Packets`, `Frames` — backed by three new traits
  (`BytesSource`, `PacketSource`, `FrameSource`) that drivers implement.
  `BytesSource` is `Read + Seek + Send` and is blanket-implemented for
  every type that satisfies the bounds, so existing readers (`File`,
  `Cursor<Vec<u8>>`, the HTTP-Range adapter) work unchanged.
  `PacketSource` and `FrameSource` let transport-layer protocols (RTMP,
  …) and synthetic generators register themselves on the same opener
  API by skipping the demux / decode upstream stages.
- **Breaking**: The old `register(scheme, OpenSourceFn)` method and the
  `OpenSourceFn` type alias are removed. Drivers register via one of
  `register_bytes`, `register_packets`, or `register_frames` depending
  on the source shape. Every in-tree driver migrates atomically.

## [0.1.10](https://github.com/OxideAV/oxideav-core/compare/v0.1.9...v0.1.10) - 2026-05-01

### Added

- New `Decoder::receive_arena_frame() -> Result<arena::sync::Frame>`
  method on the public `Decoder` trait. Returns the next decoded frame
  as an arena-backed `arena::sync::Frame` so the caller can read plane
  bytes straight out of the decoder's arena buffer with no per-plane
  memcpy. Decoders that build their output through an
  `arena::sync::ArenaPool` should override this to expose true
  zero-copy frames (the first two such ports are oxideav-h261 and
  oxideav-h263). Default implementation delegates to `receive_frame()`
  and copies the resulting `VideoFrame` planes into a freshly-leased
  one-shot `arena::sync::ArenaPool` — additive change for every
  existing `Decoder` impl, no source changes required to keep
  compiling. Audio / subtitle frames return `Error::Unsupported` from
  the default impl (the arena `Frame` body is video-only in round 2).

### Notes

- 0.2.0 was published earlier today and immediately yanked + tag
  deleted. This 0.1.10 patch carries the same `receive_arena_frame()`
  addition under a patch version, since the change is purely additive
  (new method with default impl; no existing `Decoder` impl breaks).

## [0.1.9](https://github.com/OxideAV/oxideav-core/compare/v0.1.8...v0.1.9) - 2026-05-01

### Added

- New `crate::arena::sync` sibling module — `Send + Sync` mirror of
  `crate::arena`. Same four-type API (`ArenaPool`, `Arena`, `Frame`,
  `FrameInner`) with `Arena` backed by `AtomicUsize` / `AtomicU32`
  instead of `Cell`, and `Frame = Arc<FrameInner>` instead of
  `Rc<FrameInner>`. Built for the cross-thread decode path, where a
  decoder produces frames on one worker and a consumer (renderer /
  encoder / network sink) reads them on another. The `Rc` variant
  remains the cheaper choice for same-thread decode/consume.
- `arena::sync::Arena::alloc` uses a CAS loop on the cursor, so
  concurrent allocators on the same `&Arena` receive disjoint slices.
  The typical pattern is still alloc-then-freeze on the producer
  thread; the CAS path exists so the `Sync` bound is sound rather
  than as a perf-relevant feature.
- `FrameHeader` and `MAX_PLANES` are re-exported from `arena::sync`,
  so users of either module see the same metadata shape — there is
  no thread-safety angle to either of them.

## [0.1.8](https://github.com/OxideAV/oxideav-core/compare/v0.1.7...v0.1.8) - 2026-05-01

### Other

- DoS framework round 1: DecoderLimits + arena pool + Frame

### Added

- `DecoderLimits` (in new `crate::limits` module) — small `Copy + Default`
  cap struct (`max_pixels_per_frame`, `max_alloc_bytes_per_frame`,
  `max_alloc_count_per_frame`, `max_arenas_in_flight`,
  `max_decoded_audio_seconds_per_packet`) for cross-cutting decoder DoS
  protection. Conservative-but-finite defaults (32 k × 32 k pixels, 1 GiB
  per arena, 60 s of decoded audio per packet) so no real-world stream
  changes; harden via the `with_*` builder methods.
- `CodecParameters::limits()` accessor and `with_limits()` builder
  thread the caps through every decoder constructed from these
  parameters. New field on the existing `#[non_exhaustive]` struct;
  callers using the typed constructors (`audio()` / `video()` /
  `subtitle()` / `data()`) are unaffected.
- `Error::ResourceExhausted(String)` variant + `Error::resource_exhausted()`
  helper. Canonical "DoS protection fired" error for header-parse
  rejections and arena-pool exhaustion.
- New `crate::arena` module — refcounted arena pool for decoder frame
  allocations. `ArenaPool` (lazy-allocating buffer pool, `Send + Sync`),
  `Arena` (bump-pointer allocator over a `Box<[u8]>`, `!Send` by design),
  `FrameInner` / `Frame = Rc<FrameInner>` (refcounted handle whose last
  `Drop` returns its arena to the pool), and `FrameHeader` (minimal
  width / height / pixel-format / pts metadata). Hand-rolled bump
  allocator (no `bumpalo` dep yet); `Rc`-based `Frame` for the
  single-threaded decoder path — an `Arc` sibling type can be added
  later for the parallel-decoder path without breaking this one.

## [0.1.7](https://github.com/OxideAV/oxideav-core/compare/v0.1.6...v0.1.7) - 2026-04-26

### Other

- pin PixelFormat/SampleFormat discriminants + disable semver_check
- plan mid-stream ConfigChanged signal for Frame
- slim VideoFrame/AudioFrame — stream properties off the frame
- remove AudioFrame::layout() — layout is a stream property
- add ChannelLayout enum + AudioFrame/CodecParameters plumbing
- add Yuv422P12Le + Yuv444P12Le
- pin release-plz to patch-only bumps

### Added

- `PixelFormat::Yuv422P12Le` and `PixelFormat::Yuv444P12Le` — 12-bit
  4:2:2 and 4:4:4 planar YUV with little-endian 16-bit storage. Unblocks
  HEVC Main 12 4:2:2 / 4:4:4 surfaces in oxideav-h265.

## [0.1.6](https://github.com/OxideAV/oxideav-core/compare/v0.1.5...v0.1.6) - 2026-04-25

### Added

- add CodecParameters::subtitle() and ::data() builders

## [0.1.5](https://github.com/OxideAV/oxideav-core/compare/v0.1.4...v0.1.5) - 2026-04-25

### Other

- re-export Muxer trait from registry::container
- absorb codec/container/source/filter registries + RuntimeContext

## [0.1.4](https://github.com/OxideAV/oxideav-core/compare/v0.1.3...v0.1.4) - 2026-04-25

### Other

- add StreamFilter::reset() hook for seek barriers
- add StreamFilter trait + PortSpec + FilterContext
- bump thiserror 1 → 2

## [0.1.3](https://github.com/OxideAV/oxideav-core/compare/v0.1.2...v0.1.3) - 2026-04-20

### Added

- `options` module: `CodecOptions` (string key/value bag) + `OptionKind`,
  `OptionValue`, `OptionField`, `CodecOptionsStruct` trait, and a
  generic `parse_options::<T>()` that coerces the bag into a typed
  per-codec options struct using the struct's declared `SCHEMA`.
  Codec factories parse `CodecParameters::options` at init, so there's
  no per-packet overhead; strict validation rejects unknown keys and
  malformed values up front.
- `json-options` feature (off by default): adds a `serde_json`
  dependency and exposes `CodecOptions::from_json` /
  `from_json_value` / `parse_options_json`. Lets consumers such as
  `oxideav-pipeline` feed codec tuning in as JSON.
- `CodecParameters::options` field (`CodecOptions`) carrying codec
  tuning knobs. `matches_core` ignores it — tuning doesn't affect
  stream compatibility.

### Changed (breaking)

- `CodecParameters` is now `#[non_exhaustive]`. External crates that
  constructed it via `CodecParameters { ... }` struct-literal syntax
  must switch to the `::audio(id)` / `::video(id)` constructors (or
  functional-update `{ ..base }` syntax). The trade-off is that adding
  new fields from here on is no longer a semver break. Shipped under a
  patch version intentionally — downstream oxideav-* siblings pin
  `"0.1"` and widening them all to `"0.2"` in lockstep was not
  practical.

## [0.1.2](https://github.com/OxideAV/oxideav-core/compare/v0.1.1...v0.1.2) - 2026-04-19

### Other

- add PixelFormat::Cmyk
- release v0.2.0

## [0.1.1](https://github.com/OxideAV/oxideav-core/compare/v0.0.8...v0.1.1) - 2026-04-19

### Other

- core 0.1.1 — ProbeContext / ProbeFn / resolve_tag signature
- add ProbeContext + probe-confidence ProbeFn
- refresh README for 0.1 — add CodecTag/CodecResolver + bits module
- release v0.1.0
- oxideav-core 0.1.0

## [0.1.0](https://github.com/OxideAV/oxideav-core/compare/v0.0.8...v0.1.0) - 2026-04-19

### Other

- oxideav-core 0.1.0

## [0.0.8](https://github.com/OxideAV/oxideav-core/compare/v0.0.7...v0.0.8) - 2026-04-19

### Other

- wrap long assert! in NullCodecResolver test

## [0.0.6](https://github.com/OxideAV/oxideav-core/compare/v0.0.5...v0.0.6) - 2026-04-19

### Other

- add CodecTag enum for container → codec resolution

## [0.0.5](https://github.com/OxideAV/oxideav-core/compare/v0.0.4...v0.0.5) - 2026-04-19

### Other

- add read_unary + write_unary
