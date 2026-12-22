use boxstats::{FilmStat, summarize};

#[test]
fn counts_films_duplicates_and_bad_lines() {
    let log = "Solaris;1;5;45000;a\nSolaris;1;6;45000;b\n\nStalker;2;1;50000;c\nSolaris;1;5;45000;a\nbad line\n";
    let report = summarize(log);
    assert_eq!(
        report.films,
        vec![
            FilmStat { film: "Solaris".into(), tickets: 2, revenue: 90_000 },
            FilmStat { film: "Stalker".into(), tickets: 1, revenue: 50_000 },
        ]
    );
    assert_eq!(report.duplicates, 1);
    assert_eq!(report.bad_lines, vec![6]);
}

#[test]
fn empty_log() {
    assert_eq!(summarize(""), Default::default());
}
