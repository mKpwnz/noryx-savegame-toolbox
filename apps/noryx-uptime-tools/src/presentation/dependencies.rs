use super::*;
impl Manager {
    pub(super) fn refresh_dependency_guards(&mut self) {
        let Some(saved) = &self.loaded else {
            self.dependency_blocks.clear();
            return;
        };
        self.dependency_blocks = match packs::dependencies::required_by(
            &saved.active,
            &self.installed,
            &self.additions,
            &self.removals,
        ) {
            Ok(graph) => graph
                .into_iter()
                .map(|(id, owners)| {
                    let names = owners
                        .iter()
                        .take(6)
                        .map(|id| pretty_id(id))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let extra = if owners.len() > 6 {
                        format!(" and {} more", owners.len() - 6)
                    } else {
                        String::new()
                    };
                    (id, format!("Required by {names}{extra}"))
                })
                .collect(),
            Err(error) => saved
                .active
                .iter()
                .map(|pack| (pack.id.clone(), error.to_string()))
                .collect(),
        };
    }
    pub(super) fn removal_reason(&self, id: &str) -> Option<&str> {
        self.dependency_blocks
            .get(id)
            .or_else(|| self.removal_blocks.get(id))
            .map(String::as_str)
    }
    pub(super) fn dependency_conflict(&self) -> Option<&str> {
        self.removals
            .iter()
            .find_map(|id| self.dependency_blocks.get(id).map(String::as_str))
    }
}
