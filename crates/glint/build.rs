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

fn emit_zerolang_asm() {
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_family = std::env::var("CARGO_CFG_TARGET_FAMILY").unwrap_or_default();
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    let is_win = target_os == "windows";
    let (blur_path, f16_path, shrink_path) = if is_win {
        (
            "../../zerolang/blur_box_r4/src/x86_64/blur_row_sse2_win64.hex",
            "../../zerolang/f32_to_f16/src/x86_64/f32_to_f16_win64.hex",
            "../../zerolang/shrink_box/src/x86_64/sum_rgba8_sse2_win64.hex",
        )
    } else {
        (
            "../../zerolang/blur_box_r4/src/x86_64/blur_row_sse2.hex",
            "../../zerolang/f32_to_f16/src/x86_64/f32_to_f16.hex",
            "../../zerolang/shrink_box/src/x86_64/sum_rgba8_sse2.hex",
        )
    };
    println!("cargo:rerun-if-changed={blur_path}");
    println!("cargo:rerun-if-changed={f16_path}");
    println!("cargo:rerun-if-changed={shrink_path}");

    if target_arch != "x86_64" || (target_family != "unix" && !is_win) {
        return;
    }

    let prefix = if target_os == "macos" { "_" } else { "" };
    let kernels = [("glint_zero_blur_1d_r4_sse2", blur_path), ("glint_zero_f32_to_f16", f16_path), ("glint_zero_sum_rgba8_sse2", shrink_path)];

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

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR not set");
    let out_path = std::path::Path::new(&out_dir).join("zerolang_asm.rs");
    std::fs::write(out_path, asm).expect("failed to write zerolang_asm.rs");
}

fn emit_noise_lut() {
    const N: u32 = 128;
    const P_LOW: i32 = 16;
    const P_HI: i32 = 32;
    let hash_tile = |ix: i32, iy: i32, period: i32, seed: u32| -> f32 {
        let x = ix.rem_euclid(period) as u32;
        let y = iy.rem_euclid(period) as u32;
        let mut h = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b) ^ seed;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7feb_352d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846c_a68b);
        h ^= h >> 16;
        (h & 0x00ff_ffff) as f32 * (1.0 / 16_777_216.0)
    };
    let sample_val_grad = |u: f32, v: f32, period: i32, seed: u32| -> (f32, f32, f32) {
        let px = u * period as f32;
        let py = v * period as f32;
        let ix = px.floor() as i32;
        let iy = py.floor() as i32;
        let fx = px - ix as f32;
        let fy = py - iy as f32;
        let sx = fx * fx * (3.0 - 2.0 * fx);
        let sy = fy * fy * (3.0 - 2.0 * fy);
        let dsx = 6.0 * fx * (1.0 - fx);
        let dsy = 6.0 * fy * (1.0 - fy);
        let a = hash_tile(ix, iy, period, seed);
        let b = hash_tile(ix + 1, iy, period, seed);
        let c = hash_tile(ix, iy + 1, period, seed);
        let d = hash_tile(ix + 1, iy + 1, period, seed);
        let k1 = b - a;
        let k2 = c - a;
        let k3 = a - b - c + d;
        let val = a + k1 * sx + k2 * sy + k3 * sx * sy;
        let gx = dsx * (k1 + k3 * sy);
        let gy = dsy * (k2 + k3 * sx);
        (val, gx, gy)
    };
    let mut rgba = vec![0u8; (N * N * 4) as usize];
    for y in 0..N {
        let v = (y as f32 + 0.5) / N as f32;
        for x in 0..N {
            let u = (x as f32 + 0.5) / N as f32;
            let (val, gx, gy) = sample_val_grad(u, v, P_LOW, 0x1234_5678);
            let (fine, _, _) = sample_val_grad(u, v, P_HI, 0x9abc_def0);
            let o = ((y * N + x) * 4) as usize;
            rgba[o] = (val.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            rgba[o + 1] = ((gx * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            rgba[o + 2] = ((gy * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            rgba[o + 3] = (fine.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR not set");
    let out_path = std::path::Path::new(&out_dir).join("noise_lut.bin");
    std::fs::write(out_path, rgba).expect("failed to write noise_lut.bin");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/glint.ico");
    emit_zerolang_asm();
    emit_noise_lut();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rerun-if-changed=../../packaging/android/AndroidManifest.xml");
        if let (Ok(ver), Ok(xml)) = (std::env::var("CARGO_PKG_VERSION"), std::fs::read_to_string("../../packaging/android/AndroidManifest.xml")) {
            let expected = format!("android:versionName=\"{ver}\"");
            if !xml.contains(&expected) {
                println!("cargo:warning=packaging/android/AndroidManifest.xml does not match Cargo.toml version {ver}; release builds override it automatically");
            }
        }
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,common-page-size=16384");
        return;
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/glint.ico")
        .set("FileDescription", "Glint")
        .set("ProductName", "Glint")
        .set("InternalName", "glint")
        .set("OriginalFilename", "glint.exe")
        .set("LegalCopyright", "GPL-3.0-only")
        .set("Comments", "An unofficial Yandex Music client. Not affiliated with or endorsed by Yandex.");

    if let Err(e) = resource.compile_for("glint") {
        println!("cargo:warning=Glint could not embed its icon and version info ({e}); the exe keeps the default icon");
    }
}
