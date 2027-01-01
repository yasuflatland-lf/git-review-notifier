use pr_nudger_domain::mirror_enum;

#[derive(Debug, PartialEq)]
enum Source {
    Idle,
    Running,
    Done,
}

mirror_enum! {
    #[derive(Debug, PartialEq)]
    enum Stored mirrors Source { Idle, Running, Done }
}

mirror_enum! {
    #[derive(Debug, PartialEq)]
    enum Output from Source { Idle, Running, Done, }
}

#[test]
fn every_variant_maps_to_the_variant_of_the_same_name() {
    for (source, stored, output) in [
        (Source::Idle, Stored::Idle, Output::Idle),
        (Source::Running, Stored::Running, Output::Running),
        (Source::Done, Stored::Done, Output::Done),
    ] {
        assert_eq!(Stored::from(&source), stored);
        assert_eq!(Output::from(&source), output);
        assert_eq!(Source::from(stored), source);
    }
}
