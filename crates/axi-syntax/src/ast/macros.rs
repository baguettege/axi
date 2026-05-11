macro_rules! impl_from {
    ($target:ident => $($node:ident),* $(,)?) => {
        $(
            impl From<$node> for $target {
                fn from(node: $node) -> Self {
                    Self::$node(node)
                }
            }
        )*
    };
}

pub(super) use impl_from;
