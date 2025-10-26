// threads2.rs
// Execute `rustlings hint threads2` or use the `hint` watch subcommand for a hint.
// Building on the last exercise, we want all of the threads to complete their work but this time
// the spawned threads need to be in charge of updating a shared value: JobStatus.jobs_completed

use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

struct JobStatus {
    jobs_completed: u32,
}

fn main() {
    //let (tx, rx) = mpsc::channel();
    let status = Arc::new(JobStatus { jobs_completed: 0 });
    let mut handles = vec![];
    let mut status_jobs_completed = 0;
    for _ in 0..10 {
        let _status_shared = status.clone();
        //let inner_tx = tx.clone();
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(250));
            // TODO: You must take an action before you update a shared value
            //status_shared.jobs_completed += 1;
            //*Arc::make_mut(&mut status_shared).jobs_completed += 1;
            //inner_tx.send(1).unwrap();
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
        // TODO: Print the value of the JobStatus.jobs_completed. Did you notice anything
        // interesting in the output? Do you have to 'join' on all the handles?
    }

    //for received in rx {
    //    println!("Got: {}", received);
    //}
    println!("jobs completed {}", status_jobs_completed);
}
