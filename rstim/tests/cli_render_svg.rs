use std::io::Write;
use std::process::{Command, Stdio};

fn rstim_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rstim"))
}

fn run_render_svg_with_stdin_args(args: &[&str], stdin_data: &str) -> std::process::Output {
    let mut cmd = rstim_cmd();
    let mut child = cmd
        .arg("render_svg")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin_data.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn run_render_svg_with_stdin(stdin_data: &str) -> std::process::Output {
    run_render_svg_with_stdin_args(&[], stdin_data)
}

#[test]
fn render_svg_writes_svg_from_stdin_and_file() {
    let circuit = "H 0\nCX 0 1\nTICK\nM 0\n";

    let stdout_output = run_render_svg_with_stdin(circuit);
    assert!(
        stdout_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&stdout_output.stderr)
    );
    assert!(
        stdout_output.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&stdout_output.stderr)
    );
    let stdout_svg = String::from_utf8(stdout_output.stdout).unwrap();
    assert!(
        stdout_svg.starts_with("<svg"),
        "stdout should start with <svg: {stdout_svg}"
    );
    for marker in ["q0", "H", "M"] {
        assert!(
            stdout_svg.contains(marker),
            "stdout SVG missing marker {marker}: {stdout_svg}"
        );
    }

    let input = tempfile::NamedTempFile::new().unwrap();
    let output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(input.path(), circuit).unwrap();
    let file_output = rstim_cmd()
        .arg("render_svg")
        .arg("--in")
        .arg(input.path())
        .arg("--out")
        .arg(output.path())
        .output()
        .unwrap();
    assert!(
        file_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&file_output.stderr)
    );
    assert!(
        file_output.stdout.is_empty(),
        "file-output run should not write stdout: {}",
        String::from_utf8_lossy(&file_output.stdout)
    );
    let file_svg = std::fs::read_to_string(output.path()).unwrap();
    assert!(
        file_svg.starts_with("<svg"),
        "file SVG should start with <svg: {file_svg}"
    );
    for marker in ["q0", "H", "M"] {
        assert!(
            file_svg.contains(marker),
            "file SVG missing marker {marker}: {file_svg}"
        );
    }

    let bad_input = tempfile::NamedTempFile::new().unwrap();
    let protected_output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(bad_input.path(), "REPEAT nope {\n  M 0\n}\n").unwrap();
    std::fs::write(protected_output.path(), "existing output should remain").unwrap();
    let bad_output = rstim_cmd()
        .arg("render_svg")
        .arg("--in")
        .arg(bad_input.path())
        .arg("--out")
        .arg(protected_output.path())
        .output()
        .unwrap();
    assert!(
        !bad_output.status.success(),
        "invalid Stim syntax should fail"
    );
    let stderr = String::from_utf8_lossy(&bad_output.stderr);
    assert!(
        stderr.contains("bad repeat count") || stderr.contains("line 1"),
        "stderr should name the parse error: {stderr}"
    );
    let protected_text = std::fs::read_to_string(protected_output.path()).unwrap();
    assert_eq!(protected_text, "existing output should remain");
}

#[test]
fn render_svg_highlight_dem_error_draws_query_markers() {
    let circuit = "X_ERROR(0.1) 0\nM 0\nDETECTOR rec[-1]\n";

    let plain_output = run_render_svg_with_stdin(circuit);
    assert!(
        plain_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&plain_output.stderr)
    );
    let plain_svg = String::from_utf8(plain_output.stdout).unwrap();
    assert!(
        plain_svg.starts_with("<svg"),
        "plain SVG should start with <svg: {plain_svg}"
    );
    assert!(
        !plain_svg.contains(">X</text>"),
        "plain SVG should not contain source highlight marker text: {plain_svg}"
    );
    assert!(
        !plain_svg.contains(">D0</text>"),
        "plain SVG should not contain symptom highlight marker text: {plain_svg}"
    );

    let input = tempfile::NamedTempFile::new().unwrap();
    let output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(input.path(), circuit).unwrap();
    let highlighted_output = rstim_cmd()
        .arg("render_svg")
        .arg("--highlight_dem_error")
        .arg("0")
        .arg("--in")
        .arg(input.path())
        .arg("--out")
        .arg(output.path())
        .output()
        .unwrap();
    assert!(
        highlighted_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&highlighted_output.stderr)
    );
    assert!(
        highlighted_output.stdout.is_empty(),
        "file-output run should not write stdout: {}",
        String::from_utf8_lossy(&highlighted_output.stdout)
    );

    let highlighted_svg = std::fs::read_to_string(output.path()).unwrap();
    assert!(
        highlighted_svg.starts_with("<svg"),
        "highlighted SVG should start with <svg: {highlighted_svg}"
    );
    for marker in ["q0", "XE", "M", "DETECTOR", ">X</text>", ">D0</text>"] {
        assert!(
            highlighted_svg.contains(marker),
            "highlighted SVG missing marker {marker}: {highlighted_svg}"
        );
    }
    for marker in [
        "class=\"annotation annotation-preset-danger\"",
        "data-style-preset=\"danger\"",
        "data-style-highlight=\"true\"",
        "data-annotation-tags=\"dem-origin query-result\"",
        "data-annotation-tags=\"dem-symptom query-result\"",
    ] {
        assert!(
            highlighted_svg.contains(marker),
            "highlighted SVG missing style marker {marker}: {highlighted_svg}"
        );
        assert!(
            !plain_svg.contains(marker),
            "plain SVG should not contain highlight style marker {marker}: {plain_svg}"
        );
    }
    assert!(
        !plain_svg.contains(">X</text>") && highlighted_svg.contains(">X</text>"),
        "source highlight text should only appear in highlighted SVG"
    );
    assert!(
        !plain_svg.contains(">D0</text>") && highlighted_svg.contains(">D0</text>"),
        "symptom highlight text should only appear in highlighted SVG"
    );

    let protected_output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(protected_output.path(), "existing output should remain").unwrap();
    let invalid_output = rstim_cmd()
        .arg("render_svg")
        .arg("--highlight_dem_error")
        .arg("99")
        .arg("--in")
        .arg(input.path())
        .arg("--out")
        .arg(protected_output.path())
        .output()
        .unwrap();
    assert!(
        !invalid_output.status.success(),
        "out-of-range DEM query should fail"
    );
    let stderr = String::from_utf8_lossy(&invalid_output.stderr);
    assert!(
        stderr.contains("DEM error index out of range"),
        "stderr should report out-of-range DEM index: {stderr}"
    );
    let protected_text = std::fs::read_to_string(protected_output.path()).unwrap();
    assert_eq!(protected_text, "existing output should remain");

    std::fs::write(protected_output.path(), "existing output should remain").unwrap();
    let incompatible_output = rstim_cmd()
        .arg("render_svg")
        .arg("--highlight_dem_error")
        .arg("0")
        .arg("--sample_shot")
        .arg("--seed")
        .arg("7")
        .arg("--in")
        .arg(input.path())
        .arg("--out")
        .arg(protected_output.path())
        .output()
        .unwrap();
    assert!(
        !incompatible_output.status.success(),
        "highlight DEM and sample-shot modes should be mutually exclusive"
    );
    let stderr = String::from_utf8_lossy(&incompatible_output.stderr);
    assert!(
        stderr.contains("--sample_shot cannot be combined with --highlight_dem_error"),
        "stderr should explain highlight/sample compatibility: {stderr}"
    );
    let protected_text = std::fs::read_to_string(protected_output.path()).unwrap();
    assert_eq!(protected_text, "existing output should remain");
}

#[test]
fn render_svg_sample_shot_draws_seeded_annotations() {
    let circuit = "DEPOLARIZE1(1) 0\nLOSS(1) 1\nLOSS(1) 2\nM 1\nMRL 2\nDETECTOR rec[-3]\n";

    let stdout_output = run_render_svg_with_stdin_args(&["--sample_shot", "--seed", "7"], circuit);
    assert!(
        stdout_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&stdout_output.stderr)
    );
    let stdout_svg = String::from_utf8(stdout_output.stdout).unwrap();
    assert!(
        stdout_svg.starts_with("<svg"),
        "sample-shot stdout should start with <svg: {stdout_svg}"
    );

    for marker in [
        "q0",
        ">D1</text>",
        ">LOSS</text>",
        ">M</text>",
        ">MRL</text>",
        ">DETECTOR</text>",
    ] {
        assert!(
            stdout_svg.contains(marker),
            "sample-shot SVG missing base circuit marker {marker}: {stdout_svg}"
        );
    }
    assert!(
        !stdout_svg.contains("marker:"),
        "sample-shot SVG should show sample results without marker prefixes: {stdout_svg}"
    );
    for marker in [
        ">X</text>",
        ">L</text>",
        ">1[L]</text>",
        ">L=1 | M=1[L]</text>",
    ] {
        assert!(
            stdout_svg.contains(marker),
            "sample-shot SVG missing annotation marker {marker}: {stdout_svg}"
        );
    }
    assert!(
        !stdout_svg.contains(">D0</text>"),
        "flipped detector sample should color the block instead of rendering blue marker text: {stdout_svg}"
    );
    for marker in [
        "class=\"annotation annotation-preset-danger\"",
        "data-style-preset=\"danger\"",
        "stroke=\"#2563eb\" fill=\"#dbeafe\"",
    ] {
        assert!(
            stdout_svg.contains(marker),
            "sample-shot SVG missing annotation style marker {marker}: {stdout_svg}"
        );
    }

    let input = tempfile::NamedTempFile::new().unwrap();
    let first_output = tempfile::NamedTempFile::new().unwrap();
    let second_output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(input.path(), circuit).unwrap();

    for out_path in [first_output.path(), second_output.path()] {
        let file_output = rstim_cmd()
            .arg("render_svg")
            .arg("--sample_shot")
            .arg("--seed")
            .arg("7")
            .arg("--in")
            .arg(input.path())
            .arg("--out")
            .arg(out_path)
            .output()
            .unwrap();
        assert!(
            file_output.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&file_output.stderr)
        );
        assert!(
            file_output.stdout.is_empty(),
            "sample-shot file-output run should not write stdout: {}",
            String::from_utf8_lossy(&file_output.stdout)
        );
    }

    let first_svg = std::fs::read_to_string(first_output.path()).unwrap();
    let second_svg = std::fs::read_to_string(second_output.path()).unwrap();
    assert_eq!(
        first_svg, second_svg,
        "same seed and input should produce deterministic SVG annotations"
    );
    assert_eq!(
        stdout_svg, first_svg,
        "stdin/stdout and --in/--out sample-shot paths should render the same SVG"
    );

    let protected_output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(protected_output.path(), "existing svg should remain").unwrap();
    let bad_output = run_render_svg_with_stdin_args(
        &[
            "--seed",
            "7",
            "--out",
            protected_output.path().to_str().unwrap(),
        ],
        "M 0\n",
    );
    assert!(
        !bad_output.status.success(),
        "--seed without --sample_shot should fail"
    );
    let stderr = String::from_utf8_lossy(&bad_output.stderr);
    assert!(
        stderr.contains("--seed is only supported with --sample_shot"),
        "stderr should explain sample-shot seed compatibility: {stderr}"
    );
    let protected_text = std::fs::read_to_string(protected_output.path()).unwrap();
    assert_eq!(protected_text, "existing svg should remain");
}

#[test]
fn render_svg_sample_supports_heralded_measurement_sources() {
    let rendered_output = tempfile::NamedTempFile::new().unwrap();
    let output = run_render_svg_with_stdin_args(
        &[
            "--sample_shot",
            "--seed",
            "7",
            "--out",
            rendered_output.path().to_str().unwrap(),
        ],
        "HERALDED_ERASE(1) 0\nDETECTOR rec[-1]\n",
    );

    assert!(
        output.status.success(),
        "heralded sample visualization should render: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let svg = std::fs::read_to_string(rendered_output.path()).unwrap();
    for marker in ["HERALDED_ERASE", "m1", "D0 = m1", "sample-trace"] {
        assert!(svg.contains(marker), "rendered SVG is missing {marker}: {svg}");
    }
}

#[test]
fn render_svg_sample_export_errors_preserve_existing_output() {
    let protected_output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(protected_output.path(), "existing svg should remain").unwrap();

    let output = run_render_svg_with_stdin_args(
        &[
            "--sample_shot",
            "--seed",
            "7",
            "--out",
            protected_output.path().to_str().unwrap(),
        ],
        "SHIFT_COORDS(1) 0\nM 0\n",
    );

    assert!(!output.status.success(), "invalid export should fail");
    assert!(
        output.stdout.is_empty(),
        "failing sample-shot export should not write stdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("SHIFT_COORDS"));
    assert_eq!(
        std::fs::read_to_string(protected_output.path()).unwrap(),
        "existing svg should remain"
    );
}

#[test]
fn render_svg_documented_workflow_matches_cli() {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("rstim crate should live under repository root");
    let read_doc = |path: &str| -> String {
        std::fs::read_to_string(repo_root.join(path))
            .unwrap_or_else(|err| panic!("failed to read {path}: {err}"))
    };
    let readme = read_doc("README.md");
    let cli_doc = read_doc("rstim/doc/cli.md");

    for (name, doc) in [("README.md", &readme), ("rstim/doc/cli.md", &cli_doc)] {
        assert!(
            doc.contains("render_svg"),
            "{name} should document render_svg"
        );
        assert!(
            doc.contains("export_json"),
            "{name} should still document export_json for QP101 data export"
        );
        assert!(
            !doc.contains("rstim svg_render"),
            "{name} should not contain stale svg_render command spelling"
        );
    }

    for required in [
        "rstim render_svg --in circuit.stim --out circuit.svg",
        "--sample_shot --seed 7",
        "--highlight_dem_error 0",
        "--seed is only supported with --sample_shot",
    ] {
        assert!(
            cli_doc.contains(required),
            "CLI docs missing documented render_svg workflow marker {required}"
        );
    }

    let circuit = "H 0\nCX 0 1\nTICK\nM 0\n";
    let input = tempfile::NamedTempFile::new().unwrap();
    let output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(input.path(), circuit).unwrap();

    let plain_output = rstim_cmd()
        .arg("render_svg")
        .arg("--in")
        .arg(input.path())
        .arg("--out")
        .arg(output.path())
        .output()
        .unwrap();
    assert!(
        plain_output.status.success(),
        "documented plain render command should succeed, stderr: {}",
        String::from_utf8_lossy(&plain_output.stderr)
    );
    assert!(
        plain_output.stdout.is_empty(),
        "documented file-output render should not write stdout: {}",
        String::from_utf8_lossy(&plain_output.stdout)
    );
    let svg = std::fs::read_to_string(output.path()).unwrap();
    assert!(
        svg.starts_with("<svg"),
        "documented command produced non-SVG: {svg}"
    );
    for marker in ["q0", "H", "M"] {
        assert!(
            svg.contains(marker),
            "documented command SVG missing marker {marker}: {svg}"
        );
    }

    let protected_output = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(protected_output.path(), "existing svg should remain").unwrap();
    let bad_output = run_render_svg_with_stdin_args(
        &[
            "--seed",
            "7",
            "--out",
            protected_output.path().to_str().unwrap(),
        ],
        "M 0\n",
    );
    assert!(
        !bad_output.status.success(),
        "documented --seed without --sample_shot failure should fail"
    );
    let stderr = String::from_utf8_lossy(&bad_output.stderr);
    assert!(
        stderr.contains("--seed is only supported with --sample_shot"),
        "stderr should match documented seed compatibility error: {stderr}"
    );
    let protected_text = std::fs::read_to_string(protected_output.path()).unwrap();
    assert_eq!(protected_text, "existing svg should remain");
}


#[test]
fn render_svg_supports_private_and_public_delayed_erasure_views_for_stim_and_qp101() {
    let stim_circuit = "R 0 1\nLOSS(1) 0\nH 0\nCX 0 1\nMRL 0\nM 1\nDETECTOR rec[-2]\n";

    let priv_out = run_render_svg_with_stdin_args(
        &["--sample_shot", "--seed", "7", "--visibility", "private"],
        stim_circuit,
    );
    assert!(
        priv_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&priv_out.stderr)
    );
    let priv_svg = String::from_utf8(priv_out.stdout).unwrap();
    for marker in [
        "data-visibility=\"private\"",
        "erasure-span-latent",
        "gate-skipped",
        "skip-cross",
        ">L</text>",
    ] {
        assert!(
            priv_svg.contains(marker),
            "private atom-loss SVG missing {marker}: {priv_svg}"
        );
    }
    assert!(
        !priv_svg.contains("backtrack-window"),
        "private view should not draw public backtrack windows: {priv_svg}"
    );

    let pub_out = run_render_svg_with_stdin_args(
        &["--sample_shot", "--seed", "7", "--visibility", "public"],
        stim_circuit,
    );
    assert!(
        pub_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&pub_out.stderr)
    );
    let pub_svg = String::from_utf8(pub_out.stdout).unwrap();
    for marker in [
        "data-visibility=\"public\"",
        "backtrack-window",
        "L=1 | M=1[L]",
    ] {
        assert!(
            pub_svg.contains(marker),
            "public atom-loss SVG missing {marker}: {pub_svg}"
        );
    }
    for hidden in ["erasure-span-latent", "gate-skipped", ">L</text>"] {
        assert!(
            !pub_svg.contains(hidden),
            "public view must hide private marker {hidden}: {pub_svg}"
        );
    }

    let dual_rail_qp101 = r##"{
  "standard": "QP101-ZY",
  "version": "1.0",
  "num_qubits": 2,
  "operations": [
    { "type": "gate", "gate": "R", "targets": [0, 1] },
    {
      "type": "gate",
      "gate": "CZ",
      "targets": [0, 1],
      "annotations": [
        {
          "kind": "marker",
          "target_slots": [0],
          "label": "CZ-loss",
          "style": { "preset": "danger", "color": "#dc2626", "highlight": true },
          "tags": ["sample-trace"],
          "context": { "annotation_kind": "noise", "visibility": "private", "span_id": "es0" }
        }
      ]
    },
    {
      "type": "gate",
      "gate": "CZ",
      "targets": [0, 1],
      "annotations": [
        {
          "kind": "marker",
          "target_slots": [0, 1],
          "label": "SKIPPED",
          "tags": ["sample-trace", "gate-effect", "skipped"],
          "context": { "effect": "skipped", "visibility": "private", "span_id": "es0" }
        },
        {
          "kind": "marker",
          "target_slots": [1],
          "label": "partner Z",
          "style": { "preset": "danger", "color": "#c2410c", "highlight": true },
          "tags": ["sample-trace", "gate-effect", "partner_noise"],
          "context": { "effect": "partner_noise", "visibility": "private", "span_id": "es0" }
        }
      ]
    },
    {
      "type": "gate",
      "gate": "CHECK",
      "targets": [0, 1],
      "annotations": [
        {
          "kind": "marker",
          "target_slots": [0],
          "label": "TP",
          "style": { "preset": "info", "color": "#0284c7", "highlight": true },
          "tags": ["sample-trace", "erasure-herald", "true_positive"],
          "context": {
            "annotation_kind": "erasure_herald",
            "classification": "true_positive",
            "public_flag": true,
            "private_erased": true,
            "public_label": "FLAG",
            "span_id": "es0"
          }
        },
        {
          "kind": "marker",
          "target_slots": [1],
          "label": "FP!",
          "style": { "preset": "danger", "color": "#d97706", "highlight": true },
          "tags": ["sample-trace", "erasure-herald", "false_positive"],
          "context": {
            "annotation_kind": "erasure_herald",
            "classification": "false_positive",
            "public_flag": true,
            "private_erased": false,
            "public_label": "FLAG"
          }
        }
      ]
    },
    {
      "type": "gate",
      "gate": "REPREPARE",
      "targets": [0, 1],
      "display": { "label": "I/2" }
    }
  ],
  "extensions": {
    "delayed_erasure": {
      "version": "1.0",
      "platform": "dual_rail_sws",
      "model_label": "Dual-Rail SWS (twice check)",
      "qubit_labels": { "0": "D0", "1": "A0" },
      "spans": [
        {
          "id": "es0",
          "qubit": 0,
          "defect_kind": "dual_rail_vacuum",
          "phase": "latent",
          "visibility": "private",
          "start_op_path": [1],
          "end_op_path": [4],
          "resolution": "reprepare_mixed",
          "label": "vacuum |00>"
        }
      ],
      "backtrack_windows": [
        {
          "id": "bw0",
          "qubit": 0,
          "window_start_op_path": [0],
          "herald_op_path": [3],
          "label": "uncertainty window",
          "causal_span_id": "es0"
        }
      ]
    }
  }
}"##;

    let dr_priv = run_render_svg_with_stdin_args(
        &["--in_format", "qp101", "--visibility", "private"],
        dual_rail_qp101,
    );
    assert!(
        dr_priv.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&dr_priv.stderr)
    );
    let dr_priv_svg = String::from_utf8(dr_priv.stdout).unwrap();
    for marker in [
        ">D0</text>",
        ">A0</text>",
        "Dual-Rail SWS (twice check)",
        "erasure-span-latent",
        "gate-skipped",
        ">CZ-loss</text>",
        ">partner Z</text>",
        ">TP</text>",
        ">FP!</text>",
        ">I/2</text>",
    ] {
        assert!(
            dr_priv_svg.contains(marker),
            "dual-rail private SVG missing {marker}: {dr_priv_svg}"
        );
    }

    let dr_pub = run_render_svg_with_stdin_args(
        &["--in_format", "qp101", "--visibility", "public"],
        dual_rail_qp101,
    );
    assert!(
        dr_pub.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&dr_pub.stderr)
    );
    let dr_pub_svg = String::from_utf8(dr_pub.stdout).unwrap();
    assert_eq!(
        dr_pub_svg.matches(">FLAG</text>").count(),
        2,
        "public view should show both TP and FP identically as FLAG: {dr_pub_svg}"
    );
    assert!(dr_pub_svg.contains("backtrack-window"));
    for hidden in [
        "erasure-span-latent",
        "gate-skipped",
        ">CZ-loss</text>",
        ">partner Z</text>",
        ">TP</text>",
        ">FP!</text>",
        "true_positive",
        "false_positive",
        "data-span-id=",
    ] {
        assert!(
            !dr_pub_svg.contains(hidden),
            "dual-rail public SVG must hide private marker {hidden}: {dr_pub_svg}"
        );
    }

    let rejected = run_render_svg_with_stdin_args(
        &["--in_format", "qp101", "--sample_shot"],
        dual_rail_qp101,
    );
    assert!(
        !rejected.status.success(),
        "--sample_shot with qp101 JSON must fail"
    );
}

#[test]
fn render_svg_controlled_gate_aliases_and_lane0_feedback_link_layout() {
    let qp101 = r##"{
  "standard": "QP101-ZY",
  "version": "1.0",
  "num_qubits": 2,
  "operations": [
    {
      "type": "gate",
      "gate": "CNOT",
      "targets": [0, 1],
      "annotations": [
        {
          "kind": "marker",
          "target_slots": [0],
          "label": "cnot-tag"
        }
      ]
    },
    {
      "type": "gate",
      "gate": "M",
      "targets": [0]
    },
    {
      "type": "gate",
      "gate": "CX",
      "targets": [],
      "raw_targets": [
        { "kind": "rec", "offset": -1 },
        { "kind": "qubit", "index": 1 }
      ],
      "annotations": [
        {
          "kind": "marker",
          "target_slots": [1],
          "label": "classical-cx-tag"
        }
      ]
    },
    {
      "type": "gate",
      "gate": "CHECK",
      "targets": [0]
    },
    {
      "type": "gate",
      "gate": "REPREPARE",
      "targets": [0],
      "display": { "label": "I/2" }
    }
  ],
  "extensions": {
    "delayed_erasure": {
      "version": "1.0",
      "platform": "dual_rail_sws",
      "model_label": "Dual-Rail",
      "feedback_links": [
        {
          "id": "fb0",
          "qubit": 0,
          "check_op_path": [3],
          "recovery_op_path": [4],
          "delay_ticks": 1,
          "is_false_positive": false,
          "span_id": "es0"
        }
      ]
    }
  }
}"##;

    let priv_out = run_render_svg_with_stdin_args(
        &["--in_format", "qp101", "--visibility", "private"],
        qp101,
    );
    assert!(
        priv_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&priv_out.stderr)
    );
    let priv_svg = String::from_utf8(priv_out.stdout).unwrap();
    assert_eq!(
        priv_svg.matches(">marker: cnot-tag</text>").count(),
        1,
        "CNOT annotation should be rendered exactly once: {priv_svg}"
    );
    assert_eq!(
        priv_svg.matches(">marker: classical-cx-tag</text>").count(),
        1,
        "classically-controlled CX annotation should not be dropped: {priv_svg}"
    );
    assert!(
        priv_svg.contains("class=\"qp101-content\" transform=\"translate(0 16)\""),
        "lane-0 feedback link should reserve top space below diagram subtitle: {priv_svg}"
    );

    let pub_out = run_render_svg_with_stdin_args(
        &["--in_format", "qp101", "--visibility", "public"],
        qp101,
    );
    assert!(
        pub_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&pub_out.stderr)
    );
    let pub_svg = String::from_utf8(pub_out.stdout).unwrap();
    assert!(
        !pub_svg.contains("data-span-id="),
        "public feedback link must not leak private data-span-id: {pub_svg}"
    );
}
