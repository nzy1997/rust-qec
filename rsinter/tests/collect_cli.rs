#[cfg(feature = "rmatching-runner")]
mod rmatching_collect_cli {
    use std::fs;
    use std::process::Command;

    use rstim::codegen::repetition_code_memory;
    use rstim::ir::circuit_to_string;
    use tempfile::tempdir;

    #[test]
    fn collect_cli_runs_rmatching_and_writes_csv() {
        let dir = tempdir().unwrap();
        let circuit_path = dir.path().join("rep_d3_r3_p0.01.stim");
        let csv_path = dir.path().join("out.csv");

        let circuit = repetition_code_memory(3, 3, 0.01);
        fs::write(&circuit_path, circuit_to_string(&circuit)).unwrap();

        let status = Command::new(env!("CARGO_BIN_EXE_rsinter"))
            .args([
                "collect",
                "--circuits",
                circuit_path.to_str().unwrap(),
                "--decoder",
                "rmatching",
                "--num-workers",
                "2",
                "--max-shots",
                "512",
                "--start-batch-size",
                "128",
                "--max-batch-size",
                "256",
                "--save-resume-filepath",
                csv_path.to_str().unwrap(),
            ])
            .status()
            .unwrap();
        assert!(status.success(), "rsinter collect exited with {status}");

        let csv_bytes = fs::read(&csv_path).unwrap();
        let rows = rsinter::csv_io::read_csv(&csv_bytes).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].shots, 512);
        assert_eq!(rows[0].decoder, "rmatching");
        assert_eq!(rows[0].metadata["circuit"], "rep_d3_r3_p0.01.stim");
    }
}
