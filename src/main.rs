use std::{io::StderrLock, thread::sleep, time::Duration};

#[tokio::main(flavor = "multi_thread", worker_threads = 10)]
async fn main() {
    let racer01 = F1Racer::new();
    let mut racer02 = F1Racer::new();
    racer02.name = "Dawn".to_string();
    racer02.lap_times.pop();
    racer02.lap_times.push(10);

    let handle01 = tokio::task::spawn(racer01);
    let handle02 = tokio::task::spawn(racer02);

    loop {
        if handle01.is_finished() && handle02.is_finished() {
            println!("Race is finished");
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

// async fn test_something() {
//     std::thread::sleep(std::time::Duration::from_millis(5000));
//     println!("Hi from something");
// }

struct F1Racer {
    name: String,
    completed_laps: u8,
    laps: u8,
    best_lap_time: u8,
    lap_times: Vec<u8>,
}

impl F1Racer {
    fn new() -> F1Racer {
        F1Racer {
            name: "Finisher".to_string(),
            completed_laps: 0,
            laps: 5,
            best_lap_time: 255,
            lap_times: vec![84, 13, 24, 55, 67],
        }
    }

    fn do_laps(&mut self) {
        println!("{} is doing a new lap...", self.name);
        let lap_time = self.lap_times.pop();
        if lap_time.is_some() && lap_time.unwrap() < self.best_lap_time {
            self.best_lap_time = lap_time.unwrap();
        }

        self.completed_laps += 1;
    }
}

impl std::future::Future for F1Racer {
    type Output = u8;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        println!("Thread id is: {:?} ", std::thread::current().id());
        if self.completed_laps < self.laps {
            self.get_mut().do_laps();
            cx.waker().wake_by_ref();
            return std::task::Poll::Pending;
        }
        println!("{} has completed all laps!", self.name);
        println!("Best lap time  {}", self.best_lap_time);
        return std::task::Poll::Ready(self.best_lap_time);
    }
}
