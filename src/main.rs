fn main() {
    let mut gcounter1 = gcounter::GCounter::new(0, 2);
    let mut gcounter2 = gcounter::GCounter::new(1, 2);

    gcounter1.inc(1);
    gcounter2.inc(3);
    gcounter1.inc(1);

    println!("{:?} {:?}", gcounter1, gcounter2);

    gcounter1.merge(&gcounter2);
    gcounter2.merge(&gcounter1);

    println!("{:?} {:?}", gcounter1, gcounter2);

    let mut gcounter3 = gcounter::GCounter::new(2, 5);
    gcounter3.inc(4);
    gcounter2.inc(3);
    gcounter3.merge(&gcounter2);
    gcounter1.merge(&gcounter3);

    println!("{:?} {:?} {:?}", gcounter1, gcounter2, gcounter3);
}

pub mod gcounter {
    #[derive(Debug)]
    pub struct GCounter {
        id: usize,
        state: Vec<u64>,
    }

    impl GCounter {
        pub fn new(id: usize, size: usize) -> Self {
            Self {
                id: id,
                state: vec![0; size],
            }
        }

        pub fn get_count(&self) -> u64 {
            return self.state.iter().sum();
        }

        pub fn inc(&mut self, num: u64) {
            self.state[self.id] += num;
        }

        pub fn merge(&mut self, remote_counter: &GCounter) {
            for (local, &remote) in self.state.iter_mut().zip(&remote_counter.state) {
                *local = std::cmp::max(*local, remote);
            }

            if remote_counter.state.len() > self.state.len() {
                self.state
                    .extend_from_slice(&remote_counter.state[self.state.len()..]);
            }
        }
    }
}
