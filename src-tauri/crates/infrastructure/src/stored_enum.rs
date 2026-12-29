// The variant names are the persisted format.
// Keep the persisted variants and both exhaustive conversions in step.
macro_rules! stored_enum {
    ($stored:ident, $domain:ident, $($variant:ident),+ $(,)?) => {
        #[derive(serde::Serialize, serde::Deserialize)]
        enum $stored { $($variant),+ }

        impl From<&$domain> for $stored {
            fn from(value: &$domain) -> Self {
                match value { $($domain::$variant => Self::$variant),+ }
            }
        }

        impl From<$stored> for $domain {
            fn from(value: $stored) -> Self {
                match value { $($stored::$variant => Self::$variant),+ }
            }
        }
    };
}
