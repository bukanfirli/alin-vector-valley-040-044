pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

fn is_finite_vec3(v: Vec3) -> bool {
    v[0].is_finite() && v[1].is_finite() && v[2].is_finite()
}

fn dot3(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm3(a: Vec3) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}

fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: Vec3, s: f64) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn mul_mat2(x: Mat2, y: Mat2) -> Mat2 {
    [
        [
            x[0][0] * y[0][0] + x[0][1] * y[1][0],
            x[0][0] * y[0][1] + x[0][1] * y[1][1],
        ],
        [
            x[1][0] * y[0][0] + x[1][1] * y[1][0],
            x[1][0] * y[0][1] + x[1][1] * y[1][1],
        ],
    ]
}

fn is_finite_mat2(a: Mat2) -> bool {
    a[0][0].is_finite() && a[0][1].is_finite() && a[1][0].is_finite() && a[1][1].is_finite()
}

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    if scalars.iter().any(|k| !k.is_finite()) {
        return false;
    }
    if !in_set([0.0, 0.0, 0.0]) {
        return false;
    }

    let members: Vec<Vec3> = samples.iter().copied().filter(|&v| in_set(v)).collect();

    for &u in &members {
        if !is_finite_vec3(u) {
            return false;
        }
        for &v in &members {
            let sum = [u[0] + v[0], u[1] + v[1], u[2] + v[2]];
            if !in_set(sum) {
                return false;
            }
        }
        for &k in scalars {
            let scaled = scale3(u, k);
            if !in_set(scaled) {
                return false;
            }
        }
    }

    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    if !is_finite_vec3(v1) || !is_finite_vec3(v2) || !is_finite_vec3(v3) {
        return None;
    }

    let n1 = norm3(v1);
    if !n1.is_finite() || n1 <= EPS {
        return None;
    }
    let e1 = scale3(v1, 1.0 / n1);

    let u2 = sub3(v2, scale3(e1, dot3(v2, e1)));
    let n2 = norm3(u2);
    if !n2.is_finite() || n2 <= EPS {
        return None;
    }
    let e2 = scale3(u2, 1.0 / n2);

    let u3_step1 = sub3(v3, scale3(e1, dot3(v3, e1)));
    let u3 = sub3(u3_step1, scale3(e2, dot3(u3_step1, e2)));
    let n3 = norm3(u3);
    if !n3.is_finite() || n3 <= EPS {
        return None;
    }
    let e3 = scale3(u3, 1.0 / n3);

    Some([e1, e2, e3])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    mul_mat2(mul_mat2(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if !is_finite_mat2(a) {
        return None;
    }

    let tr = a[0][0] + a[1][1];
    let disc = (a[0][0] - a[1][1]).powi(2) + 4.0 * a[0][1] * a[1][0];
    if !tr.is_finite() || !disc.is_finite() {
        return None;
    }

    if disc < -EPS {
        return None;
    }

    if disc.abs() <= EPS {
        let l = 0.5 * tr;
        return Some((l, l));
    }

    let sqrt_disc = disc.sqrt();
    let l1 = 0.5 * (tr - sqrt_disc);
    let l2 = 0.5 * (tr + sqrt_disc);
    if l1 <= l2 {
        Some((l1, l2))
    } else {
        Some((l2, l1))
    }
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || !is_finite_mat2(a) {
        return None;
    }

    let (l1, l2) = eigenvalues_2x2(a)?;
    let scale = 1.0 + l1.abs().max(l2.abs());
    if (lambda - l1).abs() > EPS * scale && (lambda - l2).abs() > EPS * scale {
        return None;
    }

    let b00 = a[0][0] - lambda;
    let b01 = a[0][1];
    let b10 = a[1][0];
    let b11 = a[1][1] - lambda;

    let r0_norm2 = b00 * b00 + b01 * b01;
    let r1_norm2 = b10 * b10 + b11 * b11;

    let raw = if r0_norm2 >= r1_norm2 {
        if r0_norm2.sqrt() <= EPS {
            [1.0, 0.0]
        } else {
            [-b01, b00]
        }
    } else if r1_norm2.sqrt() <= EPS {
        [1.0, 0.0]
    } else {
        [-b11, b10]
    };

    Some([
        if raw[0] == 0.0 { 0.0 } else { raw[0] },
        if raw[1] == 0.0 { 0.0 } else { raw[1] },
    ])
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if !tol.is_finite()
        || tol < 0.0
        || !lambda.is_finite()
        || !v[0].is_finite()
        || !v[1].is_finite()
        || !is_finite_mat2(a)
    {
        return false;
    }

    let norm_v = v[0].hypot(v[1]);
    if !norm_v.is_finite() || norm_v <= EPS {
        return false;
    }

    let u = [v[0] / norm_v, v[1] / norm_v];
    let au = [
        a[0][0] * u[0] + a[0][1] * u[1],
        a[1][0] * u[0] + a[1][1] * u[1],
    ];
    let res = [au[0] - lambda * u[0], au[1] - lambda * u[1]];
    let rel_res = res[0].hypot(res[1]);

    rel_res.is_finite() && rel_res <= tol
}

#[cfg(test)]
mod tests;