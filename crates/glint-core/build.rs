fn parse_zerolang_hex(src: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for line in src.lines() {
        let code = line.split(';').next().unwrap_or("").split('#').next().unwrap_or("");
        let body = match code.split_once(':') {
            Some((_, rest)) => rest,
            None => code,
        };
        for tok in body.split_whitespace() {
            if let Ok(b) = u8::from_str_radix(tok, 16) {
                bytes.push(b);
            }
        }
    }
    bytes
}

fn emit_srgb_lut(out_dir: &str) {
    let mut lut = String::from("const SRGB_TO_LIN: [f32; 256] = [\n");
    for i in 0..256 {
        let c = i as f32 / 255.0;
        let lin = if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        lut.push_str(&format!("    {lin:e}f32,\n"));
    }
    lut.push_str("];\n");
    let out_path = std::path::Path::new(out_dir).join("srgb_lut.rs");
    std::fs::write(out_path, lut).expect("failed to write srgb_lut.rs");
}

fn emit_zerolang_core_asm(out_dir: &str) {
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_family = std::env::var("CARGO_CFG_TARGET_FAMILY").unwrap_or_default();

    let is_win = target_os == "windows";
    let (kmeans_path, eq_path, wf_path) = if is_win {
        (
            "../../zerolang/kmeans_assign/src/x86_64/kmeans_assign_sse2_win64.hex",
            "../../zerolang/eq_biquad_stereo/src/x86_64/eq_biquad_stereo_sse2_win64.hex",
            "../../zerolang/waveform_rms/src/x86_64/stereo_sum_sq_f32_sse2_win64.hex",
        )
    } else {
        (
            "../../zerolang/kmeans_assign/src/x86_64/kmeans_assign_sse2.hex",
            "../../zerolang/eq_biquad_stereo/src/x86_64/eq_biquad_stereo_sse2.hex",
            "../../zerolang/waveform_rms/src/x86_64/stereo_sum_sq_f32_sse2.hex",
        )
    };
    println!("cargo:rerun-if-changed={kmeans_path}");
    println!("cargo:rerun-if-changed={eq_path}");
    println!("cargo:rerun-if-changed={wf_path}");

    if target_arch != "x86_64" || (target_family != "unix" && !is_win) {
        return;
    }

    let prefix = if target_os == "macos" { "_" } else { "" };
    let kernels = [("glint_zero_kmeans_assign_sse2", kmeans_path), ("glint_zero_eq_biquad_stereo_sse2", eq_path), ("glint_zero_stereo_sum_sq_f32_sse2", wf_path)];

    let is_elf = target_os != "macos" && !is_win;
    let mut asm = String::from("core::arch::global_asm!(\n    \".text\",\n");
    for (sym, path) in kernels {
        let src = std::fs::read_to_string(path).unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
        let bytes = parse_zerolang_hex(&src);
        asm.push_str(&format!("    \".globl {prefix}{sym}\",\n"));
        if is_elf {
            asm.push_str(&format!("    \".type {prefix}{sym}, @function\",\n"));
        }
        asm.push_str("    \".p2align 4\",\n");
        asm.push_str(&format!("    \"{prefix}{sym}:\",\n"));
        for chunk in bytes.chunks(16) {
            let line = chunk.iter().map(|b| format!("0x{b:02x}")).collect::<Vec<_>>().join(", ");
            asm.push_str(&format!("    \".byte {line}\",\n"));
        }
        if is_elf {
            asm.push_str(&format!("    \".size {prefix}{sym}, .-{prefix}{sym}\",\n"));
        }
    }
    asm.push_str(");\n");

    let out_path = std::path::Path::new(out_dir).join("zerolang_core_asm.rs");
    std::fs::write(out_path, asm).expect("failed to write zerolang_core_asm.rs");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR not set");
    emit_srgb_lut(&out_dir);
    emit_zerolang_core_asm(&out_dir);
}
