use std::time::Instant;

fn factorise(mut num: i64) -> Vec<i64> {
    let mut divider: i64 = 2;
    let mut factors: Vec<i64> = Vec::new();
    let limit: i64 = num;
    // let mut powers: Vec<u64> = Vec::new();

    let mut product: i64 = 0;

    while product < limit {
        if &num % divider == 0 {
            num/= divider;
            factors.push(divider);
        } else {
            divider += 1;
        }
        product = factors.iter().product()
    }

    if factors.len() == 0 && limit !=1 {
        factors.push(limit)
    }

    factors
}

fn main() {

    let start = Instant::now();

    let num = 6000851475641651143;
    let factors = factorise(num);

    let elapsed = start.elapsed();
    
    println!("{:?}", factors);
    println!("{:?}", elapsed);
}