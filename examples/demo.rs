use mission_director::{Mission, MissionDirector};

fn main() {
    let mut director = MissionDirector::new();
    director.register(Mission::new("tutorial", "Learning the streets", &[], 100)).unwrap();
    director.register(Mission::new("delivery", "Midnight delivery", &["tutorial"], 250)).unwrap();

    println!("Available: {:?}", director.available().iter().map(|m| &m.title).collect::<Vec<_>>());
    director.complete("tutorial").unwrap();
    println!("Unlocked: {:?}", director.available().iter().map(|m| &m.title).collect::<Vec<_>>());
    director.complete("delivery").unwrap();
    println!("Total XP: {}", director.total_xp());
}
