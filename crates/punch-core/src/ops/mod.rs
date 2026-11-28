mod task;
pub use crate::process::Cancellation;
pub(crate) use task::bump_revision;

macro_rules! operation {
    ($module:ident) => {
        mod $module;
        pub use $module::*;
    };
}
operation!(project);
operation!(add);
operation!(list);
operation!(show);
operation!(move_task);
operation!(edit);
operation!(note);
operation!(archive);
operation!(ready);
operation!(plan);

operation!(sync);
operation!(claim);
operation!(bc);
operation!(update);
