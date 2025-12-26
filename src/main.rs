const MIN: u64 = 0;
const MAX: u64 = 1000;
const SHUFFLE_COUNT: u64 = (MAX - MIN + 2) * 10;

fn main() {
    let mut seed = 1;

    let mut list: Vec<_> = (MIN..=MAX).collect();
    list.push(xorshift(&mut seed) % (MAX - MIN + 1) + MIN);

    for _ in 0..SHUFFLE_COUNT {
        let i1 = xorshift(&mut seed) % (MAX - MIN + 2);
        let i2 = xorshift(&mut seed) % (MAX - MIN + 2);
        list.swap(i1 as usize, i2 as usize);
    }

    println!("Random list: {list:?}");

    // The following is the same as
    // ```
    // let mut xor = 0;
    // for i in MIN..=MAX {
    //     xor ^= i;
    // }
    // ```
    let mut xor = match MAX % 4 {
        0 => MAX,
        1 => 1,
        2 => MAX + 1,
        3 => 0,
        _ => unreachable!(),
    } ^ if MIN == 0 {
        0
    } else {
        match (MIN - 1) % 4 {
            0 => MIN - 1,
            1 => 1,
            2 => MIN,
            3 => 0,
            _ => unreachable!(),
        }
    };

    for element in list {
        xor ^= element;
    }
    println!("\n{xor} appears twice in the random list.");
}

fn xorshift(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}
