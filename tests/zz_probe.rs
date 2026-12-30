use ricemath_pauli::*;
#[test]
fn probe() {
    for n in [64usize, 65, 70, 128, 129] {
        let mut s = 0x9E3779B97F4A7C15u64;
        let mut rng = move || { s = s.wrapping_add(0x9E3779B97F4A7C15); let mut z = s; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) };
        let mut b = vec![0; tableau_bits_len(n).unwrap()];
        let mut g = vec![0; tableau_signs_len(n).unwrap()];
        let mut t = Tableau::identity(n, &mut b[..], &mut g[..]).unwrap();
        println!("{n}: {:?}", random_clifford(&mut t, &mut rng));
    }
}
