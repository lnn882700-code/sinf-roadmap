# Lectura de usuarios y grupos

```rust,no_run
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use sinf::user::{Groups, Users};

let users = Users::new_with_refreshed_list()?;
for user in &users {
    println!("{} ({:?})", user.name(), user.id());
    if let Some(user) = users.get_user_by_id(user.id()) {
        println!("user: {:?}", user.name());
    }
}

let groups = Groups::new_with_refreshed_list()?;
for group in &groups {
    println!("{} ({:?})", group.name(), group.id());
}
# Ok(())
# }
```
