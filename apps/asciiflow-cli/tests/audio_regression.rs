mod audio_support;
use asciiflow_core::FrameSource;

#[test]
fn natural_font_aspect_changes_only_automatic_grid_geometry() {
    for (name, natural_cell) in [
        ("Inconsolata-Regular.ttf", [500, 1049]),
        ("Abel-Regular.ttf", [1339, 2610]),
    ] {
        let font = fixture("no-audio.mp4")
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("fonts")
            .join(name);
        for (height, expected_rows) in [(None, 8), (Some("12"), 12)] {
            let ws = Workspace::new();
            let report = ws.0.join("report.json");
            let mut cmd = command(&fixture("no-audio.mp4"), &ws.output(), "none");
            cmd.arg("--font")
                .arg(&font)
                .arg("--diagnostic-report")
                .arg(&report);
            if let Some(height) = height {
                cmd.args(["--height", height]);
            }
            success(&Process::start(&mut cmd).finish());
            let data: serde_json::Value =
                serde_json::from_slice(&std::fs::read(report).unwrap()).unwrap();
            assert_eq!(
                data["font"]["resolved_path"],
                serde_json::json!(font.canonicalize().unwrap())
            );
            assert_eq!(data["font"]["face_index"], 0);
            assert_eq!(
                data["font"]["natural_cell"],
                serde_json::json!(natural_cell)
            );
            assert_eq!(data["font"]["grid"], serde_json::json!([16, expected_rows]));
            assert_eq!(
                data["font"]["cell_pixels"],
                serde_json::json!([4, 64u32.div_ceil(expected_rows)])
            );
            let output = inspect(&ws.output());
            assert!(audio(&output).is_empty());
            assert_eq!(
                output.iter().find(|stream| stream.video).unwrap().codec,
                "h264"
            );
            let mut decoder = asciiflow_media::Decoder::open(ws.output()).unwrap();
            let mut frames = 0;
            while let Some(frame) = decoder.next_frame().unwrap() {
                assert_eq!((frame.desc().width, frame.desc().height), (64, 64));
                frames += 1;
            }
            assert_eq!(frames, 90, "{name}, height {height:?}");
            ws.assert_no_staging();
        }
    }
}

#[test]
fn terminal_output_is_stable_when_redirected_or_progress_disabled() {
    for flags in [&[][..], &["--no-progress"][..], &["--verbose"][..]] {
        let ws = Workspace::new();
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_asciiflow"))
            .arg(fixture("no-audio.mp4"))
            .arg(ws.output())
            .args([
                "--backend",
                "cpu",
                "--decode",
                "software",
                "--encode",
                "software",
                "--audio",
                "none",
                "--width",
                "16",
            ])
            .args(flags)
            .output()
            .unwrap();
        success(&result);
        for bytes in [&result.stdout, &result.stderr] {
            assert!(
                !bytes.contains(&b'\r') && !bytes.contains(&0x1b),
                "control output: {bytes:?}"
            );
        }
        let stdout = String::from_utf8_lossy(&result.stdout);
        assert!(stdout.contains("Output"), "{stdout}");
        if flags.contains(&"--verbose") {
            assert!(stdout.contains("Summary") && stdout.contains("Pipeline"));
        } else {
            assert!(stdout.starts_with("Done  ") && stdout.lines().count() == 2);
            let stderr = String::from_utf8_lossy(&result.stderr);
            assert!(stderr.contains("Input   ") && stderr.contains("Font    "));
            assert!(!stderr.contains("Processing"));
        }
    }
}

#[test]
fn font_name_face_override_rejects_without_output_and_inspection_has_no_ui() {
    let ws = Workspace::new();
    let result = command(&fixture("no-audio.mp4"), &ws.output(), "none")
        .args(["--font", "monospace", "--font-face-index", "0"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--font-face-index is only valid"));
    assert!(!ws.output().exists());
    ws.assert_no_staging();
    let result = command(&fixture("no-audio.mp4"), &ws.output(), "none")
        .arg("--capabilities")
        .output()
        .unwrap();
    success(&result);
    assert!(!String::from_utf8_lossy(&result.stderr).contains("Input   "));
    assert!(!String::from_utf8_lossy(&result.stderr).contains("Processing"));
}

#[test]
#[ignore = "set ASCIIFLOW_AUDIO_REFERENCE and ASCIIFLOW_AUDIO_CANDIDATE to retained files"]
fn retained_audio_pair_from_env() {
    let reference = std::path::PathBuf::from(
        std::env::var_os("ASCIIFLOW_AUDIO_REFERENCE").expect("reference path"),
    );
    let candidate = std::path::PathBuf::from(
        std::env::var_os("ASCIIFLOW_AUDIO_CANDIDATE").expect("candidate path"),
    );
    let source = inspect(&reference);
    let output = inspect(&candidate);
    let source_audio = audio(&source);
    let output_audio = audio(&output);
    assert!(!source_audio.is_empty(), "reference has no audio");
    assert_eq!(
        source_audio.len(),
        output_audio.len(),
        "audio stream count changed"
    );
    for (before, after) in source_audio.iter().zip(output_audio) {
        same_audio(before, after);
    }
    assert_audio_decodes(&candidate);
}

#[test]
fn hevc_av1_software_input_retains_audio_font_and_h264_output() {
    for name in ["hevc-main8-bframes.mp4", "av1-main8-nofilmgrain.mp4"] {
        let ws = Workspace::new();
        let root = fixture("single.mp4")
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_owned();
        let input = root.join("codecs").join(name);
        let result = Process::start(
            command(&input, &ws.output(), "copy")
                .arg("--font")
                .arg(root.join("fonts/Inconsolata-Regular.ttf")),
        )
        .finish();
        success(&result);
        let output = inspect(&ws.output());
        let video = output.iter().find(|s| s.video).unwrap();
        assert_eq!(video.codec, "h264");
        assert_eq!(video.packets.len(), 36);
        same_audio(audio(&inspect(&input))[0], audio(&output)[0]);
        let mut decoder = asciiflow_media::Decoder::open(ws.output()).unwrap();
        let mut count = 0;
        while decoder.next_frame().unwrap().is_some() {
            count += 1;
        }
        assert_eq!(count, 36);
        ws.assert_no_staging();
    }
}

#[test]
fn new_codec_ten_bit_failures_do_not_touch_existing_output() {
    for name in ["hevc-main10-reject.mp4", "av1-main10-reject.mp4"] {
        let ws = Workspace::new();
        std::fs::write(ws.output(), b"existing").unwrap();
        let input = fixture("single.mp4")
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("codecs")
            .join(name);
        let result = Process::start(&mut command(&input, &ws.output(), "none")).finish();
        assert!(!result.status.success());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("without a conversion path"),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing");
        ws.assert_no_staging();
    }
}

#[test]
fn container_inputs_convert_to_h264_with_explicit_audio_policies() {
    let root = fixture("single.mp4")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    for (name, codec) in [
        ("h264-aac.mkv", "aac"),
        ("mpeg4-mp3.avi", "mp3"),
        ("vp8-vorbis.webm", "vorbis"),
        ("vp9-opus.webm", "opus"),
    ] {
        let input = root.join("containers").join(name);
        let source = inspect(&input);
        let source_audio = audio(&source);
        assert_eq!(source_audio.len(), 1, "{name}");
        assert_eq!(source_audio[0].codec, codec, "{name}");
        for policy in ["none", "copy", "auto"] {
            let ws = Workspace::new();
            let result = Process::start(
                command(&input, &ws.output(), policy)
                    .arg("--font")
                    .arg(root.join("fonts/Inconsolata-Regular.ttf")),
            )
            .finish();
            assert!(
                result.status.success(),
                "{name}, {policy}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let output = inspect(&ws.output());
            let video = output.iter().find(|stream| stream.video).unwrap();
            assert_eq!(video.codec, "h264", "{name}, {policy}");
            assert_eq!(video.packets.len(), 30, "{name}, {policy}");
            let mut decoder = asciiflow_media::Decoder::open(ws.output()).unwrap();
            let mut frames = 0;
            while decoder.next_frame().unwrap().is_some() {
                frames += 1;
            }
            assert_eq!(frames, 30, "{name}, {policy}");
            let output_audio = audio(&output);
            if policy == "none" {
                assert!(output_audio.is_empty(), "{name}");
            } else {
                assert_eq!(output_audio.len(), 1, "{name}, {policy}");
                let before = source_audio[0];
                let after = output_audio[0];
                assert_eq!(
                    (&before.codec, before.rate, before.channels),
                    (&after.codec, after.rate, after.channels),
                    "{name}, {policy}"
                );
                assert_eq!(
                    before.packets.len(),
                    after.packets.len(),
                    "{name}, {policy}"
                );
                // This cross-container contract preserves payload/order and the
                // observable PTS/DTS timeline within one tick of each container.
                // It does not assert equivalent language/default flags or packet
                // durations, which AVI/Matroska and MP4 represent differently.
                // The existing stricter MP4 preservation oracle is unchanged.
                let tolerance = seconds(1, before) + seconds(1, after);
                for (index, (a, b)) in before.packets.iter().zip(&after.packets).enumerate() {
                    assert_eq!(a.data, b.data, "{name}, {policy}, packet {index}");
                    for (field, x, y) in [("PTS", a.pts, b.pts), ("DTS", a.dts, b.dts)] {
                        assert_ne!(x, ffmpeg_sys_next::AV_NOPTS_VALUE);
                        assert_ne!(y, ffmpeg_sys_next::AV_NOPTS_VALUE);
                        let difference = (seconds(x, before) - seconds(y, after)).abs();
                        assert!(
                            difference <= tolerance,
                            "{name}, {policy}, packet {index}, {field}: difference {difference}s exceeds {tolerance}s"
                        );
                    }
                }
                assert_audio_decodes(&ws.output());
            }
            ws.assert_no_staging();
        }
    }
}

#[test]
fn container_outputs_mkv_preserves_audio_packets_and_decodable_h264() {
    let root = fixture("single.mp4")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    for (name, extension) in [
        ("h264-aac.mkv", "mkv"),
        ("mpeg4-mp3.avi", "MKV"),
        ("vp8-vorbis.webm", "mkv"),
        ("vp9-opus.webm", "mkv"),
    ] {
        let input = root.join("containers").join(name);
        let source = inspect(&input);
        for policy in ["copy", "auto", "none"] {
            let ws = Workspace::new();
            let output = ws.0.join(format!("output.{extension}"));
            success(&Process::start(&mut command(&input, &output, policy)).finish());
            // Inspect the actual container signature, rather than trusting its suffix.
            assert_eq!(
                &std::fs::read(&output).unwrap()[..4],
                &[0x1a, 0x45, 0xdf, 0xa3]
            );
            let streams = inspect(&output);
            assert_eq!(
                streams.iter().find(|stream| stream.video).unwrap().codec,
                "h264"
            );
            let mut decoder = asciiflow_media::Decoder::open(&output).unwrap();
            let mut frames = 0;
            while let Some(frame) = decoder.next_frame().unwrap() {
                assert_eq!((frame.desc().width, frame.desc().height), (64, 64));
                frames += 1;
            }
            assert_eq!(frames, 30, "{name}, {policy}");
            if policy == "none" {
                assert!(audio(&streams).is_empty());
            } else {
                assert_mkv_audio_packets(&source, &streams);
                assert_audio_decodes(&output);
            }
            ws.assert_no_staging();
        }
    }
}

fn assert_mkv_audio_packets(before: &[Stream], after: &[Stream]) {
    let source = audio(before);
    let output = audio(after);
    assert_eq!(source.len(), output.len());
    for (track, (before, after)) in source.into_iter().zip(output).enumerate() {
        assert_eq!(
            (&before.codec, before.rate, before.channels),
            (&after.codec, after.rate, after.channels)
        );
        assert_eq!(before.packets.len(), after.packets.len());
        // Matroska's millisecond time base may quantize the source timestamps.
        // Payload and packet order remain exact; do not weaken same_audio's MP4 contract.
        let tolerance = seconds(1, before) + seconds(1, after);
        for (index, (a, b)) in before.packets.iter().zip(&after.packets).enumerate() {
            assert_eq!(a.data, b.data, "audio track {track}, packet {index}");
            for (field, x, y) in [("PTS", a.pts, b.pts), ("DTS", a.dts, b.dts)] {
                assert_ne!(x, ffmpeg_sys_next::AV_NOPTS_VALUE);
                assert_ne!(y, ffmpeg_sys_next::AV_NOPTS_VALUE);
                let difference = (seconds(x, before) - seconds(y, after)).abs();
                assert!(
                    difference <= tolerance,
                    "audio track {track}, packet {index}, {field}: difference {difference}s exceeds {tolerance}s"
                );
            }
        }
    }
}

#[test]
fn container_outputs_mkv_keeps_multiple_audio_tracks_and_metadata() {
    let ws = Workspace::new();
    let input = fixture("multiple.mp4");
    let output = ws.0.join("multiple.mkv");
    success(&Process::start(&mut command(&input, &output, "copy")).finish());
    let source = inspect(&input);
    let streams = inspect(&output);
    assert_mkv_audio_packets(&source, &streams);
    let tracks = audio(&streams);
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].language.as_deref(), Some("jpn"));
    assert_eq!(tracks[1].language.as_deref(), Some("eng"));
    assert!(tracks[0].default);
    assert!(!tracks[1].default);
    assert_ne!(tracks[0].packets[1].data, tracks[1].packets[1].data);
    assert_audio_decodes(&output);
    ws.assert_no_staging();
}

#[test]
fn container_outputs_mkv_preserves_relative_av_start_offset() {
    let ws = Workspace::new();
    let input = fixture("offset.mp4");
    let output = ws.0.join("offset.mkv");
    success(&Process::start(&mut command(&input, &output, "copy")).finish());
    let source = inspect(&input);
    let streams = inspect(&output);
    assert_mkv_audio_packets(&source, &streams);
    let delta = |streams: &[Stream]| {
        let audio = audio(streams)[0];
        let video = streams.iter().find(|stream| stream.video).unwrap();
        seconds(audio.packets[0].pts, audio)
            - seconds(
                video.packets.iter().map(|packet| packet.pts).min().unwrap(),
                video,
            )
    };
    // Each stream may round once to the target container's time base.
    let tolerance: f64 = [&source, &streams]
        .into_iter()
        .map(|streams| {
            seconds(1, audio(streams)[0])
                + seconds(1, streams.iter().find(|stream| stream.video).unwrap())
        })
        .sum();
    assert!(delta(&source) > 0.4);
    assert!((delta(&source) - delta(&streams)).abs() <= tolerance);
    assert_audio_decodes(&output);
    ws.assert_no_staging();
}

#[test]
fn container_outputs_mkv_accepts_wavpack_rejected_by_mp4() {
    let ws = Workspace::new();
    let input = fixture("single.mp4")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("containers/h264-wavpack.mkv");
    let source = inspect(&input);
    assert_eq!(audio(&source)[0].codec, "wavpack");
    std::fs::write(ws.output(), b"existing-output").unwrap();
    let rejected = Process::start(&mut command(&input, &ws.output(), "copy")).finish();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("--audio copy"));
    assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing-output");
    ws.assert_no_staging();
    for policy in ["copy", "auto"] {
        let output = ws.0.join(format!("wavpack-{policy}.mkv"));
        let result = Process::start(&mut command(&input, &output, policy)).finish();
        success(&result);
        assert!(!String::from_utf8_lossy(&result.stderr).contains("skipped"));
        let streams = inspect(&output);
        assert_mkv_audio_packets(&source, &streams);
        assert_audio_decodes(&output);
        let mut decoder = asciiflow_media::Decoder::open(&output).unwrap();
        let mut frames = 0;
        while decoder.next_frame().unwrap().is_some() {
            frames += 1;
        }
        assert_eq!(frames, 30);
        ws.assert_no_staging();
    }
}

#[test]
fn container_outputs_invalid_extension_same_input_and_commit_failure_preserve_targets() {
    let ws = Workspace::new();
    let unsupported = ws.0.join("output.webm");
    std::fs::write(&unsupported, b"existing-output").unwrap();
    let result =
        Process::start(&mut command(&fixture("single.mp4"), &unsupported, "none")).finish();
    assert!(!result.status.success());
    assert_eq!(std::fs::read(&unsupported).unwrap(), b"existing-output");
    ws.assert_no_staging();

    let input = ws.0.join("input.mkv");
    std::fs::copy(
        fixture("single.mp4")
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("containers/h264-aac.mkv"),
        &input,
    )
    .unwrap();
    let original = std::fs::read(&input).unwrap();
    let result = Process::start(&mut command(&input, &input, "none")).finish();
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("input and output must be different paths")
    );
    assert_eq!(std::fs::read(&input).unwrap(), original);
    ws.assert_no_staging();

    let directory = ws.0.join("directory.mkv");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join("sentinel"), b"existing-output").unwrap();
    let result = Process::start(&mut command(&fixture("single.mp4"), &directory, "none")).finish();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("failed to atomically commit output"));
    assert!(directory.is_dir());
    assert_eq!(
        std::fs::read(directory.join("sentinel")).unwrap(),
        b"existing-output"
    );
    ws.assert_no_staging();
}

#[test]
fn pq_requires_explicit_ten_bit_output_before_staging() {
    let ws = Workspace::new();
    std::fs::write(ws.output(), b"existing").unwrap();
    let input = fixture("single.mp4")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("codecs/hevc-main10-pq-qualified.mp4");
    let result = Process::start(&mut command(&input, &ws.output(), "none")).finish();
    assert!(!result.status.success());
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(
        error.contains("HDR PQ preservation requires explicit 10-bit HEVC or AV1 output"),
        "{error}"
    );
    assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing");
    ws.assert_no_staging();
}

#[test]
fn explicit_main10_pq_rejects_cpu_and_software_decode_before_staging() {
    let input = fixture("single.mp4")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("codecs/hevc-main10-pq-qualified.mp4");
    for codec in ["hevc", "av1"] {
        for forbidden in [["--backend", "cpu"], ["--decode", "software"]] {
            let ws = Workspace::new();
            std::fs::write(ws.output(), b"existing").unwrap();
            let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_asciiflow"));
            cmd.arg(&input)
                .arg(ws.output())
                .args([
                    "--output-codec",
                    codec,
                    "--output-bit-depth",
                    "10",
                    "--audio",
                    "none",
                    "--no-progress",
                ])
                .args(forbidden);
            cmd.stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());
            let result = Process::start(&mut cmd).finish();
            assert!(!result.status.success(), "{codec} {forbidden:?}");
            let error = String::from_utf8_lossy(&result.stderr);
            assert!(
                error.contains("HDR PQ preservation requires Vulkan PQ processing, VAAPI decode/encode and both P010 interop paths"),
                "{codec} {forbidden:?}: {error}"
            );
            assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing");
            ws.assert_no_staging();
        }
    }
}

#[test]
fn unsupported_color_semantics_fail_before_output_staging() {
    for (name, expected) in [
        (
            "av1-main10-pq.mp4",
            "HDR PQ preservation requires explicitly resolved left-sited limited BT.2020 NCL/PQ",
        ),
        ("hevc-main10-hlg.mp4", "HDR HLG input detected"),
        (
            "hevc-main10-bt2020-sdr.mp4",
            "wide-gamut SDR input detected",
        ),
        (
            "hevc-main10-unspecified.mp4",
            "color semantics cannot be resolved",
        ),
        (
            "hevc-main10-sdr-full.mp4",
            "full-range input is not qualified",
        ),
        (
            "hevc-main10-pq-bt709-conflict.mp4",
            "conflicting color metadata",
        ),
    ] {
        let ws = Workspace::new();
        std::fs::write(ws.output(), b"existing").unwrap();
        let input = fixture("single.mp4")
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("codecs")
            .join(name);
        let result = Process::start(&mut command(&input, &ws.output(), "none")).finish();
        assert!(!result.status.success(), "{name}");
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains(expected), "{name}: {error}");
        assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing", "{name}");
        ws.assert_no_staging();
    }
}

#[test]
fn explain_plan_reports_detected_hdr_before_rejection() {
    let input = fixture("single.mp4")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("codecs/av1-main10-pq.mp4");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_asciiflow"));
    cmd.arg(input).arg("--explain-plan");
    cmd.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let result = Process::start(&mut cmd).finish();
    assert!(!result.status.success());
    let output = String::from_utf8_lossy(&result.stdout);
    assert!(output.contains("dynamic range: HdrPq"), "{output}");
    assert!(
        output.contains("processing support: Err(UnsupportedHdrPq)"),
        "{output}"
    );
}

#[test]
fn explicit_font_failures_preserve_output_and_capabilities_remain_font_independent() {
    for failure in ["missing", "invalid", "missing-glyph"] {
        let ws = Workspace::new();
        std::fs::write(ws.output(), b"existing output").unwrap();
        let font = match failure {
            "missing" => ws.0.join("missing.ttf"),
            "invalid" => {
                let path = ws.0.join("invalid.ttf");
                std::fs::write(&path, b"not a font").unwrap();
                path
            }
            _ => fixture("single.mp4")
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("fonts/Abel-Regular.ttf"),
        };
        let mut cmd = command(&fixture("single.mp4"), &ws.output(), "copy");
        cmd.arg("--font").arg(&font);
        if failure == "missing-glyph" {
            cmd.args(["--charset", " A\u{10ffff}"]);
        }
        let result = Process::start(&mut cmd).finish();
        assert!(!result.status.success(), "{failure}");
        let error = String::from_utf8_lossy(&result.stderr);
        let expected = match failure {
            "missing" => "FontFileMissing",
            "invalid" => "invalid.ttf",
            _ => "missing glyph",
        };
        assert!(error.contains(expected), "{failure}: {error}");
        assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing output");
        ws.assert_no_staging();
        cmd.arg("--capabilities");
        success(&Process::start(&mut cmd).finish());
    }
}

#[test]
fn freetype_keeps_video_geometry_frame_count_and_audio_contract() {
    let ws = Workspace::new();
    let font = fixture("single.mp4")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fonts/Inconsolata-Regular.ttf");
    let result = Process::start(
        command(&fixture("single.mp4"), &ws.output(), "copy")
            .arg("--font")
            .arg(font),
    )
    .finish();
    success(&result);
    let output = inspect(&ws.output());
    same_audio(
        audio(&inspect(&fixture("single.mp4")))[0],
        audio(&output)[0],
    );
    assert_eq!(output.iter().find(|s| s.video).unwrap().packets.len(), 90);
    ws.assert_no_staging();
}
use audio_support::*;

#[test]
fn audio_copy_preserves_aac_payload_metadata_and_decodable_video() {
    let (ws, result) = run("single.mp4", "copy");
    success(&result);
    let input = inspect(&fixture("single.mp4"));
    let output = inspect(&ws.output());
    assert_eq!(output.iter().filter(|s| s.video).count(), 1);
    assert_eq!(audio(&output).len(), 1);
    let track = audio(&output)[0];
    assert_eq!(
        (
            &*track.codec,
            track.rate,
            track.channels,
            track.language.as_deref(),
            track.default
        ),
        ("aac", 48000, 1, Some("jpn"), true)
    );
    same_audio(audio(&input)[0], track);
    assert_audio_decodes(&ws.output());
    let mut decoder = asciiflow_media::Decoder::open(ws.output()).unwrap();
    let mut frames = 0;
    while decoder.next_frame().unwrap().is_some() {
        frames += 1;
    }
    assert_eq!(frames, 90);
}

#[test]
fn audio_auto_and_copy_and_repeated_runs_preserve_identical_audio() {
    let (one, result) = run("single.mp4", "copy");
    success(&result);
    let reference = inspect(&one.output());
    for policy in ["auto", "copy"] {
        let (ws, result) = run("single.mp4", policy);
        success(&result);
        same_audio(audio(&reference)[0], audio(&inspect(&ws.output()))[0]);
    }
}

#[test]
fn audio_none_produces_video_only() {
    let (ws, result) = run("single.mp4", "none");
    success(&result);
    let output = inspect(&ws.output());
    assert!(audio(&output).is_empty());
    assert_eq!(output.iter().filter(|s| s.video).count(), 1);
}

#[test]
fn video_only_input_succeeds_for_all_audio_policies() {
    for policy in ["auto", "copy", "none"] {
        let (ws, result) = run("no-audio.mp4", policy);
        success(&result);
        assert!(audio(&inspect(&ws.output())).is_empty());
    }
}

#[test]
fn multiple_audio_tracks_keep_order_identity_and_packet_routing() {
    let (ws, result) = run("multiple.mp4", "copy");
    success(&result);
    let input = inspect(&fixture("multiple.mp4"));
    let output = inspect(&ws.output());
    let tracks = audio(&output);
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].language.as_deref(), Some("jpn"));
    assert_eq!(tracks[1].language.as_deref(), Some("eng"));
    assert!(tracks[0].default);
    assert!(!tracks[1].default);
    assert_ne!(tracks[0].packets[1].data, tracks[1].packets[1].data);
    for (a, b) in audio(&input).into_iter().zip(tracks) {
        same_audio(a, b);
    }
}

#[test]
fn audio_auto_skips_only_muxer_confirmed_incompatible_streams() {
    for name in ["mixed.mkv", "incompatible.mkv"] {
        let decoder = asciiflow_media::Decoder::open(fixture(name)).unwrap();
        assert!(
            decoder
                .info()
                .audio_streams
                .iter()
                .any(|s| !s.mp4_compatible),
            "fixture codec is no longer rejected by the actual muxer"
        );
        let selected = decoder
            .info()
            .audio_streams
            .iter()
            .filter(|s| s.mp4_compatible)
            .count();
        let (ws, result) = run(name, "auto");
        success(&result);
        assert_eq!(audio(&inspect(&ws.output())).len(), selected);
        let warning = String::from_utf8_lossy(&result.stderr);
        assert!(
            warning.contains("Warning")
                && warning.contains("pcm_mulaw")
                && warning.contains("skipped")
        );
    }
}

#[test]
fn audio_copy_incompatibility_preserves_destination_and_removes_staging() {
    for existing in [false, true] {
        let ws = Workspace::new();
        if existing {
            std::fs::write(ws.output(), b"existing destination").unwrap();
        }
        let result =
            Process::start(&mut command(&fixture("mixed.mkv"), &ws.output(), "copy")).finish();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("--audio copy"));
        if existing {
            assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing destination");
        } else {
            assert!(!ws.output().exists());
        }
        ws.assert_no_staging();
    }
}

#[test]
fn audio_passthrough_preserves_relative_av_start_offset() {
    let (ws, result) = run("offset.mp4", "copy");
    success(&result);
    let delta = |streams: &[Stream]| {
        let a = audio(streams)[0];
        let v = streams.iter().find(|s| s.video).unwrap();
        seconds(a.packets[0].pts, a) - seconds(v.packets.iter().map(|p| p.pts).min().unwrap(), v)
    };
    let input = inspect(&fixture("offset.mp4"));
    let output = inspect(&ws.output());
    assert!(delta(&input) > 0.4);
    assert!((delta(&input) - delta(&output)).abs() <= 1.0 / 48000.0);
    same_audio(audio(&input)[0], audio(&output)[0]);
}

#[test]
fn unequal_stream_durations_drain_both_tracks_without_trimming_or_padding() {
    for name in ["audio-longer.mp4", "video-longer.mp4", "short-video.mp4"] {
        let (ws, result) = run(name, "copy");
        success(&result);
        let input = inspect(&fixture(name));
        let output = inspect(&ws.output());
        same_audio(audio(&input)[0], audio(&output)[0]);
        assert_eq!(
            input.iter().find(|s| s.video).unwrap().packets.len(),
            output.iter().find(|s| s.video).unwrap().packets.len()
        );
    }
}

#[test]
fn video_frame_limit_retains_the_complete_audio_track() {
    let ws = Workspace::new();
    let result = Process::start(
        command(&fixture("single.mp4"), &ws.output(), "copy").args(["--max-frames", "30"]),
    )
    .finish();
    success(&result);
    let output = inspect(&ws.output());
    assert_eq!(output.iter().find(|s| s.video).unwrap().packets.len(), 30);
    same_audio(
        audio(&inspect(&fixture("single.mp4")))[0],
        audio(&output)[0],
    );
    ws.assert_no_staging();
}

#[test]
fn non_audio_extra_stream_is_not_copied() {
    let (ws, result) = run("extra-stream.mp4", "copy");
    success(&result);
    let output = inspect(&ws.output());
    assert_eq!(output.len(), 2);
    same_audio(
        audio(&inspect(&fixture("extra-stream.mp4")))[0],
        audio(&output)[0],
    );
}

#[test]
fn audio_only_input_is_rejected_without_creating_output() {
    let (ws, result) = run("audio-only.mp4", "copy");
    assert!(!result.status.success());
    assert!(!ws.output().exists());
    assert!(String::from_utf8_lossy(&result.stderr).contains("video"));
}

#[test]
fn cfr_discontinuity_with_audio_is_a_terminal_safe_failure() {
    let (ws, result) = run("discontinuous.mp4", "copy");
    assert!(!result.status.success());
    assert!(!ws.output().exists());
    assert!(String::from_utf8_lossy(&result.stderr).contains("CFR"));
}

#[test]
fn audio_capabilities_and_explanations_report_selection_and_skips() {
    for (name, policy, keyword) in [
        ("single.mp4", "copy", "jpn"),
        ("multiple.mp4", "auto", "eng"),
        ("incompatible.mkv", "auto", "skipped"),
        ("single.mp4", "none", "no audio"),
    ] {
        let ws = Workspace::new();
        let mut cmd = command(&fixture(name), &ws.output(), policy);
        cmd.args(["--capabilities", "--explain-plan"]);
        let result = Process::start(&mut cmd).finish();
        success(&result);
        let text = String::from_utf8_lossy(&result.stdout);
        assert!(text.contains("Audio plan") && text.contains(keyword));
        assert!(!ws.output().exists());
        ws.assert_no_staging();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn sigint_with_audio_preserves_existing_output_and_cleans_staging() {
    let ws = Workspace::new();
    cancel_preserving_output(
        &ws,
        &ws.output(),
        command(&fixture("long.mp4"), &ws.output(), "copy"),
    );
}

#[cfg(target_os = "linux")]
#[test]
fn container_outputs_mkv_sigint_preserves_existing_output_and_cleans_staging() {
    let ws = Workspace::new();
    let output = ws.0.join("output.mkv");
    cancel_preserving_output(&ws, &output, command(&fixture("long.mp4"), &output, "copy"));
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires Intel VAAPI/Vulkan and a retained 3000-frame benchmark input"]
fn av1_full_interop_sigint_preserves_output_and_next_run_initializes() {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/interop-fixtures/h264-testsrc2-3000-loop.mp4");
    let ws = Workspace::new();
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_asciiflow"));
    command
        .arg(&input)
        .arg(ws.output())
        .args([
            "--backend",
            "vulkan",
            "--decode",
            "vaapi",
            "--encode",
            "vaapi",
            "--output-codec",
            "av1",
            "--vaapi-vulkan-input-interop",
            "on",
            "--vaapi-vulkan-output-interop",
            "on",
            "--audio",
            "none",
            "--width",
            "80",
            "--no-progress",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    cancel_preserving_output(&ws, &ws.output(), command);

    let followup = Workspace::new();
    let mut next = std::process::Command::new(env!("CARGO_BIN_EXE_asciiflow"));
    next.arg(&input)
        .arg(followup.output())
        .args([
            "--backend",
            "vulkan",
            "--decode",
            "vaapi",
            "--encode",
            "vaapi",
            "--output-codec",
            "av1",
            "--vaapi-vulkan-input-interop",
            "on",
            "--vaapi-vulkan-output-interop",
            "on",
            "--audio",
            "none",
            "--width",
            "80",
            "--max-frames",
            "3",
            "--no-progress",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    success(&Process::start(&mut next).finish());
    followup.assert_no_staging();
}

#[cfg(target_os = "linux")]
fn cancel_preserving_output(
    ws: &Workspace,
    output: &std::path::Path,
    mut command: std::process::Command,
) {
    std::fs::write(output, b"existing-output").unwrap();
    let process = Process::start(&mut command);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let writing = std::fs::read_dir(&ws.0)
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .contains("asciiflow-part")
                    && entry.metadata().unwrap().len() > 8192
            });
        if writing {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "pipeline did not enter packet writing"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(unsafe { libc::kill(process.pid() as i32, libc::SIGINT) }, 0);
    let result = process.finish();
    assert_eq!(
        result.status.code(),
        Some(130),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(std::fs::read(output).unwrap(), b"existing-output");
    ws.assert_no_staging();
}

#[cfg(target_os = "linux")]
#[test]
fn buffered_output_failure_with_audio_preserves_existing_output() {
    use std::os::unix::process::CommandExt;
    let ws = Workspace::new();
    std::fs::write(ws.output(), b"existing-output").unwrap();
    let mut cmd = command(&fixture("single.mp4"), &ws.output(), "copy");
    unsafe {
        cmd.pre_exec(|| {
            libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
            let limit = libc::rlimit {
                rlim_cur: 16384,
                rlim_max: 16384,
            };
            if libc::setrlimit(libc::RLIMIT_FSIZE, &limit) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let result = Process::start(&mut cmd).finish();
    assert!(!result.status.success());
    let message = String::from_utf8_lossy(&result.stderr);
    assert!(
        message.contains("File too large") && !message.contains("channel disconnected"),
        "{message}"
    );
    assert_eq!(std::fs::read(ws.output()).unwrap(), b"existing-output");
    ws.assert_no_staging();
}

#[test]
#[ignore = "60-second media stress; run explicitly to check completion without hardware"]
fn long_audio_stream_completes_without_deadlock_or_packet_loss() {
    let (ws, result) = run("long.mp4", "copy");
    success(&result);
    same_audio(
        audio(&inspect(&fixture("long.mp4")))[0],
        audio(&inspect(&ws.output()))[0],
    );
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires real Intel VAAPI/Vulkan interop and Khronos validation layer"]
fn intel_audio_parity_validation_and_cancellation() {
    fn hardware(input: &std::path::Path, output: &std::path::Path) -> std::process::Command {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_asciiflow"));
        command
            .arg(input)
            .arg(output)
            .args([
                "--backend",
                "vulkan",
                "--decode",
                "vaapi",
                "--encode",
                "vaapi",
                "--input-interop",
                "on",
                "--output-interop",
                "on",
                "--audio",
                "copy",
                "--width",
                "16",
                "--no-progress",
            ])
            .env("ASCIIFLOW_VULKAN_VALIDATION", "1")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        command
    }
    let (software, result) = run("single.mp4", "copy");
    success(&result);
    let gpu = Workspace::new();
    let result = Process::start(&mut hardware(&fixture("single.mp4"), &gpu.output())).finish();
    success(&result);
    let diagnostics = String::from_utf8_lossy(&result.stderr);
    assert!(
        !diagnostics.contains("VUID-") && !diagnostics.contains("Validation Error"),
        "{diagnostics}"
    );
    same_audio(
        audio(&inspect(&software.output()))[0],
        audio(&inspect(&gpu.output()))[0],
    );
    gpu.assert_no_staging();
    let cancelled = Workspace::new();
    cancel_preserving_output(
        &cancelled,
        &cancelled.output(),
        hardware(&fixture("long.mp4"), &cancelled.output()),
    );
}
