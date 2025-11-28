// run  := cargo run --release -- --algo naive --n 65536
// run  := cargo run --release -- --algo karatsuba --n 65536 --threshold 1
// run  := cargo run --release -- --algo test --n 32
// dir  := .
// kid  :=
// 11:39:32 Nov 23 2025

#[macro_export] #[rustfmt::skip] macro_rules! print_vec {($iter:expr $(, $sep:expr)? )=>{{ let mut it=($iter).into_iter(); if let Some(first)=it.next(){ print!("{}",first); for x in it{ let __sep=&" "; $( let __sep=&$sep; )? print!("{}",__sep); print!("{}",x);} } }}}
#[macro_export] #[rustfmt::skip] macro_rules! println_vec {($iter:expr $(, $sep:expr)? )=>{{ print_vec!($iter $(, $sep)?); println!(); }}}
#[macro_export] #[rustfmt::skip] macro_rules! debug{($val:expr $(,)?)=>{{let __v=$val;const BG_PURPLE:&str="\x1b[45m";const BG_RED:&str="\x1b[41m";const FG_WHITE:&str="\x1b[97m";const RESET:&str="\x1b[0m";let name=::std::format!(" {} ",::std::stringify!($val));let val_s=::std::format!(" {:?} ",&__v);::std::eprintln!("{}{}{}{} = {}{}{}{}",BG_PURPLE,FG_WHITE,name,RESET,BG_RED,FG_WHITE,val_s,RESET);__v}};($($val:expr),+ $(,)?)=>{{const BG_PURPLE:&str="\x1b[45m";const BG_RED:&str="\x1b[41m";const FG_WHITE:&str="\x1b[97m";const RESET:&str="\x1b[0m";let mut __names: ::std::vec::Vec<::std::string::String>=::std::vec::Vec::new();let mut __vals: ::std::vec::Vec<::std::string::String>=::std::vec::Vec::new();let __ret=($({let __tmp=$val;let n=::std::format!(" {} ",::std::stringify!($val));let v=::std::format!(" {:?} ",&__tmp);__names.push(::std::format!("{}{}{}{}",BG_PURPLE,FG_WHITE,n,RESET));__vals.push(::std::format!("{}{}{}{}",BG_RED,FG_WHITE,v,RESET));__tmp}),+);let left=__names.join(", ");let right=__vals.join(", ");::std::eprintln!("{} = {}",left,right);__ret}};}
#[macro_export] #[rustfmt::skip] macro_rules! Debug{($val:expr $(,)?)=>{{let __tmp=$val;let __name=::std::stringify!($val);use ::std::fmt::Write as _;let mut __buf=::std::string::String::new();let _=write!(&mut __buf,"\x1b[45m\x1b[97m {} \x1b[0m = [\n",__name);for (i,item) in (&__tmp).into_iter().enumerate(){let _=write!(&mut __buf,"    \x1b[1;31m{}\x1b[0m: {:?}\n",i,item);}__buf.push(']');::std::eprintln!("{}",__buf);__tmp}};($($val:expr),+ $(,)?)=>{{( $($crate::Debug!($val)),+ )}};}

use rand::{Rng, rng};
use std::time::Instant;
use clap::{Parser, ValueEnum};

#[derive(Copy, Clone, Debug, ValueEnum)]
enum Algo {
    Naive,
    Karatsuba,
    Test
}

#[derive(Parser, Debug)]
#[command()]
struct Args {
    #[arg(long, value_enum)]
    algo: Algo,

    #[arg(long, default_value_t = 1)]
    iters: usize,

    #[arg(long)]
    n: usize,

    #[arg(long, default_value_t = 1)]
    threshold: usize,
}

fn naive(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len();
    let m = b.len();
    let mut c = vec![0i32; n + m];

    for (i, &bit_a) in a.iter().enumerate() {
        for (j, &bit_b) in b.iter().enumerate() {
            c[i + j] += (bit_a as i32) * (bit_b as i32);
        }
    }

    let last = c.len() - 1;
    for i in 0..last {
        let carry = c[i] / 2;
        c[i] %= 2;
        c[i + 1] += carry;
    }

    while c.len() > 1 {
        match c.last() {
            Some(&0) => {
                c.pop();
            }
            _ => break,
        }
    }

    c.into_iter().map(|x| x as u8).collect()
}

fn karatsuba(a_bits: &[u8], b_bits: &[u8], threshold: usize) -> (Vec<u8>, usize) {
    fn rec(a: &[i32], b: &[i32], threshold: usize, counter: &mut usize) -> Vec<i32> {
        *counter += 1;

        let n = a.len();

        if n <= threshold {
            let mut c = vec![0i32; 2 * n - 1];
            for (i, &ai) in a.iter().enumerate() {
                for (j, &bj) in b.iter().enumerate() {
                    c[i + j] += ai * bj;
                }
            }
            return c;
        }

        let mid = n / 2;
        let (a0, a1) = a.split_at(mid);
        let (b0, b1) = b.split_at(mid);

        let z0 = rec(a0, b0, threshold, counter);
        let z2 = rec(a1, b1, threshold, counter);

        let a_sum: Vec<i32> = a0.iter().zip(a1.iter()).map(|(x, y)| x + y).collect();
        let b_sum: Vec<i32> = b0.iter().zip(b1.iter()).map(|(x, y)| x + y).collect();

        let mut z1 = rec(&a_sum, &b_sum, threshold, counter);

        for (z1i, z0i) in z1.iter_mut().zip(z0.iter()) {
            *z1i -= *z0i;
        }
        for (z1i, z2i) in z1.iter_mut().zip(z2.iter()) {
            *z1i -= *z2i;
        }

        let mut c = vec![0i32; 2 * n - 1];

        for (i, &v) in z0.iter().enumerate() {
            c[i] += v;
        }
        for (i, &v) in z1.iter().enumerate() {
            c[i + mid] += v;
        }
        for (i, &v) in z2.iter().enumerate() {
            c[i + 2 * mid] += v;
        }

        c
    }

    let n_bits = a_bits.len();
    let m_bits = b_bits.len();
    if n_bits == 0 || m_bits == 0 {
        return (vec![0], 0);
    }

    let n0 = std::cmp::max(n_bits, m_bits);
    let n = n0.next_power_of_two();

    let mut a = vec![0i32; n];
    let mut b = vec![0i32; n];
    for (dst, &src) in a.iter_mut().zip(a_bits.iter()) {
        *dst = src as i32;
    }
    for (dst, &src) in b.iter_mut().zip(b_bits.iter()) {
        *dst = src as i32;
    }

    let mut counter = 0usize;
    let mut poly = rec(&a, &b, threshold, &mut counter);

    poly.truncate(n_bits + m_bits - 1);

    let mut c = vec![0i32; n_bits + m_bits];
    c[..poly.len()].copy_from_slice(&poly);

    let last = c.len() - 1;
    for i in 0..last {
        if c[i] >= 2 {
            let carry = c[i] / 2;
            c[i] %= 2;
            c[i + 1] += carry;
        }
    }

    while c.len() > 1 && *c.last().unwrap() == 0 {
        c.pop();
    }

    let result = c.into_iter().map(|x| x as u8).collect();
    (result, counter)
}

fn rand_poly(n: usize) -> Vec<u8> {
    let mut rng = rng();
    (0..n).map(|_| rng.random_range(0..=1)).collect()
}

fn main() {
    let args = Args::parse();
    let n = args.n;
    let iters = args.iters;

    let a = rand_poly(n);
    let b = rand_poly(n);

    match args.algo {
        Algo::Naive => {
            let start = Instant::now();
            let mut last = Vec::new();
            for _ in 0..iters {
                last = naive(&a, &b);
            }
            let elapsed = start.elapsed();
            println!(
                "algo=naive, iters={}, n={}, avg_latency={:.9}s, last_len={}",
                iters,
                n,
                elapsed.as_secs_f64() / iters as f64,
                last.len()
            );
        }
        Algo::Karatsuba => {
            let start = Instant::now();
            let mut last = Vec::new();
            let mut rec_calls = 0;
            for _ in 0..iters {
                let (res, calls) = karatsuba(&a, &b, args.threshold);
                last = res;
                rec_calls += calls;
            }
            let elapsed = start.elapsed();
            println!(
                "algo=karatsuba, iters={}, n={}, avg_latency={:.9}s, avg_rec_calls={:.2}, last_len={}",
                iters,
                n,
                elapsed.as_secs_f64() / iters as f64,
                rec_calls as f64 / iters as f64,
                last.len()
            );
        }
        Algo::Test => {
            let c1 = naive(&a, &b);
            let (c2, _) = karatsuba(&a, &b, args.threshold);
            assert_eq!(c1, c2);
            println!("Test passed! Result length = {}", c1.len());
        }
    }
}
