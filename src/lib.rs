use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mission {
    pub id: String,
    pub title: String,
    pub prerequisites: BTreeSet<String>,
    pub reward_xp: u32,
}

impl Mission {
    pub fn new(id: &str, title: &str, prerequisites: &[&str], reward_xp: u32) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            prerequisites: prerequisites.iter().map(|item| item.to_string()).collect(),
            reward_xp,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum MissionError {
    DuplicateId(String),
    UnknownMission(String),
    Locked(String),
    AlreadyCompleted(String),
}

#[derive(Debug, Default)]
pub struct MissionDirector {
    missions: BTreeMap<String, Mission>,
    completed: BTreeSet<String>,
    total_xp: u32,
}

impl MissionDirector {
    pub fn new() -> Self { Self::default() }

    pub fn register(&mut self, mission: Mission) -> Result<(), MissionError> {
        if self.missions.contains_key(&mission.id) { return Err(MissionError::DuplicateId(mission.id)); }
        self.missions.insert(mission.id.clone(), mission);
        Ok(())
    }

    pub fn available(&self) -> Vec<&Mission> {
        self.missions.values().filter(|mission| {
            !self.completed.contains(&mission.id) && self.unlocked(mission)
        }).collect()
    }

    pub fn complete(&mut self, id: &str) -> Result<u32, MissionError> {
        let mission = self.missions.get(id).ok_or_else(|| MissionError::UnknownMission(id.into()))?;
        if self.completed.contains(id) { return Err(MissionError::AlreadyCompleted(id.into())); }
        if !self.unlocked(mission) { return Err(MissionError::Locked(id.into())); }
        self.completed.insert(id.into());
        self.total_xp += mission.reward_xp;
        Ok(mission.reward_xp)
    }

    pub fn total_xp(&self) -> u32 { self.total_xp }
    pub fn is_completed(&self, id: &str) -> bool { self.completed.contains(id) }

    fn unlocked(&self, mission: &Mission) -> bool {
        mission.prerequisites.iter().all(|required| self.completed.contains(required))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn director() -> MissionDirector {
        let mut director = MissionDirector::new();
        director.register(Mission::new("arrival", "Arrival", &[], 100)).unwrap();
        director.register(Mission::new("first-drive", "First Drive", &["arrival"], 200)).unwrap();
        director.register(Mission::new("finale", "Finale", &["first-drive"], 500)).unwrap();
        director
    }

    #[test]
    fn unlocks_missions_in_order() {
        let mut director = director();
        assert_eq!(director.available().iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["arrival"]);
        assert_eq!(director.complete("first-drive"), Err(MissionError::Locked("first-drive".into())));
        assert_eq!(director.complete("arrival"), Ok(100));
        assert_eq!(director.available().iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["first-drive"]);
        director.complete("first-drive").unwrap();
        director.complete("finale").unwrap();
        assert_eq!(director.total_xp(), 800);
        assert!(director.available().is_empty());
    }

    #[test]
    fn rejects_duplicate_registration_and_completion() {
        let mut director = director();
        assert_eq!(director.register(Mission::new("arrival", "Duplicate", &[], 0)), Err(MissionError::DuplicateId("arrival".into())));
        director.complete("arrival").unwrap();
        assert_eq!(director.complete("arrival"), Err(MissionError::AlreadyCompleted("arrival".into())));
        assert_eq!(director.total_xp(), 100);
    }

    #[test]
    fn rejects_unknown_missions() {
        let mut director = director();
        assert_eq!(director.complete("missing"), Err(MissionError::UnknownMission("missing".into())));
    }
}
