pub mod watch {
    use std::{ path::Path, sync::mpsc };
    use notify::{Event, EventKind, RecursiveMode, Result, Watcher};

    pub fn watch(path: &String) {
        let (tx, rx) = mpsc::channel::<Result<Event>>();

        let mut watcher = notify::recommended_watcher(tx).unwrap();

        watcher.watch(Path::new(path), RecursiveMode::Recursive).unwrap();

        for res in rx {
            match res {
                Ok(event) => process_event(event),
                Err(e) => println!("watch error: {:?}", e),
            }
        }
    }

    fn process_event(event: Event) {
        match event {
            Event { kind: EventKind::Create(_), .. } => println!("file has been created"),
            Event { kind: EventKind::Modify(_), .. } => println!("file has been modified"),
            Event { .. } => println!("another event triggered")
        }

    }
}