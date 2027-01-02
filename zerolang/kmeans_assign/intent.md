# kmeans_assign

Profile: `zerolang-simd-v1` (x86-64 SysV ABI)
Symbol: `glint_zero_kmeans_assign_sse2(points: *const [f32; 4], n: usize, centres: *const [f32; 4], k: usize, out_idx: *mut u32)`

Assigns each 3D OKLab point (padded to `[f32; 4]` with lane 3 = `0.0`) to its nearest centroid among `k` padded centroids using SSE2 `subps`/`mulps`/`shufps`/`addss`/`ucomiss`, writing the winning centroid index to `out_idx[i]`.
