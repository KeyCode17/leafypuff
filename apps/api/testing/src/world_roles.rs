use leafypuff_api::domain::rbac::{Permission, Role};
use uuid::Uuid;

use crate::world::World;

const OPERATOR_ROLE: &str = "operator";

impl World {
    pub fn operator(&self, permissions: Vec<Permission>) -> Uuid {
        let role = Role {
            id: Uuid::new_v4(),
            name: OPERATOR_ROLE.to_owned(),
            description: None,
            permissions,
        };
        let caller = Uuid::new_v4();
        self.roles.define(role.clone());
        self.roles.hold(caller, role.id);
        caller
    }
}
