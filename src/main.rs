use num_modular::ModularPow;

const B_SIZE: u32 = 200;
const PRIME_MIN: u16 = 100;
const PRIME_MAX: u16 = 1000;
const GROUPED_BITS: usize = 4;

fn rand_prime() -> u32 {
    // This is not a polynomial-time algorithm, but easy to implement
    // and n only goes to 1000.
    loop {
        let x: u16 = rand::random_range(PRIME_MIN..=PRIME_MAX);
        let mut prime = true;
        // test for prime
        for i in 2..=1000  {
            if (i != x) && (x % i == 0) {
                // x is not prime
                prime = false;
                break;
            }
        }
        if prime {
            break x.into();
        }
    }
}

fn euclid(a: i64, b: i64) -> (i64, i64) {
    // terminates quickly, so recursion shouldn't cause stack overflow
    // propagate down
    if a % b == 0 {
        return (0,1);
    } else {
        let (x,y) = euclid(b, a % b);
        return (y, x - y*(a/b));
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    let (x,y) = euclid(a.into(), b.into());
    // can't do a*x + b*y because the terms could overflow. I make each number
    // an i64 so that hopefully overflow occurs less.
    let res = (i64::from(a)*i64::from(x) + i64::from(b)*i64::from(y)).try_into();
    match res {
        Ok(t) => t,
        Err(_) => { println!("ERROR: Overflow occurred!"); panic!() }
    }
}

fn enforce_gcd_one<T: Fn() -> u32>(gen_first: T, m: u32) -> u32 {
    loop {
        let x = gen_first();
        let x_gcd = gcd(x, m);
        if x_gcd == 1 {
            break x;
        }
    }
}

fn produce_bits(x: u32, e: u32, n: u32) -> Vec<u8> {

    let mut curr_y = x;
    let mut b_vec = Vec::new(); // initialized to b1
    b_vec.push( u8::try_from(x % 2).unwrap() ); // u8 => condense size in memory

    for _ in 2..=B_SIZE {
        // next y_(i+1) term
        // let yi_pow_mod = y_vec.last().unwrap().pow(e) % n; // OK to panic if empty. That shouldn't happen
        let y_iplus1 = curr_y.powm(e, &n); // y_(i+1) = y_i^e mod n
        curr_y = y_iplus1;

        b_vec.push( u8::try_from(y_iplus1 % 2).unwrap() );
    }
    b_vec
}

fn main() {
    let p = rand_prime();
    let q = loop {
        let q = rand_prime();
        if p != q { break q; }
    };

    let n = p*q;
    let m = (p-1)*(q-1);
    println!("(p,q) = ({},{})", p,q);
    println!("n = {}", n);
    println!("m = {}", m);
    println!("");

    let e = enforce_gcd_one(|| {rand::random_range(3..=m)}, m);
    let x = enforce_gcd_one(|| {rand::random_range(2..=n)}, n);

    println!("e = {}", e);
    println!("(e,m) = ({},{})", e, m);
    println!("gcd(e,m) = {}", gcd(e,m));
    println!("");
    println!("x = {}", x);
    println!("(x,n) = ({},{})", x, n);
    println!("gcd(x,n) = {}", gcd(x,n));

    let b_vec = produce_bits(x, e, n);

    let mut result_string = String::from("");
    for i in 0..b_vec.len() {

        if i != 0 && i % GROUPED_BITS == 0 {
            result_string.push(' ');
        }

        // using too much unwrap but code is not too complex overall.
        result_string.push(char::from_digit(u32::from(*b_vec.get(i).unwrap()), 2).unwrap());
    }

    let mapped = result_string.split(' ').map(|s: &str| -> char {
        match s {
            "0000" => '0',
            "0001" => '1',
            "0010" => '2',
            "0011" => '3',
            "0100" => '4',
            "0101" => '5',
            "0110" => '6',
            "0111" => '7',
            "1000" => '8',
            "1001" => '9',
            "1010" => 'A',
            "1011" => 'B',
            "1100" => 'C',
            "1101" => 'D',
            "1110" => 'E',
            "1111" => 'F',
            _ => '?',
        }
    });
    let hex_str = String::from_iter(mapped);

    println!("");
    println!("b (binary): 0b {}", result_string);
    println!("");
    println!("b (hex): 0x{}", hex_str);
}
