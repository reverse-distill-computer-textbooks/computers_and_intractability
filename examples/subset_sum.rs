//! One bit per reachable sum; the storage grows with numeric target.
fn reachable(values: &[u32], target: u32) -> bool {
    assert!(target < 128, "this example models only targets 0..127");
    let mut bits = 1u128;
    for &v in values {
        if v <= target { bits |= bits << v; }
    }
    bits & (1u128 << target) != 0
}
fn main() {
    for a in 0..5 { for b in 0..5 { for c in 0..5 { for d in 0..5 {
        let values = [a,b,c,d];
        let mut witness = [false; 25];
        for subset in 0..16 {
            let sum: u32 = values.iter().enumerate()
                .filter(|(i,_)| subset & (1 << i) != 0).map(|(_, &x)| x).sum();
            witness[sum as usize] = true;
        }
        for (i, &ok) in witness.iter().enumerate() {
            assert_eq!(reachable(&values, i as u32), ok);
        }
    }}}}
    assert!(reachable(&[64,63,1000], 127));
    assert!(!reachable(&[64,64,1000], 127));
    assert!(!reachable(&[3], 6));
    println!("15625 exhaustive small queries plus 3 boundary/reuse checks");
}
