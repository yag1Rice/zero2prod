mod health_check;
mod subscriptions;
// These declare the two modules and tell Rust to load their corresponding files. The modules themselves are private.

pub use health_check::*;
pub use subscriptions::*;
// These publicly re-export all accessible public items (functions, structs, enums, etc.) from those modules.

//You're re-exporting the public items from both modules so they can be accessed directly through their parent module (routes).
// https://chatgpt.com/share/e/6b21f108-ede4-83ea-8656-bb45e8fa6e95
