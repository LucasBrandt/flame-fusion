pub struct U; mod inner; pub fn here() -> String { format!("{} {} {}", module_path!(), file!(), inner::here()) }
