/// Copies unit variants. Use `from` for one-way conversion or `mirrors` for both directions.
#[macro_export]
macro_rules! mirror_enum {
    ($(#[$meta:meta])* $vis:vis enum $copy:ident mirrors $source:ident { $($variant:ident),+ $(,)? }) => {
        $crate::mirror_enum! {
            $(#[$meta])*
            $vis enum $copy from $source { $($variant),+ }
        }

        impl From<$copy> for $source {
            fn from(value: $copy) -> Self {
                match value {
                    $($copy::$variant => Self::$variant,)+
                }
            }
        }
    };
    ($(#[$meta:meta])* $vis:vis enum $copy:ident from $source:ident { $($variant:ident),+ $(,)? }) => {
        $(#[$meta])*
        $vis enum $copy { $($variant),+ }

        impl From<&$source> for $copy {
            fn from(value: &$source) -> Self {
                match value {
                    $($source::$variant => Self::$variant,)+
                }
            }
        }
    };
}
