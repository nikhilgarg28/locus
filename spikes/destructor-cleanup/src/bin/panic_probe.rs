use destructor_cleanup_spike::Buffer;
use std::io::Write;
#[derive(Debug)]
struct Bomb {
    id: usize,
    fail: bool,
    diverge: bool,
}
impl Drop for Bomb {
    fn drop(&mut self) {
        println!("drop:{}", self.id);
        std::io::stdout().flush().unwrap();
        if self.diverge {
            loop {
                std::hint::spin_loop();
            }
        }
        if self.fail {
            panic!("bomb:{}", self.id);
        }
    }
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "arena" {
        let mut a = destructor_cleanup_spike::arena::Arena::new();
        a.alloc_probe(7, true);
        println!("unreachable");
        return;
    }
    let mut b = Buffer::with_capacity(11).unwrap();
    for id in 0..3 {
        b.push(Bomb {
            id,
            fail: match mode.as_str() {
                "double" => id < 2,
                "single" => id == 0,
                "diverge" => false,
                _ => panic!("mode"),
            },
            diverge: mode == "diverge" && id == 0,
        })
        .unwrap();
    }
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(b)));
    println!("caught:{}", result.is_err());
}
