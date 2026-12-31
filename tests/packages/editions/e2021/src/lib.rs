// The same code in every edition.
include!("../../shared.rs");

const _: () = {
    #[macro_export]
    macro_rules! from_a_constant {
        () => {
            "from inside of a constant"
        };
    }
    mod deeper {
        #[macro_export]
        macro_rules! from_a_module_there {
            () => {
                "from a module there"
            };
        }
    }
};
