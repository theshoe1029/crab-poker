fn factorial(num: u128) -> u128 {
    (1..=num).product()
}

pub fn nCr(n: u128, r: u128) -> u128 {
    if r > n {
        0
    } else {
        factorial(n) / (factorial(r) * factorial(n - r))
    }
}
