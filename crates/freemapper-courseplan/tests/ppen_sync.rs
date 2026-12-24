// SPDX-License-Identifier: AGPL-3.0-or-later

//! `sync_ppen` on the Lübeck example linked to a Purple Pen file (spec section 7, one test per merge case).

mod common;

use common::purple_pen::{luebeck_map, purple_pen_saves, root};
use common::valid_event;
use freemapper_courseplan::map::MapKind;
use freemapper_courseplan::omap::MapDocument;
use freemapper_courseplan::ppen_export::{
    Deletions, ExportNote, PpenExportError, Target, export_ppen_as, store_ids,
};
use freemapper_courseplan::sync::apply::SyncNote;
use freemapper_courseplan::sync::base::{BaseState, base_state, fnv1a64};
use freemapper_courseplan::sync::decide::Take;
use freemapper_courseplan::sync::{SyncError, SyncInput, SyncPlan, sync_ppen};
use freemapper_courseplan_model::{
    CircleGap, ControlCode, ControlKind, Course, CourseControl, CourseKind, Event, FlagKind,
    FlagPart, LegGap, LineAppearance, LineKind, MapPoint, ProjectFile, Side, SpecialColor,
    SyncState, TextStyle,
};
use std::path::{Path, PathBuf};

struct Setup {
    map: MapDocument,
    kind: MapKind,
    project: Event,
    base: String,
}

fn setup() -> Setup {
    let (map, kind) = luebeck_map();
    let dir = root().join("tests/fixtures/luebeck-sprint");
    let mut project = ProjectFile::load(&dir.join("luebeck-sprint.courseplan.toml"))
        .unwrap()
        .event;
    let exported = export_ppen_as(
        &project,
        &map,
        kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    store_ids(&mut project, &exported.ids);
    Setup {
        map,
        kind,
        project,
        base: exported.text,
    }
}

impl Setup {
    fn run(&self, project: &Event, theirs: &str, take: &[Take]) -> Result<SyncPlan, SyncError> {
        sync_ppen(SyncInput {
            project,
            base: Some(self.base.as_bytes()),
            theirs: theirs.as_bytes(),
            map: &self.map,
            kind: self.kind,
            take,
            base_note: None,
        })
    }
}

fn control<'a>(e: &'a mut Event, code: &str) -> &'a mut freemapper_courseplan_model::Control {
    e.controls.iter_mut().find(|c| c.code.0 == code).unwrap()
}

#[test]
fn nothing_changed_is_a_no_op() {
    let s = setup();
    let plan = s.run(&s.project, &s.base, &[]).unwrap();
    let SyncPlan::Ready {
        project,
        ppen,
        report,
        ..
    } = plan
    else {
        panic!("conflicts")
    };
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    let mut expected = s.project.clone();
    expected.sync = project.sync.clone();
    assert_eq!(project, expected);
}

fn ready(
    plan: Result<SyncPlan, SyncError>,
) -> (
    Event,
    Option<String>,
    String,
    freemapper_courseplan::sync::SyncReport,
) {
    match plan.unwrap() {
        SyncPlan::Ready {
            project,
            ppen,
            base,
            report,
        } => (project, ppen, base, report),
        SyncPlan::Conflicts(r) => panic!("conflicts: {:?}", r.conflicts),
    }
}

fn delete_control(e: &mut Event, code: &str) {
    e.controls.retain(|c| c.code.0 != code);
    for c in &mut e.courses {
        if let CourseKind::Individual { controls } = &mut c.kind {
            controls.retain(|cc| cc.code.0 != code);
        }
    }
}

/// Lines only in `a` and lines only in `b`.
fn line_diff(a: &str, b: &str) -> (Vec<String>, Vec<String>) {
    fn minus(x: &str, y: &str) -> Vec<String> {
        let mut rest: Vec<&str> = y.lines().collect();
        let mut out = Vec::new();
        for l in x.lines() {
            if let Some(p) = rest.iter().position(|r| *r == l) {
                rest.remove(p);
            } else {
                out.push(l.trim().to_owned());
            }
        }
        out
    }
    (minus(a, b), minus(b, a))
}

fn block<'a>(text: &'a str, code: &str) -> &'a str {
    let at = text.find(&format!("<code>{code}</code>")).unwrap();
    let from = text[..at].rfind("<control ").unwrap();
    let to = at + text[at..].find("</control>").unwrap();
    &text[from..to]
}

#[test]
fn purple_pen_defaults_are_no_change() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, true);
    assert_ne!(theirs, s.base);
    let (_, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn one_side_changed_each_way() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| control(e, "34").map_mm.x += 1.0, false);
    let mut ours = s.project.clone();
    control(&mut ours, "31").map_mm.x += 1.0;
    let (project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    let moved = project.controls.iter().find(|c| c.code.0 == "34").unwrap();
    let was = s
        .project
        .controls
        .iter()
        .find(|c| c.code.0 == "34")
        .unwrap();
    assert!((moved.map_mm.x - was.map_mm.x - 1.0).abs() < 1e-3);
    let own = project.controls.iter().find(|c| c.code.0 == "31").unwrap();
    assert!((own.map_mm.x - (-49.1)).abs() < 1e-3);
    let (gone, new) = line_diff(&theirs, &ppen.unwrap());
    assert_eq!(gone.len(), 1, "{gone:?}");
    assert_eq!(new.len(), 1, "{new:?}");
    assert!(gone[0].starts_with("<location"));
}

#[test]
fn both_sides_changed_is_listed_with_both_values() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| control(e, "34").map_mm.x += 1.0, false);
    let mut ours = s.project.clone();
    control(&mut ours, "34").map_mm.x += 2.0;
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(report.conflicts.len(), 1);
    let c = &report.conflicts[0];
    assert_eq!(c.key, "control/34/position");
    assert!(c.ours.contains(','), "{}", c.ours);
    assert!(c.theirs.contains(','), "{}", c.theirs);
    assert_ne!(c.ours, c.theirs);
}

#[test]
fn take_theirs_resolves() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| control(e, "34").map_mm.x += 1.0, false);
    let mut ours = s.project.clone();
    control(&mut ours, "34").map_mm.x += 2.0;
    let (project, ppen, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    let c = project.controls.iter().find(|c| c.code.0 == "34").unwrap();
    assert!((c.map_mm.x - (-1.2 + 1.0)).abs() < 1e-3, "{}", c.map_mm.x);
    assert!(ppen.is_none());
}

#[test]
fn deleted_on_one_side_is_deleted_on_the_other() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| delete_control(e, "37"), false);
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    assert!(project.controls.iter().all(|c| c.code.0 != "37"));

    let mut ours = s.project.clone();
    delete_control(&mut ours, "36");
    let (_, ppen, _, _) = ready(s.run(&ours, &s.base, &[]));
    let ppen = ppen.unwrap();
    assert!(!ppen.contains("<code>36</code>"));
    assert!(ppen.contains("<code>35</code>"));
}

#[test]
fn renamed_course_is_a_change_not_delete_plus_add() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| e.courses[0].name = "Lang".to_owned(), false);
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(project.courses.len(), 1);
    assert_eq!(project.courses[0].name, "Lang");
    assert_eq!(project.courses[0].classes, s.project.courses[0].classes);
}

#[test]
fn team_course_is_reported_not_written() {
    use freemapper_courseplan::sync::apply::SyncNote;
    use freemapper_courseplan_model::{ControlCode, CourseControl};
    let s = setup();
    let mut ours = s.project.clone();
    let cc = |c: &str| CourseControl {
        exchange: false,
        flip: false,
        circle_gaps: Vec::new(),
        leg_gaps: Vec::new(),
        code: ControlCode(c.to_owned()),
        number: None,
        bends: vec![],
        taped: false,
        flag_part: None,
        sheet_after: None,
        sheet_before: None,
    };
    ours.courses.push(Course {
        start_leg_gaps: Vec::new(),
        finish_circle_gaps: Vec::new(),
        name: "T".to_owned(),
        classes: vec![],
        start: ours.courses[0].start.clone(),
        finish: ours.courses[0].finish.clone(),
        start_bends: vec![],
        start_taped: false,
        print_area: None,
        climb_m: None,
        planned_print_scale: None,
        ppen_id: None,
        kind: CourseKind::Team {
            team_size: 2,
            mandatory: vec![cc("31"), cc("32")],
            free: vec![ControlCode("33".to_owned())],
        },
        secondary_title: None,
        length_override_m: None,
        load: None,
        hide_from_reports: false,
        first_control_number: 1,
        score_column: Default::default(),
        start_flag_part: None,
        map_issue: None,
    });
    let (project, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert!(report.notes.iter().any(|n| matches!(
        n,
        SyncNote::NotWritten(ExportNote::CourseSkipped { course, .. }) if course == "T"
    )));
    assert!(project.courses.iter().any(|c| c.name == "T"));
    assert!(ppen.is_none_or(|p| !p.contains("<name>T</name>")));
}

#[test]
fn new_control_never_takes_over_a_fresh_ppen_id() {
    let s = setup();
    let add = |e: &mut Event, code: &str, dx: f64| {
        let mut c = e
            .controls
            .iter()
            .find(|c| c.code.0 == "31")
            .unwrap()
            .clone();
        c.code.0 = code.to_owned();
        c.ppen_id = None;
        c.map_mm.x += dx;
        e.controls.push(c);
    };
    let theirs = purple_pen_saves(&s.base, |e| add(e, "39", 5.0), false);
    let mut ours = s.project.clone();
    add(&mut ours, "40", 9.0);
    let (project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    let ppen = ppen.unwrap();
    assert_eq!(block(&ppen, "39"), block(&theirs, "39"));
    assert!(ppen.contains("<code>40</code>"));
    let ids: Vec<_> = project
        .controls
        .iter()
        .filter(|c| c.code.0 == "39" || c.code.0 == "40")
        .map(|c| c.ppen_id)
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.iter().all(Option::is_some));
    assert_ne!(ids[0], ids[1]);
}

// Core guard: it drops all event ids when one code or name contradicts the base. The proposal to
// freemapper-print (`PatchOptions::ids_first`, "the caller vouches that the ids are this base's") would let
// the writer match by id there. The sync's check (`unmatched`, unit test in `sync.rs`) refuses a result in
// which the writer kept an object the merge modeled. Swapped codes and a renamed course in one sync land
// as a delete plus a new course, never as a second, ghost course.
#[test]
fn swapped_codes_and_a_renamed_course_land_without_a_ghost_course() {
    use freemapper_courseplan::edit::{rename_control, rename_course};
    use freemapper_courseplan_model::ControlCode;
    let s = setup();
    let mut ours = s.project.clone();
    let code = |c: &str| ControlCode(c.to_owned());
    rename_control(&mut ours, &code("31"), &code("tmp"));
    rename_control(&mut ours, &code("32"), &code("31"));
    rename_control(&mut ours, &code("tmp"), &code("32"));
    rename_course(&mut ours, "A", "Lang");
    // The swap and the rename land as plain changes: no ghost course, and the writer keeps no modeled object.
    let (_, ppen, _, _) = ready(s.run(&ours, &s.base, &[]));
    let ppen = ppen.expect("the swap and the rename change the file");
    assert_eq!(ppen.matches("<course ").count(), 1);
    assert!(ppen.contains("<name>Lang</name>"));
    assert!(!ppen.contains("<name>A</name>"));
}

#[test]
fn unknown_shape_is_refused() {
    let s = setup();
    let theirs = s
        .base
        .replace("</course-scribe-event>", "<future/></course-scribe-event>");
    assert_ne!(theirs, s.base);
    let result = s.run(&s.project, &theirs, &[]);
    assert!(
        matches!(result, Err(SyncError::UnknownVersion(_))),
        "{result:?}"
    );
    // Also with edits on the other side.
    let mut ours = s.project.clone();
    control(&mut ours, "31").map_mm.x += 1.0;
    let result = s.run(&ours, &theirs, &[]);
    assert!(
        matches!(result, Err(SyncError::UnknownVersion(_))),
        "{result:?}"
    );
}

fn control_id(text: &str, code: &str) -> String {
    let at = text.find(&format!("<code>{code}</code>")).unwrap();
    let from = text[..at].rfind("<control id=\"").unwrap() + "<control id=\"".len();
    text[from..from + text[from..].find('"').unwrap()].to_owned()
}

fn kind_id(text: &str, kind: &str) -> String {
    let at = text.find(&format!("kind=\"{kind}\"")).unwrap();
    let from = text[..at].rfind("<control id=\"").unwrap() + "<control id=\"".len();
    text[from..from + text[from..].find('"').unwrap()].to_owned()
}

#[test]
fn a_score_course_the_project_lacks_goes_with_its_control() {
    use freemapper_courseplan::sync::apply::SyncNote;
    let s = setup();
    let eol = if s.base.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let (start, finish, c36) = (
        kind_id(&s.base, "start"),
        kind_id(&s.base, "finish"),
        control_id(&s.base, "36"),
    );
    let score = [
        r#"<course id="900" kind="score" order="9">"#.to_owned(),
        "<name>Sc</name>".to_owned(),
        r#"<first course-control="900" />"#.to_owned(),
        r#"<options print-scale="4000" description-kind="symbols" />"#.to_owned(),
        "</course>".to_owned(),
        format!(r#"<course-control id="900" control="{start}"><next course-control="901" /></course-control>"#),
        format!(r#"<course-control id="901" control="{c36}"><next course-control="902" /></course-control>"#),
        format!(r#"<course-control id="902" control="{finish}" />"#),
        "</course-scribe-event>".to_owned(),
    ]
    .join(eol);
    let with_score = |t: &str| {
        let (course, rest) = score.split_once(&format!("</course>{eol}")).unwrap();
        let at = t.rfind("</course>").unwrap() + "</course>".len();
        let mut out = t[..at].to_owned();
        out.push_str(eol);
        out.push_str(course);
        out.push_str("</course>");
        out.push_str(&t[at..t.rfind("</course-scribe-event>").unwrap()]);
        out.push_str(rest);
        out
    };
    let base = with_score(&s.base);
    let theirs = with_score(&s.base);
    let mut ours = s.project.clone();
    delete_control(&mut ours, "36");
    let plan = sync_ppen(SyncInput {
        project: &ours,
        base: Some(base.as_bytes()),
        theirs: theirs.as_bytes(),
        map: &s.map,
        kind: s.kind,
        take: &[],
        base_note: None,
    });
    let (project, ppen, _, report) = ready(plan);
    // The score course is read now (ADR 0120): the project does not hold it, the file's base does, so the
    // project's deletion goes to the file with the control. Nothing is kept alive.
    let ppen = ppen.expect("the file changes");
    assert!(!ppen.contains("<name>Sc</name>"), "{ppen}");
    assert!(!ppen.contains("<code>36</code>"));
    assert!(project.controls.iter().all(|c| c.code.0 != "36"));
    assert!(
        report
            .notes
            .iter()
            .all(|n| !matches!(n, SyncNote::DeletionKept { .. })),
        "{:?}",
        report.notes
    );
}

fn fixture(name: &str) -> String {
    std::fs::read_to_string(root().join("tests/fixtures/ppen").join(name)).unwrap()
}

#[test]
fn real_purple_pen_4_edits_merge() {
    use freemapper_courseplan::ppen_import::import_ppen_as;
    let (map, kind) = luebeck_map();
    let base = fixture("luebeck-sprint-pp4-unchanged.ppen");
    let theirs = fixture("luebeck-sprint-pp4-changed.ppen");
    let import = import_ppen_as(base.as_bytes(), &map, kind).unwrap();
    let mut project = common::valid_event(&import);
    control(&mut project, "31").map_mm.x += 1.0;
    control(&mut project, "32").description.f = Some("10.1".to_owned());
    let plan = sync_ppen(SyncInput {
        project: &project,
        base: Some(base.as_bytes()),
        theirs: theirs.as_bytes(),
        map: &map,
        kind,
        take: &[],
        base_note: None,
    });
    let (merged, ppen, _, _) = ready(plan);
    let get = |code: &str| merged.controls.iter().find(|c| c.code.0 == code).unwrap();
    assert!((get("34").map_mm.x - 9.126054).abs() < 2e-3);
    assert!((get("34").map_mm.y - (-4.836937)).abs() < 2e-3);
    // The file's `<description box="D">` sits at control 35 (the brief said 34).
    assert!(get("35").description.d.is_some());
    get("38");
    get("39");
    let CourseKind::Individual { controls } = &merged.courses[0].kind else {
        panic!()
    };
    let codes: Vec<&str> = controls.iter().map(|c| c.code.0.as_str()).collect();
    let p34 = codes.iter().position(|c| *c == "34").unwrap();
    assert_eq!(codes[p34 - 1], "38", "{codes:?}");
    let b = merged.courses.iter().find(|c| c.name == "B").unwrap();
    assert!(b.classes.is_empty());
    assert!((get("31").map_mm.x - (-50.1 + 1.0)).abs() < 2e-3);
    assert_eq!(get("32").description.f.as_deref(), Some("10.1"));
    let (gone, new) = line_diff(&theirs, &ppen.unwrap());
    assert_eq!(
        gone,
        vec![r#"<location x="-50.1" y="3.6" />"#.to_owned()],
        "{new:?}"
    );
    // I1: course B was added by Purple Pen without pinned numbers; the sync pins none for it.
    assert!(
        new.iter().all(|l| !l.starts_with("<number-location")),
        "{new:?}"
    );
    assert!(new.iter().any(|l| l.starts_with("<location x=\"-49.1")));
    assert!(new.iter().any(|l| l.starts_with("<description box=\"F\"")));
}

const LINK: &str = "../purple-pen/luebeck.ppen";

fn recorded(base: &str) -> SyncState {
    SyncState {
        ppen: Some(PathBuf::from(LINK)),
        base_fnv1a64: Some(fnv1a64(base.as_bytes())),
        decisions: vec![],
    }
}

impl Setup {
    /// What the CLI does: judge the stored base, then sync with what that gives.
    fn run_stored(
        &self,
        project: &Event,
        stored: Option<&str>,
        theirs: &str,
    ) -> Result<SyncPlan, SyncError> {
        let state = base_state(
            project.sync.as_ref(),
            Path::new(LINK),
            stored.map(str::as_bytes),
            theirs.as_bytes(),
        );
        let (base, base_note) = state.resolve(stored.map(str::as_bytes), theirs.as_bytes());
        sync_ppen(SyncInput {
            project,
            base: base.as_deref(),
            theirs: theirs.as_bytes(),
            map: &self.map,
            kind: self.kind,
            take: &[],
            base_note,
        })
    }
}

#[test]
fn ignored_base_deletes_nothing() {
    let s = setup();
    let mut ours = s.project.clone();
    delete_control(&mut ours, "36");
    let run = |take: &[Take]| {
        sync_ppen(SyncInput {
            project: &ours,
            base: None,
            theirs: s.base.as_bytes(),
            map: &s.map,
            kind: s.kind,
            take,
            base_note: Some(SyncNote::BaseIgnored { why: "missing" }),
        })
    };
    // Without a base the differing stop list is a conflict, not a deletion.
    let SyncPlan::Conflicts(report) = run(&[]).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(report.conflicts.len(), 1);
    assert_eq!(report.conflicts[0].key, "course/A/stops");
    assert!(
        report
            .notes
            .contains(&SyncNote::BaseIgnored { why: "missing" })
    );
    // Taking the .ppen brings 36 back, and the file keeps it.
    let (project, ppen, _, report) = ready(run(&[Take::All(Side::Theirs)]));
    assert!(project.controls.iter().any(|c| c.code.0 == "36"));
    assert!(ppen.is_none_or(|p| p.contains("<code>36</code>")));
    assert!(
        report
            .notes
            .contains(&SyncNote::BaseIgnored { why: "missing" })
    );
}

#[test]
fn foreign_base_is_ignored() {
    let s = setup();
    // The stored base belongs to another event (it still has a control the project never had).
    let foreign = purple_pen_saves(&s.base, |e| delete_control(e, "37"), false);
    let mut ours = s.project.clone();
    ours.sync = Some(recorded("the base of the last sync"));
    assert_eq!(
        base_state(
            ours.sync.as_ref(),
            Path::new(LINK),
            Some(foreign.as_bytes()),
            s.base.as_bytes()
        ),
        BaseState::Ignore("hash")
    );
    let (project, ppen, _, report) = ready(s.run_stored(&ours, Some(&foreign), &s.base));
    assert!(project.controls.iter().any(|c| c.code.0 == "37"));
    assert!(ppen.is_none());
    assert!(
        report
            .notes
            .contains(&SyncNote::BaseIgnored { why: "hash" })
    );
}

#[test]
fn crash_after_ppen_write_converges() {
    let s = setup();
    let mut ours = s.project.clone();
    ours.sync = Some(recorded(&s.base));
    control(&mut ours, "31").map_mm.x += 1.0;
    let (merged, ppen, _, _) = ready(s.run_stored(&ours, Some(&s.base), &s.base));
    let written = ppen.unwrap();
    // The crash: the .ppen is new, the project and the base are still the old ones.
    let (again, ppen, base, report) = ready(s.run_stored(&ours, Some(&s.base), &written));
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none(), "the .ppen needs no second write");
    assert_eq!(base, written);
    let a = again.controls.iter().find(|c| c.code.0 == "31").unwrap();
    let b = merged.controls.iter().find(|c| c.code.0 == "31").unwrap();
    assert!((a.map_mm.x - b.map_mm.x).abs() < 1e-3);
    assert!(report.notes.is_empty(), "{:?}", report.notes);
}

#[test]
fn crash_after_project_write_repairs_base() {
    let s = setup();
    let mut ours = s.project.clone();
    ours.sync = Some(recorded(&s.base));
    control(&mut ours, "31").map_mm.x += 1.0;
    let (mut merged, ppen, _, _) = ready(s.run_stored(&ours, Some(&s.base), &s.base));
    let written = ppen.unwrap();
    // The crash: .ppen and project are written, the base copy is still the old one.
    merged.sync = Some(recorded(&written));
    assert_eq!(
        base_state(
            merged.sync.as_ref(),
            Path::new(LINK),
            Some(s.base.as_bytes()),
            written.as_bytes()
        ),
        BaseState::Repair
    );
    let (project, ppen, base, report) = ready(s.run_stored(&merged, Some(&s.base), &written));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert!(report.notes.contains(&SyncNote::BaseRepaired));
    assert_eq!(base, written);
    let moved = project.controls.iter().find(|c| c.code.0 == "31").unwrap();
    assert!((moved.map_mm.x - (-49.1)).abs() < 1e-3);
}

fn set_stops(e: &mut Event, course: &str, codes: &[&str]) {
    let c = e.courses.iter_mut().find(|c| c.name == course).unwrap();
    let CourseKind::Individual { controls } = &mut c.kind else {
        panic!("not an individual course")
    };
    let old = controls.clone();
    *controls = codes
        .iter()
        .map(|c| CourseControl {
            exchange: false,
            flip: false,
            circle_gaps: Vec::new(),
            leg_gaps: Vec::new(),
            code: ControlCode((*c).to_owned()),
            number: old
                .iter()
                .find(|o| o.code.0 == *c)
                .and_then(|o| o.number.clone()),
            bends: vec![],
            taped: false,
            flag_part: None,
            sheet_after: None,
            sheet_before: None,
        })
        .collect();
}

fn stops(e: &Event, course: &str) -> Vec<String> {
    let c = e.courses.iter().find(|c| c.name == course).unwrap();
    let CourseKind::Individual { controls } = &c.kind else {
        panic!("not an individual course")
    };
    controls.iter().map(|c| c.code.0.clone()).collect()
}

/// Purple Pen's file with course A cut to `codes` (the project's other state stays the base).
fn theirs_with_stops(s: &Setup, codes: &[&str]) -> String {
    let mut pp = s.project.clone();
    set_stops(&mut pp, "A", codes);
    pp.accepted_findings.clear();
    export_ppen_as(
        &pp,
        &s.map,
        s.kind,
        Target {
            base: Some(s.base.as_bytes()),
            linked: true,
            map_path: String::new(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap()
    .text
}

/// C1: the project runs `31 32` twice and Purple Pen drops 31. Removing one visit of a repeated identity
/// does not converge on a re-merge, so the merge asks.
#[test]
fn a_repeated_loop_with_a_deleted_visit_asks() {
    let s = setup();
    let theirs = theirs_with_stops(&s, &["32", "33", "34", "35", "36", "37"]);
    let mut ours = s.project.clone();
    set_stops(
        &mut ours,
        "A",
        &["31", "32", "31", "32", "33", "34", "35", "36", "37"],
    );
    ours.accepted_findings.clear();
    assert!(
        matches!(s.run(&ours, &theirs, &[]).unwrap(), SyncPlan::Conflicts(_)),
        "the merge must ask"
    );
}

/// D13: after a crash between the `.ppen` write and the project write, the rerun merges the written file
/// against the old project and must give the same stops, also when the clean merge keeps a repeated stop
/// (the project adds a loop in the middle, Purple Pen drops the last stop).
#[test]
fn crash_after_ppen_write_converges_for_a_repeated_loop() {
    let s = setup();
    let theirs = theirs_with_stops(&s, &["31", "32", "33", "34", "35", "36"]);
    let mut ours = s.project.clone();
    set_stops(
        &mut ours,
        "A",
        &["31", "32", "33", "34", "33", "34", "35", "36", "37"],
    );
    ours.accepted_findings.clear();
    let SyncPlan::Ready {
        project: merged,
        ppen: Some(written),
        ..
    } = s.run(&ours, &theirs, &[]).unwrap()
    else {
        panic!("a clean merge that writes the .ppen was expected");
    };
    let expected = ["31", "32", "33", "34", "33", "34", "35", "36"];
    assert_eq!(stops(&merged, "A"), expected);
    let (again, _, _, _) = ready(s.run(&ours, &written, &[]));
    assert_eq!(stops(&again, "A"), stops(&merged, "A"));
}

fn id_of(text: &str, needle: &str) -> String {
    let at = text.find(needle).unwrap();
    let from = text[..at].rfind("<control id=\"").unwrap() + "<control id=\"".len();
    text[from..from + text[from..].find('"').unwrap()].to_owned()
}

/// Adds a course whose only course-control after the start carries a `variation` attribute: the import
/// skips it, the D11 scan must still see that it visits `control_id`.
fn with_variation_course(text: &str, control_id: &str, name: &str) -> String {
    let start = id_of(text, "kind=\"start\"");
    let finish = id_of(text, "kind=\"finish\"");
    let course = format!(
        "  <course id=\"2\" kind=\"normal\" order=\"2\">\n    <name>{name}</name>\n    <first course-control=\"100\" />\n    <options print-scale=\"4000\" description-kind=\"symbols\" />\n  </course>\n"
    );
    let ccs = format!(
        "  <course-control id=\"100\" control=\"{start}\">\n    <next course-control=\"101\" />\n  </course-control>\n  <course-control id=\"101\" control=\"{control_id}\" variation=\"A\">\n    <next course-control=\"102\" />\n  </course-control>\n  <course-control id=\"102\" control=\"{finish}\" />\n"
    );
    let at = text.find("  <course-control id=").unwrap();
    let mut out = format!("{}{}{}", &text[..at], course, &text[at..]);
    let end = out.rfind("</course-scribe-event>").unwrap();
    out.insert_str(end, &ccs);
    out
}

#[test]
fn variation_course_keeps_a_deleted_control_alive() {
    let s = setup();
    let c36 = id_of(&s.base, "<code>36</code>");
    let base = with_variation_course(&s.base, &c36, "V");
    let mut ours = s.project.clone();
    delete_control(&mut ours, "36");
    ours.accepted_findings.clear();
    let plan = sync_ppen(SyncInput {
        project: &ours,
        base: Some(base.as_bytes()),
        theirs: base.as_bytes(),
        map: &s.map,
        kind: s.kind,
        take: &[],
        base_note: None,
    });
    let (project, ppen, _, report) = ready(plan);
    assert!(
        report.notes.contains(&SyncNote::DeletionKept {
            control: "36".to_owned(),
            course: "V".to_owned()
        }),
        "{:?}",
        report.notes
    );
    assert!(
        report.changes.iter().all(|c| c.key != "control/36"),
        "{:?}",
        report.changes
    );
    let ppen = ppen.expect("course A lost 36, so the file changes");
    assert!(ppen.contains("<code>36</code>"));
    assert!(ppen.contains(&format!("control=\"{c36}\" variation=\"A\"")));
    assert!(project.controls.iter().all(|c| c.code.0 != "36"));
    assert_eq!(
        ppen.matches(&format!("\" control=\"{c36}\"")).count(),
        1,
        "only the variation course-control is left"
    );
}

/// The unchanged Purple Pen 4 file plus `controls` new controls and `courses` new courses of `stops` stops.
fn with_many_additions(base: &str, controls: u32, courses: u32, stops: u32) -> String {
    use std::fmt::Write as _;
    let mut ctl = String::new();
    for i in 0..controls {
        let id = 1000 + i;
        let (x, y) = (
            f64::from(i % 100) * 2.0 - 100.0,
            f64::from(i / 100) * 2.0 - 100.0,
        );
        write!(
            ctl,
            "  <control id=\"{id}\" kind=\"normal\">\n    <code>{}</code>\n    <location x=\"{x}\" y=\"{y}\" />\n  </control>\n",
            1000 + i
        )
        .unwrap();
    }
    let mut crs = String::new();
    let mut cc = String::new();
    let mut next_cc = 1000u32;
    for c in 0..courses {
        let first = next_cc;
        write!(
            crs,
            "  <course id=\"{}\" kind=\"normal\" order=\"{}\">\n    <name>P{c}</name>\n    <first course-control=\"{first}\" />\n    <options print-scale=\"4000\" description-kind=\"symbols\" />\n  </course>\n",
            1000 + c,
            2 + c
        )
        .unwrap();
        let mut chain = vec![1u32]; // the start control
        chain.extend((0..stops).map(|k| 1000 + (c * 7 + k * 13) % controls));
        chain.push(2); // the finish
        for (k, control) in chain.iter().enumerate() {
            write!(
                cc,
                "  <course-control id=\"{}\" control=\"{control}\"",
                next_cc + k as u32
            )
            .unwrap();
            if k + 1 < chain.len() {
                write!(
                    cc,
                    ">\n    <next course-control=\"{}\" />\n  </course-control>\n",
                    next_cc + k as u32 + 1
                )
                .unwrap();
            } else {
                cc.push_str(" />\n");
            }
        }
        next_cc += chain.len() as u32;
    }
    let at = base.find("  <course id=").unwrap();
    let mut out = format!("{}{ctl}{crs}{}", &base[..at], &base[at..]);
    let end = out.rfind("</course-scribe-event>").unwrap();
    out.insert_str(end, &cc);
    out
}

/// Syncs a Purple Pen file that adds `controls` controls and `courses` courses of 50 stops; returns the time.
fn time_large_addition(controls: u32, courses: u32) -> std::time::Duration {
    use freemapper_courseplan::ppen_import::import_ppen_as;
    let (map, kind) = luebeck_map();
    let base = fixture("luebeck-sprint-pp4-unchanged.ppen");
    let theirs = with_many_additions(&base, controls, courses, 50);
    let import = import_ppen_as(base.as_bytes(), &map, kind).unwrap();
    let project = common::valid_event(&import);
    let started = std::time::Instant::now();
    let plan = sync_ppen(SyncInput {
        project: &project,
        base: Some(base.as_bytes()),
        theirs: theirs.as_bytes(),
        map: &map,
        kind,
        take: &[],
        base_note: None,
    })
    .unwrap();
    let elapsed = started.elapsed();
    let (merged, _, _, _) = ready(Ok(plan));
    assert_eq!(
        merged.courses.len(),
        project.courses.len() + courses as usize
    );
    elapsed
}

/// I2: classify and apply used to scan every field and every course per leg (88 s on 10,000 controls).
///
/// The test catches that blow-up by its growth, not by an absolute time: wall-clock time of a CPU-bound debug
/// build scales with the load of the machine (3 to 12 times on a busy CI host), so a fixed limit is flaky.
/// It measures three sizes n, 2n and 4n, takes the faster of two runs per size to drop outliers, and asserts
/// t(4n) / t(n) < 10. Linear work gives about 4, quadratic work 16. (Thread CPU time would be steadier, but
/// reading it needs `libc`, which this crate does not depend on.) The absolute bound is only a hang guard.
#[test]
fn a_large_purple_pen_addition_syncs_in_reasonable_time() {
    let fastest = |controls: u32, courses: u32| {
        (0..2)
            .map(|_| time_large_addition(controls, courses))
            .min()
            .unwrap()
    };
    let (n1, n2, n4) = (
        fastest(1_000, 100),
        fastest(2_000, 200),
        fastest(4_000, 400),
    );
    assert!(
        n4 < std::time::Duration::from_secs(300),
        "sync of the largest size took {n4:?}"
    );
    let floor = std::time::Duration::from_millis(200);
    let ratio = n4.as_secs_f64() / n1.max(floor).as_secs_f64();
    assert!(
        ratio < 10.0,
        "t(n) = {n1:?}, t(2n) = {n2:?}, t(4n) = {n4:?}: t(4n) / t(n) = {ratio:.1}, quadratic would be 16"
    );
}

/// M9: D11 matches the courses the import skipped by Purple Pen id, not by name; a skipped course that
/// carries the name of a modeled one still keeps its control.
#[test]
fn a_skipped_course_named_like_a_modeled_one_still_keeps_its_control() {
    let s = setup();
    let c36 = id_of(&s.base, "<code>36</code>");
    let base = with_variation_course(&s.base, &c36, "A");
    let mut ours = s.project.clone();
    delete_control(&mut ours, "36");
    ours.accepted_findings.clear();
    let plan = sync_ppen(SyncInput {
        project: &ours,
        base: Some(base.as_bytes()),
        theirs: base.as_bytes(),
        map: &s.map,
        kind: s.kind,
        take: &[],
        base_note: None,
    });
    let (_, ppen, _, report) = ready(plan);
    assert!(
        report.notes.contains(&SyncNote::DeletionKept {
            control: "36".to_owned(),
            course: "A".to_owned()
        }),
        "{:?}",
        report.notes
    );
    assert!(ppen.expect("the file changes").contains("<code>36</code>"));
}

/// The changed pp4 file with course B's stop at control 4 pinned like course A's, in the layout of `text`.
fn with_pinned_b_stop(text: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let at = format!("<next course-control=\"15\" />{eol}");
    let pin = format!("    <number-location x=\"0.24777585\" y=\"5.675\" />{eol}");
    let mut out = String::new();
    let (head, tail) = text.split_once(&at).expect("course-control 14");
    out.push_str(head);
    out.push_str(&at);
    out.push_str(&format!("    {}", pin.trim_start()));
    out.push_str(tail);
    out
}

/// I1: Purple Pen resets one course's number to automatic; the sync keeps it automatic there and keeps the
/// other course's placement, now and on every later sync.
#[test]
fn a_number_reset_to_automatic_in_purple_pen_sticks() {
    use freemapper_courseplan::ppen_import::import_ppen_as;
    let (map, kind) = luebeck_map();
    let theirs = fixture("luebeck-sprint-pp4-changed.ppen");
    let base = with_pinned_b_stop(&theirs);
    let import = import_ppen_as(base.as_bytes(), &map, kind).unwrap();
    let project = common::valid_event(&import);
    let run = |project: &Event, base: &str| {
        ready(sync_ppen(SyncInput {
            project,
            base: Some(base.as_bytes()),
            theirs: theirs.as_bytes(),
            map: &map,
            kind,
            take: &[],
            base_note: None,
        }))
    };
    let (merged, ppen, written_base, _) = run(&project, &base);
    // The file is Purple Pen's own: nothing to write.
    assert!(ppen.is_none(), "{:?}", ppen.map(|p| line_diff(&theirs, &p)));
    let numbers = |e: &Event, course: &str, code: &str| {
        let c = e.courses.iter().find(|c| c.name == course).unwrap();
        let CourseKind::Individual { controls } = &c.kind else {
            panic!()
        };
        let cc = controls.iter().find(|cc| cc.code.0 == code).unwrap();
        cc.number.clone().or(e
            .controls
            .iter()
            .find(|c| c.code.0 == code)
            .unwrap()
            .number
            .clone())
    };
    assert!(
        numbers(&merged, "A", "32").is_some(),
        "A keeps its placement"
    );
    assert!(numbers(&merged, "B", "32").is_none(), "B is automatic");
    // A second sync changes nothing.
    let mut again = merged.clone();
    again.sync = None;
    let (m2, p2, _, report) = run(&again, &written_base);
    assert!(p2.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert!(numbers(&m2, "B", "32").is_none());
}

/// Wave C, I1: a reset to automatic removes the control's central placement; team and relay stops of the
/// project that fall back to it keep the placement.
#[test]
fn a_number_reset_keeps_the_placement_of_team_and_relay_stops() {
    use freemapper_courseplan::ppen_import::import_ppen_as;
    use freemapper_courseplan_model::RelayPart;
    let (map, kind) = luebeck_map();
    let theirs = fixture("luebeck-sprint-pp4-changed.ppen");
    let base = with_pinned_b_stop(&theirs);
    let import = import_ppen_as(base.as_bytes(), &map, kind).unwrap();
    let mut project = common::valid_event(&import);
    let cc = |code: &str| CourseControl {
        exchange: false,
        flip: false,
        circle_gaps: Vec::new(),
        leg_gaps: Vec::new(),
        code: ControlCode(code.to_owned()),
        number: None,
        bends: vec![],
        taped: false,
        flag_part: None,
        sheet_after: None,
        sheet_before: None,
    };
    let template = project.courses[0].clone();
    let mut team = template.clone();
    team.name = "Team".to_owned();
    team.ppen_id = None;
    team.classes = vec![];
    team.kind = CourseKind::Team {
        team_size: 2,
        mandatory: vec![cc("32")],
        free: vec![],
    };
    let mut relay = template;
    relay.name = "Relay".to_owned();
    relay.ppen_id = None;
    relay.classes = vec![];
    relay.kind = CourseKind::Relay {
        legs: 2,
        parts: vec![
            RelayPart::Common {
                controls: vec![cc("32")],
            },
            RelayPart::Fork {
                variants: vec![vec![cc("32")], vec![cc("33")]],
            },
        ],
    };
    project.courses.push(team);
    project.courses.push(relay);
    let central_before = project
        .controls
        .iter()
        .find(|c| c.code.0 == "32")
        .unwrap()
        .number
        .clone();
    assert!(central_before.is_some(), "32 has a central placement");
    let (merged, _, _, _) = ready(sync_ppen(SyncInput {
        project: &project,
        base: Some(base.as_bytes()),
        theirs: theirs.as_bytes(),
        map: &map,
        kind,
        take: &[],
        base_note: None,
    }));
    let resolved = |e: &Event, cc: &CourseControl| {
        cc.number.clone().or(e
            .controls
            .iter()
            .find(|c| c.code.0 == cc.code.0)
            .unwrap()
            .number
            .clone())
    };
    for c in &merged.courses {
        match &c.kind {
            CourseKind::Team { mandatory, .. } => {
                assert_eq!(resolved(&merged, &mandatory[0]), central_before, "team");
            }
            CourseKind::Relay { parts, .. } => {
                for p in parts {
                    let stops: Vec<&CourseControl> = match p {
                        RelayPart::Common { controls } => controls.iter().collect(),
                        RelayPart::Fork { variants } => variants.iter().flatten().collect(),
                    };
                    for s in stops.into_iter().filter(|s| s.code.0 == "32") {
                        assert_eq!(resolved(&merged, s), central_before, "relay");
                    }
                }
            }
            _ => {}
        }
    }
}

/// Purple Pen moves the start: the project follows. The key of a special object's own field used to
/// subtract the number of controls from the object's index.
#[test]
fn a_start_moved_in_purple_pen_follows() {
    let s = setup();
    let from = "<location x=\"-97.4\" y=\"3.6\" />";
    assert!(s.base.contains(from));
    let theirs = s.base.replacen(from, "<location x=\"-97\" y=\"3.6\" />", 1);
    let (merged, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let start = merged
        .specials
        .iter()
        .find(|x| x.id() == "S1")
        .expect("the start");
    let freemapper_courseplan_model::SpecialObject::Start { map_mm, .. } = start else {
        panic!()
    };
    assert!((map_mm.x - (-97.0)).abs() < 2e-3, "{map_mm:?}");
    assert!(
        report.changes.iter().any(|c| c.key == "special/S1"),
        "{:?}",
        report.changes
    );
}

/// M1: a conflict settled by a take is a change of the report, with the side that won; so is a change that
/// both sides made the same way.
#[test]
fn the_report_lists_settled_conflicts_and_same_changes() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| control(e, "34").map_mm.x += 1.0, false);
    let mut ours = s.project.clone();
    control(&mut ours, "34").map_mm.x += 2.0;
    let (_, _, _, report) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    let change = report
        .changes
        .iter()
        .find(|c| c.key == "control/34/position")
        .expect("the settled conflict is listed");
    assert_eq!(
        change.side,
        freemapper_courseplan::sync::merge3::Pick::Theirs
    );
    // Both sides move 34 to the same place.
    let mut same = s.project.clone();
    control(&mut same, "34").map_mm.x += 1.0;
    let (_, _, _, report) = ready(s.run(&same, &theirs, &[]));
    let change = report
        .changes
        .iter()
        .find(|c| c.key == "control/34/position")
        .expect("the same change is listed");
    assert_eq!(change.side, freemapper_courseplan::sync::merge3::Pick::Both);
}

/// M12: after a base copy was ignored because the link changed, the project's Purple Pen ids may come from
/// another file; they must not pair objects.
#[test]
fn project_ids_do_not_pair_objects_after_another_link() {
    let s = setup();
    // Purple Pen's control 37 is called 99 there; the project still calls it 37 (same Purple Pen id).
    let theirs = s.base.replacen("<code>37</code>", "<code>99</code>", 1);
    let run = |why: &'static str| {
        sync_ppen(SyncInput {
            project: &s.project,
            base: None,
            theirs: theirs.as_bytes(),
            map: &s.map,
            kind: s.kind,
            take: &[Take::All(Side::Theirs)],
            base_note: Some(SyncNote::BaseIgnored { why }),
        })
    };
    let keys = |why: &'static str| -> Vec<String> {
        let (_, _, _, report) = ready(run(why));
        report.changes.iter().map(|c| c.key.clone()).collect()
    };
    let missing = keys("missing");
    let other = keys("other link");
    assert!(
        missing.iter().any(|k| k == "control/37/code"),
        "ids pair 37 with 99: {missing:?}"
    );
    assert!(
        !other.iter().any(|k| k == "control/37/code"),
        "ids must not pair: {other:?}"
    );
}

#[test]
fn sync_takes_f_text_changed_in_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| control(e, "34").description.f_text = Some("5x5|3".to_owned()),
        false,
    );
    let (project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let c = project.controls.iter().find(|c| c.code.0 == "34").unwrap();
    assert_eq!(c.description.f_text.as_deref(), Some("5x5|3"));
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn sync_keeps_f_text_changed_here() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, false);
    let mut ours = s.project.clone();
    control(&mut ours, "34").description.f_text = Some("2×3 m".to_owned());
    let (project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    let c = project.controls.iter().find(|c| c.code.0 == "34").unwrap();
    assert_eq!(c.description.f_text.as_deref(), Some("2×3 m"));
    let ppen = ppen.expect("the text goes to the Purple Pen file");
    assert!(ppen.contains("2×3 m"), "{ppen}");
}

#[test]
fn sync_reports_a_conflict_when_both_changed_f_text() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| control(e, "34").description.f_text = Some("a".to_owned()),
        false,
    );
    let mut ours = s.project.clone();
    control(&mut ours, "34").description.f_text = Some("b".to_owned());
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
    let c = &report.conflicts[0];
    assert_eq!(c.key, "control/34/column-text");
    assert_eq!(c.ours, "b");
    assert_eq!(c.theirs, "a");
    let (project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    let c = project.controls.iter().find(|c| c.code.0 == "34").unwrap();
    assert_eq!(c.description.f_text.as_deref(), Some("a"));
}

#[test]
fn sync_f_text_does_not_touch_f_symbol() {
    let s = setup();
    let mut ours = s.project.clone();
    control(&mut ours, "34").description.f = Some("10.1".to_owned());
    let theirs = purple_pen_saves(
        &s.base,
        |e| control(e, "34").description.f_text = Some("5x5".to_owned()),
        false,
    );
    let (project, _, _, report) = ready(s.run(&ours, &theirs, &[]));
    assert!(report.conflicts.is_empty());
    let c = project.controls.iter().find(|c| c.code.0 == "34").unwrap();
    assert_eq!(c.description.f.as_deref(), Some("10.1"));
    assert_eq!(c.description.f_text.as_deref(), Some("5x5"));
}

fn start(e: &mut Event) -> &mut freemapper_courseplan_model::ControlDescription {
    match e
        .specials
        .iter_mut()
        .find(|s| matches!(s, freemapper_courseplan_model::SpecialObject::Start { .. }))
        .unwrap()
    {
        freemapper_courseplan_model::SpecialObject::Start { description, .. } => description,
        _ => unreachable!(),
    }
}

#[test]
fn sync_keeps_start_description_changed_here() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, false);
    let mut ours = s.project.clone();
    start(&mut ours).d = Some("1.10".to_owned());
    start(&mut ours).f_text = Some("2×3 m".to_owned());
    let (mut project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    assert_eq!(start(&mut project).d.as_deref(), Some("1.10"));
    assert_eq!(start(&mut project).f_text.as_deref(), Some("2×3 m"));
    let ppen = ppen.expect("the description goes to the Purple Pen file");
    assert!(ppen.contains("2×3 m"), "{ppen}");
}

#[test]
fn sync_takes_start_description_changed_in_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| start(e).d = Some("1.10".to_owned()), false);
    let (mut project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(start(&mut project).d.as_deref(), Some("1.10"));
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn sync_reports_a_conflict_when_both_changed_a_start_column() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| start(e).d = Some("1.10".to_owned()), false);
    let mut ours = s.project.clone();
    start(&mut ours).d = Some("1.11".to_owned());
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
    assert!(
        report.conflicts[0].key.ends_with("/column/d"),
        "{}",
        report.conflicts[0].key
    );
    let (mut project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    assert_eq!(start(&mut project).d.as_deref(), Some("1.10"));
}

// ---- circle gaps and leg gaps ----

fn cgap(start: f64, end: f64) -> CircleGap {
    CircleGap { start, end }
}

fn lgap(from: f64, to: f64) -> LegGap {
    LegGap { from, to }
}

fn controls_of<'a>(e: &'a mut Event, course: &str) -> &'a mut Vec<CourseControl> {
    let c = e.courses.iter_mut().find(|c| c.name == course).unwrap();
    match &mut c.kind {
        CourseKind::Individual { controls } => controls,
        _ => panic!("not individual"),
    }
}

/// The Lübeck project with a second course B over 32 and 35, exported as the common base.
fn setup_two_courses() -> Setup {
    let mut s = setup();
    let mut project = s.project.clone();
    let mut b = project.courses[0].clone();
    b.name = "B".to_owned();
    b.ppen_id = None;
    b.start_bends.clear();
    b.classes.clear();
    b.kind = CourseKind::Individual {
        controls: ["32", "35"]
            .iter()
            .map(|c| CourseControl {
                exchange: false,
                flip: false,
                circle_gaps: Vec::new(),
                leg_gaps: Vec::new(),
                code: ControlCode((*c).to_owned()),
                number: None,
                bends: Vec::new(),
                taped: false,
                flag_part: None,
                sheet_after: None,
                sheet_before: None,
            })
            .collect(),
    };
    project.courses.push(b);
    let exported = export_ppen_as(
        &project,
        &s.map,
        s.kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    store_ids(&mut project, &exported.ids);
    s.project = project;
    s.base = exported.text;
    s
}

#[test]
fn sync_takes_circle_gap_changed_in_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| controls_of(e, "A")[1].circle_gaps = vec![cgap(10.0, 40.0)],
        false,
    );
    let (mut project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(
        controls_of(&mut project, "A")[1].circle_gaps,
        [cgap(10.0, 40.0)]
    );
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn sync_keeps_circle_gap_changed_here() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, false);
    let mut ours = s.project.clone();
    controls_of(&mut ours, "A")[1].circle_gaps = vec![cgap(10.0, 40.0)];
    let (mut project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    assert_eq!(
        controls_of(&mut project, "A")[1].circle_gaps,
        [cgap(10.0, 40.0)]
    );
    assert!(ppen.is_some(), "the gap goes to the Purple Pen file");
}

#[test]
fn sync_reports_a_conflict_when_both_changed_a_circle_gap() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| controls_of(e, "A")[1].circle_gaps = vec![cgap(10.0, 40.0)],
        false,
    );
    let mut ours = s.project.clone();
    controls_of(&mut ours, "A")[1].circle_gaps = vec![cgap(100.0, 120.0)];
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
    assert_eq!(report.conflicts[0].key, "course/A/circle-gaps/32");
    assert_ne!(report.conflicts[0].ours, report.conflicts[0].theirs);
    let (mut project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    assert_eq!(
        controls_of(&mut project, "A")[1].circle_gaps,
        [cgap(10.0, 40.0)]
    );
    let (mut project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Ours)]));
    assert_eq!(
        controls_of(&mut project, "A")[1].circle_gaps,
        [cgap(100.0, 120.0)]
    );
}

#[test]
fn sync_circle_gap_change_in_purple_pen_reaches_every_course_at_that_scale() {
    let s = setup_two_courses();
    // Purple Pen shares the gaps of control 32 between the courses that visit it.
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            controls_of(e, "A")[1].circle_gaps = vec![cgap(10.0, 40.0)];
            controls_of(e, "B")[0].circle_gaps = vec![cgap(10.0, 40.0)];
        },
        false,
    );
    let (mut project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert!(report.conflicts.is_empty());
    assert_eq!(
        controls_of(&mut project, "A")[1].circle_gaps,
        [cgap(10.0, 40.0)]
    );
    assert_eq!(
        controls_of(&mut project, "B")[0].circle_gaps,
        [cgap(10.0, 40.0)]
    );
}

#[test]
fn sync_takes_leg_gap_changed_in_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| controls_of(e, "A")[1].leg_gaps = vec![lgap(0.5, 1.5)],
        false,
    );
    let (mut project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(controls_of(&mut project, "A")[1].leg_gaps, [lgap(0.5, 1.5)]);
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn sync_leg_gap_and_bends_change_on_different_sides_do_not_conflict() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| controls_of(e, "A")[1].leg_gaps = vec![lgap(0.5, 1.5)],
        false,
    );
    let mut ours = s.project.clone();
    let at = ours
        .controls
        .iter()
        .find(|c| c.code.0 == "32")
        .unwrap()
        .map_mm
        .clone();
    controls_of(&mut ours, "A")[1].bends = vec![MapPoint {
        x: at.x + 3.0,
        y: at.y + 3.0,
    }];
    let (mut project, ppen, _, report) = ready(s.run(&ours, &theirs, &[]));
    assert!(report.conflicts.is_empty(), "{:?}", report.conflicts);
    let cc = &controls_of(&mut project, "A")[1];
    assert_eq!(cc.leg_gaps, [lgap(0.5, 1.5)]);
    assert_eq!(cc.bends.len(), 1);
    assert!(ppen.is_some());
}

#[test]
fn sync_keeps_leg_gap_changed_here() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, false);
    let mut ours = s.project.clone();
    controls_of(&mut ours, "A")[1].leg_gaps = vec![lgap(0.5, 1.5)];
    let (mut project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    assert_eq!(controls_of(&mut project, "A")[1].leg_gaps, [lgap(0.5, 1.5)]);
    assert!(ppen.is_some());
}

#[test]
fn sync_finish_gap_changed_in_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| e.courses[0].finish_circle_gaps = vec![cgap(350.0, 370.0)],
        false,
    );
    let (project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(project.courses[0].finish_circle_gaps, [cgap(350.0, 370.0)]);
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn sync_refuses_a_project_whose_visits_of_a_control_disagree_on_circle_gaps() {
    // Sync exports the project first, so visits that disagree stop it with the writer's error, and a merge
    // that works per visit cannot make them diverge: Purple Pen's file holds one list per control.
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, false);
    let mut ours = s.project.clone();
    let second = controls_of(&mut ours, "A")[1].clone();
    controls_of(&mut ours, "A")[1].circle_gaps = vec![cgap(10.0, 40.0)];
    controls_of(&mut ours, "A").push(second);
    let got = s.run(&ours, &theirs, &[]);
    assert!(
        matches!(
            got,
            Err(SyncError::Export(PpenExportError::Write(
                freemapper_course::PpenWriteError::SharedCircleGaps { .. }
            )))
        ),
        "{got:?}"
    );
}

// ---- boundary, line, white-out and text (S3a) ----

use freemapper_courseplan::ppen_import::import_ppen_as;
use freemapper_courseplan_model::SpecialObject;

const TEXT_ELEMENT: &str = "  <special-object id=\"90\" kind=\"text\">\r\n    <text>Hello</text>\r\n    <font name=\"Arial\" bold=\"false\" italic=\"false\" height=\"4.5\" />\r\n    <appearance color=\"purple\" />\r\n    <location x=\"60\" y=\"-40\" />\r\n    <location x=\"85\" y=\"-48\" />\r\n    <courses all=\"true\" />\r\n  </special-object>\r\n";

fn p(x: f64, y: f64) -> MapPoint {
    MapPoint { x, y }
}

/// The Lübeck project with a boundary, a line and a white-out, and a text that only the file holds (the
/// writer cannot write a text), all linked.
fn specials_setup() -> Setup {
    specials_setup_ordered(false)
}

/// [`specials_setup`], with the boundary in front of the start when `boundary_first`.
fn specials_setup_ordered(boundary_first: bool) -> Setup {
    let mut s = setup();
    s.project.specials.extend([
        SpecialObject::Boundary {
            id: "BOUNDARY1".to_owned(),
            ppen_id: None,
            points: vec![p(-60.0, -10.0), p(-40.0, -12.0), p(-30.0, -5.0)],
            courses: vec![],
        },
        SpecialObject::Line {
            id: "LINE1".to_owned(),
            ppen_id: None,
            points: vec![p(-70.0, 20.0), p(-50.0, 25.0)],
            appearance: None,
            courses: vec![],
        },
        SpecialObject::WhiteOut {
            id: "WHITEOUT1".to_owned(),
            ppen_id: None,
            polygon: vec![p(-30.0, 30.0), p(-20.0, 30.0), p(-20.0, 40.0)],
            courses: vec![],
        },
    ]);
    if boundary_first {
        let at = s
            .project
            .specials
            .iter()
            .position(|x| x.id() == "BOUNDARY1")
            .unwrap();
        let boundary = s.project.specials.remove(at);
        s.project.specials.insert(0, boundary);
    }
    let exported = export_ppen_as(
        &s.project,
        &s.map,
        s.kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    store_ids(&mut s.project, &exported.ids);
    let end = exported.text.rfind("</course-scribe-event>").unwrap();
    s.base = format!(
        "{}{TEXT_ELEMENT}{}",
        &exported.text[..end],
        &exported.text[end..]
    );
    let import = import_ppen_as(s.base.as_bytes(), &s.map, s.kind).unwrap();
    let text = import
        .specials
        .iter()
        .find(|x| matches!(x, SpecialObject::Text { .. }))
        .expect("the text of the file")
        .clone();
    s.project.specials.push(text);
    s
}

fn special<'a>(e: &'a mut Event, id: &str) -> &'a mut SpecialObject {
    e.specials.iter_mut().find(|s| s.id() == id).unwrap()
}

fn special_ref<'a>(e: &'a Event, id: &str) -> Option<&'a SpecialObject> {
    e.specials.iter().find(|s| s.id() == id)
}

fn shift(s: &mut SpecialObject, dx: f64) {
    for pt in s.points_mut() {
        pt.x += dx;
    }
}

#[test]
fn the_specials_setup_is_in_sync() {
    let s = specials_setup();
    let (project, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert!(report.conflicts.is_empty());
    assert_eq!(project.specials.len(), s.project.specials.len());
}

#[test]
fn sync_takes_a_boundary_moved_in_purple_pen() {
    let s = specials_setup();
    let theirs = purple_pen_saves(&s.base, |e| shift(special(e, "BOUNDARY1"), 2.0), false);
    let (project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let mut want = s.project.clone();
    shift(special(&mut want, "BOUNDARY1"), 2.0);
    assert_eq!(
        special_ref(&project, "BOUNDARY1").unwrap().points(),
        special_ref(&want, "BOUNDARY1").unwrap().points()
    );
    assert!(ppen.is_none());
    assert!(report.changes.iter().any(|c| c.key == "special/BOUNDARY1"));
}

#[test]
fn sync_keeps_a_boundary_moved_here() {
    let s = specials_setup();
    let mut ours = s.project.clone();
    shift(special(&mut ours, "BOUNDARY1"), 3.0);
    let (project, ppen, _, _) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(
        special_ref(&project, "BOUNDARY1").unwrap().points(),
        special_ref(&ours, "BOUNDARY1").unwrap().points()
    );
    let ppen = ppen.expect("the move goes to the Purple Pen file");
    let back = import_ppen_as(ppen.as_bytes(), &s.map, s.kind).unwrap();
    let got = back
        .specials
        .iter()
        .find(|x| x.id() == "BOUNDARY1")
        .unwrap();
    for (a, b) in got
        .points()
        .iter()
        .zip(special_ref(&ours, "BOUNDARY1").unwrap().points())
    {
        assert!(
            (a.x - b.x).abs() < 2e-3 && (a.y - b.y).abs() < 2e-3,
            "{a:?} {b:?}"
        );
    }
}

#[test]
fn sync_reports_a_conflict_when_both_moved_a_line() {
    let s = specials_setup();
    let theirs = purple_pen_saves(&s.base, |e| shift(special(e, "LINE1"), 1.0), false);
    let mut ours = s.project.clone();
    shift(special(&mut ours, "LINE1"), 2.0);
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
    assert_eq!(report.conflicts[0].key, "special/LINE1");
    let (project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    let mut want = s.project.clone();
    shift(special(&mut want, "LINE1"), 1.0);
    assert_eq!(
        special_ref(&project, "LINE1").unwrap().points(),
        special_ref(&want, "LINE1").unwrap().points()
    );
}

#[test]
fn sync_adds_a_white_out_drawn_in_purple_pen() {
    let s = specials_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.specials.push(SpecialObject::WhiteOut {
                id: "NEW".to_owned(),
                ppen_id: None,
                polygon: vec![p(-80.0, 40.0), p(-70.0, 40.0), p(-70.0, 50.0)],
                courses: vec![],
            });
        },
        false,
    );
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let whites: Vec<&SpecialObject> = project
        .specials
        .iter()
        .filter(|x| matches!(x, SpecialObject::WhiteOut { .. }))
        .collect();
    assert_eq!(whites.len(), 2, "{whites:?}");
    assert!(
        whites
            .iter()
            .any(|w| w.points().len() == 3 && w.points()[0].x == -80.0)
    );
}

#[test]
fn a_white_out_drawn_in_purple_pen_for_one_course_keeps_that_course() {
    // A white-out bound to a course whose name the merge cannot find is dropped, so the course must be found.
    let s = specials_setup();
    let last = s.project.courses.last().unwrap().name.clone();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.specials.push(SpecialObject::WhiteOut {
                id: "NEW".to_owned(),
                ppen_id: None,
                polygon: vec![p(-80.0, 40.0), p(-70.0, 40.0), p(-70.0, 50.0)],
                courses: vec![last.clone()],
            });
        },
        false,
    );
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let new = project
        .specials
        .iter()
        .find(|w| matches!(w, SpecialObject::WhiteOut { .. }) && w.points()[0].x == -80.0)
        .expect("the new white-out");
    assert_eq!(new.courses(), [last]);
}

#[test]
fn a_white_out_drawn_in_purple_pen_for_one_course_leaves_the_other_lists_alone() {
    // With a special object in front of the start, a lookup that misses the new white-out would give its
    // course list to that object; the list must reach the white-out only.
    let s = specials_setup_ordered(true);
    let course = s.project.courses[0].name.clone();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.specials.push(SpecialObject::WhiteOut {
                id: "NEW".to_owned(),
                ppen_id: None,
                polygon: vec![p(-80.0, 40.0), p(-70.0, 40.0), p(-70.0, 50.0)],
                courses: vec![course.clone()],
            });
        },
        false,
    );
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let new = project
        .specials
        .iter()
        .find(|w| matches!(w, SpecialObject::WhiteOut { .. }) && w.points()[0].x == -80.0)
        .expect("the new white-out");
    assert_eq!(new.courses(), [course]);
    for old in &s.project.specials {
        let now = special_ref(&project, old.id()).expect("kept");
        assert_eq!(now.courses(), old.courses(), "{}", old.id());
    }
}

#[test]
fn sync_removes_a_line_deleted_in_purple_pen() {
    let s = specials_setup();
    let theirs = purple_pen_saves(&s.base, |e| e.specials.retain(|x| x.id() != "LINE1"), false);
    assert!(!theirs.contains("kind=\"line\""), "{theirs}");
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    assert!(special_ref(&project, "LINE1").is_none());
    assert!(special_ref(&project, "BOUNDARY1").is_some());
}

fn text_of(e: &Event) -> (String, f64) {
    match special_ref(e, "TEXT1").expect("the text") {
        SpecialObject::Text { text, size_mm, .. } => (text.clone(), *size_mm),
        other => panic!("{other:?}"),
    }
}

#[test]
fn sync_takes_text_changed_in_purple_pen() {
    let s = specials_setup();
    let theirs = s
        .base
        .replace("<text>Hello</text>", "<text>Hi there</text>");
    assert_ne!(theirs, s.base);
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(text_of(&project).0, "Hi there");
    assert!(
        report.changes.iter().any(|c| c.key == "special/TEXT1/text"),
        "{:?}",
        report.changes
    );
}

#[test]
fn sync_text_changed_here_arrives_in_the_file() {
    let s = specials_setup();
    let mut ours = s.project.clone();
    let SpecialObject::Text { text, .. } = special(&mut ours, "TEXT1") else {
        panic!("not a text");
    };
    *text = "Changed here".to_owned();
    let (project, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(text_of(&project).0, "Changed here");
    let ppen = ppen.expect("the text goes to the Purple Pen file");
    assert!(ppen.contains("<text>Changed here</text>"), "{ppen}");
    assert!(!ppen.contains("Hello"));
    assert!(
        report.notes.iter().all(|n| !matches!(
            n,
            SyncNote::NotWritten(
                freemapper_courseplan::ppen_export::ExportNote::SpecialSkipped { .. }
            )
        )),
        "{:?}",
        report.notes
    );
}

#[test]
fn sync_same_text_changed_on_both_sides_is_a_conflict_on_special_id_text() {
    let s = specials_setup();
    let mut ours = s.project.clone();
    let SpecialObject::Text { text, .. } = special(&mut ours, "TEXT1") else {
        panic!("not a text");
    };
    *text = "Changed here".to_owned();
    let theirs = s
        .base
        .replace("<text>Hello</text>", "<text>Changed there</text>");
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    let keys: Vec<&str> = report.conflicts.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["special/TEXT1/text"], "{:?}", report.conflicts);
}

#[test]
fn sync_moved_start_is_a_shape_change() {
    let s = setup();
    let start_of = |e: &Event| match e.specials.iter().find(|x| x.id() == "S1") {
        Some(SpecialObject::Start { map_mm, .. }) => map_mm.clone(),
        other => panic!("{other:?}"),
    };
    // Here only.
    let mut ours = s.project.clone();
    if let SpecialObject::Start { map_mm, .. } = special(&mut ours, "S1") {
        map_mm.x += 2.0;
    }
    let (project, ppen, _, _) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(start_of(&project), start_of(&ours));
    assert!(ppen.is_some());
    // Purple Pen only.
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            if let SpecialObject::Start { map_mm, .. } = special(e, "STA1") {
                map_mm.x += 2.0;
            }
        },
        false,
    );
    let (project, ppen, _, _) = ready(s.run(&s.project, &theirs, &[]));
    assert!((start_of(&project).x - start_of(&s.project).x - 2.0).abs() < 2e-3);
    assert!(ppen.is_none());
}

#[test]
fn sync_takes_a_special_moved_in_purple_pen_after_a_local_rotation_elsewhere() {
    use freemapper_courseplan::edit::rotate_special;
    let s = specials_setup();
    let theirs = purple_pen_saves(&s.base, |e| shift(special(e, "LINE1"), 1.5), false);
    let mut ours = s.project.clone();
    rotate_special(&mut ours, None, "WHITEOUT1", 90.0, None).unwrap();
    let (project, ppen, _, report) = ready(s.run(&ours, &theirs, &[]));
    assert!(report.conflicts.is_empty());
    let mut want = s.project.clone();
    shift(special(&mut want, "LINE1"), 1.5);
    assert_eq!(
        special_ref(&project, "LINE1").unwrap().points(),
        special_ref(&want, "LINE1").unwrap().points()
    );
    assert_eq!(
        special_ref(&project, "WHITEOUT1").unwrap().points(),
        special_ref(&ours, "WHITEOUT1").unwrap().points()
    );
    // the rotation goes to the Purple Pen file, which keeps the moved line
    let ppen = ppen.expect("the rotation goes to the Purple Pen file");
    let back = import_ppen_as(ppen.as_bytes(), &s.map, s.kind).unwrap();
    let line = back.specials.iter().find(|x| x.id() == "LINE1").unwrap();
    for (a, b) in line
        .points()
        .iter()
        .zip(special_ref(&want, "LINE1").unwrap().points())
    {
        assert!((a.x - b.x).abs() < 2e-3 && (a.y - b.y).abs() < 2e-3);
    }
}
// ---- course data and leg flagging ----

/// The Lübeck project changed by `edit`, exported as the common base.
fn setup_with(edit: impl FnOnce(&mut Event)) -> Setup {
    let mut s = setup();
    let mut project = s.project.clone();
    edit(&mut project);
    for c in &mut project.controls {
        c.ppen_id = None;
    }
    for c in &mut project.courses {
        c.ppen_id = None;
    }
    let exported = export_ppen_as(
        &project,
        &s.map,
        s.kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    store_ids(&mut project, &exported.ids);
    s.project = project;
    s.base = exported.text;
    s
}

fn course_a(e: &mut Event) -> &mut Course {
    e.courses.iter_mut().find(|c| c.name == "A").unwrap()
}

/// A bend `d` mm beside the control `code`.
fn beside(e: &Event, code: &str, d: f64) -> MapPoint {
    let at = &e.controls.iter().find(|c| c.code.0 == code).unwrap().map_mm;
    MapPoint {
        x: at.x + d,
        y: at.y + d,
    }
}

fn part(kind: FlagKind, bend: u16) -> Option<FlagPart> {
    Some(FlagPart { kind, bend })
}

/// Course A with two bends on the leg from the start and two on the leg from its second control, each
/// with a part flagged.
fn flagged_setup() -> Setup {
    setup_with(|e| {
        let start = vec![beside(e, "31", 3.0), beside(e, "31", 6.0)];
        let second = vec![beside(e, "32", 3.0), beside(e, "32", 6.0)];
        let a = course_a(e);
        a.start_bends = start;
        a.start_flag_part = part(FlagKind::Beginning, 1);
        let cc = &mut controls_of(e, "A")[1];
        cc.bends = second;
        cc.flag_part = part(FlagKind::End, 0);
    })
}

fn code_of(e: &mut Event, k: usize) -> String {
    controls_of(e, "A")[k].code.0.clone()
}

#[test]
fn sync_takes_first_number_changed_in_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| course_a(e).first_control_number = 5, false);
    let (mut project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(course_a(&mut project).first_control_number, 5);
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn sync_keeps_load_changed_here() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, false);
    let mut ours = s.project.clone();
    course_a(&mut ours).load = Some(40);
    let (mut project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    assert_eq!(course_a(&mut project).load, Some(40));
    assert!(ppen.unwrap().contains(r#"load="40""#));
}

#[test]
fn sync_reports_a_conflict_when_both_changed_the_length_override() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| course_a(e).length_override_m = Some(4200.0),
        false,
    );
    let mut ours = s.project.clone();
    course_a(&mut ours).length_override_m = Some(4100.5);
    let report = match s.run(&ours, &theirs, &[]).unwrap() {
        SyncPlan::Conflicts(report) => report,
        SyncPlan::Ready { .. } => panic!("no conflict"),
    };
    assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
    let c = &report.conflicts[0];
    assert_eq!(c.key, "course/A/length_override");
    assert_eq!(
        (c.base.as_str(), c.ours.as_str(), c.theirs.as_str()),
        ("none", "4100.5 m", "4200 m")
    );
    for (side, want) in [(Side::Theirs, 4200.0), (Side::Ours, 4100.5)] {
        let (mut project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(side)]));
        assert_eq!(course_a(&mut project).length_override_m, Some(want));
    }
}

#[test]
fn sync_takes_hide_flag_set_in_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| course_a(e).hide_from_reports = true, false);
    let (mut project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert!(course_a(&mut project).hide_from_reports);
    assert!(report.conflicts.is_empty());
}

#[test]
fn sync_takes_secondary_title_removed_in_purple_pen() {
    let s = setup_with(|e| course_a(e).secondary_title = Some("Women|Long".to_owned()));
    let theirs = purple_pen_saves(&s.base, |e| course_a(e).secondary_title = None, false);
    assert!(!theirs.contains("secondary-title"), "{theirs}");
    let (mut project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(course_a(&mut project).secondary_title, None);
    assert!(report.conflicts.is_empty());
}

#[test]
fn sync_takes_flag_part_added_in_purple_pen() {
    let s = setup_with(|e| {
        let bends = vec![beside(e, "32", 3.0)];
        controls_of(e, "A")[1].bends = bends;
    });
    let theirs = purple_pen_saves(
        &s.base,
        |e| controls_of(e, "A")[1].flag_part = part(FlagKind::Middle, 0),
        false,
    );
    let (mut project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(
        controls_of(&mut project, "A")[1].flag_part,
        part(FlagKind::Middle, 0)
    );
    assert!(report.conflicts.is_empty());
    assert!(ppen.is_none());
}

#[test]
fn sync_keeps_flag_part_changed_here() {
    let s = flagged_setup();
    let theirs = purple_pen_saves(&s.base, |_| {}, false);
    let mut ours = s.project.clone();
    controls_of(&mut ours, "A")[1].flag_part = part(FlagKind::Beginning, 1);
    let (mut project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    assert_eq!(
        controls_of(&mut project, "A")[1].flag_part,
        part(FlagKind::Beginning, 1)
    );
    assert!(ppen.unwrap().contains("beginning-part"));
}

#[test]
fn sync_reports_a_conflict_when_both_changed_the_flagging_of_a_leg() {
    let s = flagged_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| controls_of(e, "A")[1].flag_part = part(FlagKind::Middle, 1),
        false,
    );
    let mut ours = s.project.clone();
    controls_of(&mut ours, "A")[1].flag_part = part(FlagKind::Beginning, 1);
    let report = match s.run(&ours, &theirs, &[]).unwrap() {
        SyncPlan::Conflicts(report) => report,
        SyncPlan::Ready { .. } => panic!("no conflict"),
    };
    assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
    let c = &report.conflicts[0];
    assert!(c.key.starts_with("leg/32-"), "{}", c.key);
    assert!(c.base.ends_with(", flagged end at bend 1"), "{}", c.base);
    assert!(
        c.ours.ends_with(", flagged beginning at bend 2"),
        "{}",
        c.ours
    );
    assert!(
        c.theirs.ends_with(", flagged middle at bend 2"),
        "{}",
        c.theirs
    );
    let (mut project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    assert_eq!(
        controls_of(&mut project, "A")[1].flag_part,
        part(FlagKind::Middle, 1)
    );
}

#[test]
fn sync_of_unchanged_course_data_is_a_no_op() {
    let mut s = flagged_setup();
    let a = course_a(&mut s.project);
    a.secondary_title = Some("Women".to_owned());
    a.length_override_m = Some(4100.5);
    a.load = Some(12);
    a.hide_from_reports = true;
    a.first_control_number = 7;
    let s = setup_with(|e| *e = s.project.clone());
    let (project, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert_eq!(project.courses, s.project.courses);
}

#[test]
fn sync_drops_the_start_flag_part_with_the_start_bends_when_the_first_control_changes() {
    let mut s = flagged_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            let a = course_a(e);
            a.start_bends.clear();
            a.start_flag_part = None;
            controls_of(e, "A").remove(0);
        },
        false,
    );
    let second = code_of(&mut s.project, 1);
    let (mut project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(code_of(&mut project, 0), second);
    let a = course_a(&mut project);
    assert!(a.start_bends.is_empty());
    assert_eq!(a.start_flag_part, None);
}

#[test]
fn sync_takes_a_leg_taped_in_purple_pen_without_the_old_part() {
    let s = flagged_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            let a = course_a(e);
            a.start_taped = true;
            a.start_flag_part = None;
            let cc = &mut controls_of(e, "A")[1];
            cc.taped = true;
            cc.flag_part = None;
        },
        false,
    );
    let (mut project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let a = course_a(&mut project);
    assert_eq!((a.start_taped, a.start_flag_part), (true, None));
    let cc = &controls_of(&mut project, "A")[1];
    assert_eq!((cc.taped, cc.flag_part), (true, None));
}

#[test]
fn sync_takes_bends_removed_in_purple_pen_with_their_part() {
    let s = flagged_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            let cc = &mut controls_of(e, "A")[1];
            cc.bends.clear();
            cc.flag_part = None;
        },
        false,
    );
    let (mut project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let cc = &controls_of(&mut project, "A")[1];
    assert!(cc.bends.is_empty());
    assert_eq!(cc.flag_part, None);
}

#[test]
fn sync_keeps_the_flag_part_of_an_unchanged_leg_when_purple_pen_changes_the_stops() {
    let s = flagged_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            let controls = controls_of(e, "A");
            let last = controls.len() - 1;
            controls.remove(last);
        },
        false,
    );
    let (mut project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let before = course_a(&mut s.project.clone()).start_flag_part;
    assert_eq!(course_a(&mut project).start_flag_part, before);
    assert_eq!(
        controls_of(&mut project, "A")[1].flag_part,
        part(FlagKind::End, 0)
    );
}

/// The course data fixture with fine coordinates, imported as the project, and linked to it.
fn fine_setup() -> Setup {
    let base = common::course_data_with_decimals();
    let map = common::frame_map(&base);
    let kind = freemapper_courseplan::map::map_kind(&map);
    let import = freemapper_courseplan::ppen_import::import_ppen_as(&base, &map, kind).unwrap();
    let project = common::valid_event(&import);
    Setup {
        map,
        kind,
        project,
        base: String::from_utf8(base).unwrap(),
    }
}

fn course_named<'a>(e: &'a mut Event, name: &str) -> &'a mut Course {
    e.courses.iter_mut().find(|c| c.name == name).unwrap()
}

#[test]
fn sync_keeps_a_flag_part_changed_here_on_a_leg_with_fine_coordinates() {
    let s = fine_setup();
    let mut ours = s.project.clone();
    course_named(&mut ours, "Short").start_flag_part = part(FlagKind::End, 0);
    let long = course_named(&mut ours, "Long");
    long.start_flag_part = part(FlagKind::End, 0);
    controls_of(&mut ours, "Long")[0].flag_part = part(FlagKind::Beginning, 1);
    let (mut project, ppen, _, _) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(
        course_named(&mut project, "Long").start_flag_part,
        part(FlagKind::End, 0)
    );
    assert_eq!(
        controls_of(&mut project, "Long")[0].flag_part,
        part(FlagKind::Beginning, 1)
    );
    let ppen = ppen.expect("the change goes to the file");
    // The file itself holds the new flagging.
    let written =
        freemapper_courseplan::ppen_import::import_ppen_as(ppen.as_bytes(), &s.map, s.kind)
            .unwrap();
    let mut written = common::valid_event(&written);
    assert_eq!(
        course_named(&mut written, "Long").start_flag_part,
        part(FlagKind::End, 0)
    );
    assert_eq!(
        controls_of(&mut written, "Long")[0].flag_part,
        part(FlagKind::Beginning, 1)
    );
    // A second sync of the result finds nothing.
    let again = Setup {
        base: ppen.clone(),
        ..s
    };
    let (mut second, none, _, report) = ready(again.run(&project, &ppen, &[]));
    assert!(none.is_none(), "{:?}", report.changes);
    assert_eq!(
        controls_of(&mut second, "Long")[0].flag_part,
        part(FlagKind::Beginning, 1)
    );
}

/// The flagged project with every course value set, and the same project as a version before this
/// slice left it.
fn linked_before() -> (Setup, Event) {
    let mut s = flagged_setup();
    let mut full = s.project.clone();
    let a = course_a(&mut full);
    a.secondary_title = Some("Women".to_owned());
    a.length_override_m = Some(4100.5);
    a.load = Some(12);
    a.hide_from_reports = true;
    a.first_control_number = 7;
    s = setup_with(|e| *e = full.clone());
    let mut old = s.project.clone();
    old.sources.ppen_course_data = false;
    let a = course_a(&mut old);
    a.secondary_title = None;
    a.length_override_m = None;
    a.load = None;
    a.hide_from_reports = false;
    a.first_control_number = 1;
    a.start_flag_part = None;
    controls_of(&mut old, "A")[1].flag_part = None;
    (s, old)
}

fn adopted_notes(report: &freemapper_courseplan::sync::SyncReport) -> usize {
    report
        .notes
        .iter()
        .filter(|n| {
            matches!(
                n,
                SyncNote::Adoption(ExportNote::CourseDataAdopted { course, .. }) if course == "A"
            )
        })
        .count()
}

#[test]
fn sync_adopts_the_course_data_for_a_project_linked_before() {
    let (s, old) = linked_before();
    let (mut project, ppen, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(ppen.is_none(), "the file stays as it is");
    assert_eq!(course_a(&mut project).load, Some(12));
    assert_eq!(
        course_a(&mut project).start_flag_part,
        part(FlagKind::Beginning, 1)
    );
    assert!(project.sources.ppen_course_data);
    assert_eq!(adopted_notes(&report), 6, "{:?}", report.notes);

    // From now on a removal is the user's.
    course_a(&mut project).load = None;
    let (mut after, ppen, _, report) = ready(s.run(&project, &s.base, &[]));
    assert_eq!(course_a(&mut after).load, None);
    assert!(!ppen.unwrap().contains("load="));
    assert_eq!(adopted_notes(&report), 0);
}

#[test]
fn sync_without_a_base_adopts_the_course_data_from_the_linked_file() {
    let (s, old) = linked_before();
    let plan = sync_ppen(SyncInput {
        project: &old,
        base: None,
        theirs: s.base.as_bytes(),
        map: &s.map,
        kind: s.kind,
        take: &[],
        base_note: None,
    });
    let (mut project, ppen, _, report) = ready(plan);
    assert!(ppen.is_none());
    assert_eq!(course_a(&mut project).first_control_number, 7);
    assert_eq!(adopted_notes(&report), 6, "{:?}", report.notes);
}

#[test]
fn sync_of_a_file_without_course_data_writes_no_marker() {
    let s = setup();
    let (project, _, _, _) = ready(s.run(&s.project, &s.base, &[]));
    assert!(!project.sources.ppen_course_data);
}

#[test]
fn sync_reports_the_values_of_the_purple_pen_file_it_cannot_take() {
    let s = flagged_setup();
    let theirs = purple_pen_saves(&s.base, |e| course_a(e).load = Some(40), false)
        .replace(r#"load="40""#, r#"load="100001""#);
    // A flag point that is no bend of its leg.
    let key = r#"kind="end-part" x=""#;
    let (head, tail) = theirs.split_once(key).expect("a flagged leg");
    let (_, rest) = tail.split_once('"').expect("a closed value");
    let theirs = format!("{head}{key}0\"{rest}");
    let (_, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    use freemapper_courseplan::ppen_import::ImportNote;
    assert!(
        report.notes.iter().any(|n| matches!(
            n,
            SyncNote::NotTaken(ImportNote::CourseValueDropped { field: "load", .. })
        )),
        "{:?}",
        report.notes
    );
    assert!(
        report
            .notes
            .iter()
            .any(|n| matches!(n, SyncNote::NotTaken(ImportNote::FlagPartDropped { .. }))),
        "{:?}",
        report.notes
    );
}

#[test]
fn sync_takes_the_exact_length_override_of_purple_pen() {
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| course_a(e).length_override_m = Some(3200.123),
        false,
    );
    assert!(theirs.contains(r#"course-length="3200.123""#), "{theirs}");
    let (mut project, ppen, _, _) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(course_a(&mut project).length_override_m, Some(3200.123));
    assert!(ppen.is_none(), "nothing goes back to Purple Pen");
}

#[test]
fn a_secondary_title_is_never_translated() {
    use freemapper_courseplan::text::{Lang, available, sync_value};
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| course_a(e).secondary_title = Some("Damen; yes".to_owned()),
        false,
    );
    let mut ours = s.project.clone();
    course_a(&mut ours).secondary_title = Some("Herren; none; deleted".to_owned());
    let report = match s.run(&ours, &theirs, &[]).unwrap() {
        SyncPlan::Conflicts(report) => report,
        SyncPlan::Ready { .. } => panic!("no conflict"),
    };
    let c = &report.conflicts[0];
    assert_eq!(c.key, "course/A/secondary_title");
    let de: Lang = available().into_iter().find(|l| l.code() == "de").unwrap();
    for shown in [&c.ours, &c.theirs] {
        assert_eq!(&sync_value(&de, shown), shown);
    }
}

#[test]
fn sync_adopting_the_first_number_reports_no_conflict() {
    let plain = common::bytes("lincoln-park.ppen");
    let plain = String::from_utf8(plain).unwrap().replace(
        r#"<course-control id="2" control="2">"#,
        r#"<course-control id="2" control="2"><number-location x="5" y="0" />"#,
    );
    let tenth = plain.replace(
        r#"<first course-control="1" />"#,
        r#"<first course-control="1" control-number="10" />"#,
    );
    let map = common::frame_map(plain.as_bytes());
    let kind = freemapper_courseplan::map::map_kind(&map);
    let old = freemapper_courseplan::ppen_import::import_ppen_as(plain.as_bytes(), &map, kind);
    let s = Setup {
        project: common::valid_event(&old.unwrap()),
        map,
        kind,
        base: tenth,
    };
    let (project, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(report.conflicts.is_empty(), "{:?}", report.conflicts);
    assert!(ppen.is_none(), "{:?}", report.changes);
    assert_eq!(project.courses[0].first_control_number, 10);
}

#[test]
fn sync_notes_a_flag_part_that_cannot_be_adopted() {
    let (s, mut old) = linked_before();
    let bends = vec![beside(&old, "32", 4.0)];
    controls_of(&mut old, "A")[1].bends = bends;
    let (_, _, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(
        report.notes.iter().any(|n| matches!(
            n,
            SyncNote::Adoption(ExportNote::PartialFlaggingDropped { course, .. }) if course == "A"
        )),
        "{:?}",
        report.notes
    );
}

#[test]
fn sync_lets_a_new_course_take_over_the_flag_parts_of_its_legs() {
    let s = flagged_setup();
    let mut ours = s.project.clone();
    let mut new = course_a(&mut ours).clone();
    new.name = "New".to_owned();
    new.ppen_id = None;
    new.classes.clear();
    new.start_flag_part = None;
    ours.courses.push(new);
    controls_of(&mut ours, "New")
        .iter_mut()
        .for_each(|cc| cc.flag_part = None);
    let (mut project, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert!(ppen.is_some());
    assert_eq!(
        controls_of(&mut project, "New")[1].flag_part,
        part(FlagKind::End, 0)
    );
    assert!(
        report.notes.iter().any(|n| matches!(
            n,
            SyncNote::Adoption(ExportNote::CourseDataAdopted { course, .. }) if course == "New"
        )),
        "{:?}",
        report.notes
    );
}

#[test]
fn sync_adopts_the_gaps_for_a_project_linked_before_them() {
    let s = setup_with(|e| {
        let a = course_a(e);
        a.finish_circle_gaps = vec![cgap(10.0, 40.0)];
        a.start_leg_gaps = vec![lgap(0.5, 1.5)];
        let cc = &mut controls_of(e, "A")[1];
        cc.circle_gaps = vec![cgap(100.0, 130.0)];
        cc.leg_gaps = vec![lgap(0.5, 1.0)];
    });
    let mut old = s.project.clone();
    old.sources.ppen_course_data = false;
    let a = course_a(&mut old);
    a.finish_circle_gaps.clear();
    a.start_leg_gaps.clear();
    let cc = &mut controls_of(&mut old, "A")[1];
    cc.circle_gaps.clear();
    cc.leg_gaps.clear();
    let (project, ppen, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(ppen.is_none(), "{:?}", report.changes);
    assert_eq!(project.courses, s.project.courses);
    assert!(project.sources.ppen_course_data);
}

#[test]
fn sync_names_the_file_gaps_it_removes_for_an_old_project_with_a_gap_of_its_own() {
    let s = setup_with(|e| controls_of(e, "A")[1].circle_gaps = vec![cgap(100.0, 130.0)]);
    let mut old = s.project.clone();
    old.sources.ppen_course_data = false;
    controls_of(&mut old, "A")[1].circle_gaps.clear();
    controls_of(&mut old, "A")[2].circle_gaps = vec![cgap(10.0, 40.0)];
    let (_, ppen, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(ppen.is_some());
    assert!(
        report.notes.iter().any(|n| matches!(
            n,
            SyncNote::Adoption(ExportNote::CircleGapsRemoved { course, control })
                if course == "A" && control == "32"
        )),
        "{:?}",
        report.notes
    );
}

/// A file with a text of column F on control 32 and a description of the start, and the project as
/// 0.18 left it.
fn linked_before_descriptions() -> (Setup, Event) {
    let s = setup_with(|e| {
        control(e, "31").description.f_text = Some("2.0".to_owned());
        control(e, "32").description.f_text = Some("5x5|3".to_owned());
        let start = e.specials.iter_mut().find(|s| s.id() == "S1").unwrap();
        start.description_mut().unwrap().d = Some("1.10".to_owned());
    });
    let mut old = s.project.clone();
    old.sources.ppen_course_data = false;
    old.controls
        .iter_mut()
        .for_each(|c| c.description.f_text = None);
    for special in &mut old.specials {
        if let Some(d) = special.description_mut() {
            *d = Default::default();
        }
    }
    (s, old)
}

#[test]
fn sync_adopts_the_descriptions_for_a_project_linked_before_them() {
    let (s, old) = linked_before_descriptions();
    for base in [Some(s.base.as_bytes()), None] {
        let plan = sync_ppen(SyncInput {
            project: &old,
            base,
            theirs: s.base.as_bytes(),
            map: &s.map,
            kind: s.kind,
            take: &[],
            base_note: None,
        });
        let (project, ppen, _, report) = ready(plan);
        assert!(ppen.is_none(), "{:?}", report.changes);
        assert_eq!(project.controls, s.project.controls);
        assert_eq!(project.specials, s.project.specials);
        assert!(project.sources.ppen_course_data);
        let adopted = report
            .notes
            .iter()
            .filter(|n| matches!(n, SyncNote::Adoption(ExportNote::DescriptionAdopted { .. })));
        assert_eq!(adopted.count(), 3, "{:?}", report.notes);
    }
}

#[test]
fn sync_names_the_file_descriptions_it_removes_for_an_old_project_with_one_of_its_own() {
    let (s, mut old) = linked_before_descriptions();
    control(&mut old, "31").description.f_text = Some("1x1".to_owned());
    let removed = |report: &freemapper_courseplan::sync::SyncReport| {
        report
            .notes
            .iter()
            .filter(|n| matches!(n, SyncNote::Adoption(ExportNote::DescriptionRemoved { .. })))
            .count()
    };
    let (_, ppen, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(!ppen.unwrap().contains("5x5|3"));
    assert_eq!(removed(&report), 2, "{:?}", report.notes);
}

/// The Lübeck project with every kind of S3b (the five kinds, a styled text, a double line), all linked, and
/// the file written from it.
fn s3b_setup() -> Setup {
    let mut s = setup();
    s.project.specials.extend([
        SpecialObject::RegistrationMark {
            id: "REGMARK1".to_owned(),
            ppen_id: None,
            map_mm: p(-60.0, -30.0),
            courses: vec![],
        },
        SpecialObject::OptionalCrossing {
            id: "OPTCROSS1".to_owned(),
            ppen_id: None,
            map_mm: p(-50.0, -30.0),
            orientation_deg: 30.0,
            stretch: Some(1.5),
            courses: vec![],
        },
        SpecialObject::TemporaryConstruction {
            id: "TEMPCON1".to_owned(),
            ppen_id: None,
            polygon: vec![p(-40.0, -30.0), p(-30.0, -30.0), p(-30.0, -20.0)],
            courses: vec![],
        },
        SpecialObject::Image {
            id: "IMAGE1".to_owned(),
            ppen_id: None,
            from: p(-80.0, 40.0),
            to: p(-60.0, 60.0),
            format: "png".to_owned(),
            data_base64: "iVBORw0KGgo=".to_owned(),
            courses: vec![],
        },
        SpecialObject::Descriptions {
            id: "DESCRIPTIONS1".to_owned(),
            ppen_id: None,
            from: p(-20.0, -50.0),
            to: p(-10.0, -50.0),
            columns: Some(2),
            courses: vec![],
        },
        SpecialObject::Line {
            id: "LINE1".to_owned(),
            ppen_id: None,
            points: vec![p(-70.0, 20.0), p(-50.0, 25.0)],
            appearance: Some(LineAppearance {
                kind: LineKind::Double,
                color: SpecialColor::Black,
                width_mm: 0.6,
                gap_mm: Some(0.4),
                dash_mm: None,
            }),
            courses: vec![],
        },
        SpecialObject::Text {
            id: "TEXT1".to_owned(),
            ppen_id: None,
            map_mm: p(-70.0, -60.0),
            text: "Hello".to_owned(),
            size_mm: 4.5,
            style: TextStyle {
                font: Some("Verdana".to_owned()),
                bold: true,
                italic: true,
                box_width_mm: Some(40.0),
                box_height_mm: Some(6.0),
                color: Some(SpecialColor::Cmyk([0.1, 0.2, 0.3, 0.4])),
                ..TextStyle::default()
            },
            courses: vec![],
        },
    ]);
    let exported = export_ppen_as(
        &s.project,
        &s.map,
        s.kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    store_ids(&mut s.project, &exported.ids);
    s.base = exported.text;
    s
}

fn text_style_of(e: &Event) -> TextStyle {
    match special_ref(e, "TEXT1").expect("the text") {
        SpecialObject::Text { style, .. } => style.clone(),
        other => panic!("{other:?}"),
    }
}

fn changed_keys(report: &freemapper_courseplan::sync::SyncReport) -> Vec<&str> {
    report.changes.iter().map(|c| c.key.as_str()).collect()
}

#[test]
fn sync_no_change_is_a_noop_with_the_s3b_kinds() {
    let s = s3b_setup();
    let (project, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    let mut expected = s.project.clone();
    expected.sync = project.sync.clone();
    assert_eq!(project, expected);
}

#[test]
fn sync_text_style_changed_in_purple_pen_arrives() {
    let s = s3b_setup();
    let theirs = s.base.replace(
        "<font name=\"Verdana\" bold=\"true\"",
        "<font name=\"Verdana\" bold=\"false\"",
    );
    assert_ne!(theirs, s.base);
    let (project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert!(!text_style_of(&project).bold);
    assert!(text_style_of(&project).italic);
    assert_eq!(changed_keys(&report), ["special/TEXT1/style"]);
    assert!(ppen.is_none_or(|p| p.contains("bold=\"false\"")));
}

#[test]
fn sync_text_style_changed_here_arrives_in_the_file() {
    let s = s3b_setup();
    let mut ours = s.project.clone();
    let SpecialObject::Text { style, .. } = special(&mut ours, "TEXT1") else {
        panic!("not a text");
    };
    style.color = Some(SpecialColor::Black);
    let (project, ppen, _, _) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(text_style_of(&project).color, Some(SpecialColor::Black));
    let ppen = ppen.expect("the colour goes to the file");
    assert!(ppen.contains("<appearance color=\"black\" />"), "{ppen}");
}

#[test]
fn sync_text_style_changed_on_both_sides_is_a_conflict_on_special_id_style() {
    let s = s3b_setup();
    let mut ours = s.project.clone();
    let SpecialObject::Text { style, .. } = special(&mut ours, "TEXT1") else {
        panic!("not a text");
    };
    style.italic = false;
    let theirs = s.base.replace("bold=\"true\"", "bold=\"false\"");
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    let keys: Vec<&str> = report.conflicts.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["special/TEXT1/style"], "{:?}", report.conflicts);
    let (project, _, _, _) = ready(s.run(&ours, &theirs, &[Take::All(Side::Theirs)]));
    assert!(!text_style_of(&project).bold && text_style_of(&project).italic);
}

#[test]
fn sync_line_appearance_merges_on_its_own_field() {
    let s = s3b_setup();
    let mut ours = s.project.clone();
    let SpecialObject::Line { appearance, .. } = special(&mut ours, "LINE1") else {
        panic!("not a line");
    };
    appearance.as_mut().unwrap().width_mm = 1.0;
    // Purple Pen moves the first point of the line.
    let at = s.base.find("kind=\"line\"").unwrap();
    let loc = at + s.base[at..].find("<location x=\"").unwrap() + "<location x=\"".len();
    let end = loc + s.base[loc..].find('"').unwrap();
    let x: f64 = s.base[loc..end].parse().unwrap();
    let theirs = format!("{}{}{}", &s.base[..loc], x + 1.0, &s.base[end..]);
    let (project, ppen, _, report) = ready(s.run(&ours, &theirs, &[]));
    let SpecialObject::Line {
        points, appearance, ..
    } = special_ref(&project, "LINE1").unwrap()
    else {
        panic!("not a line");
    };
    assert_eq!(appearance.unwrap().width_mm, 1.0);
    assert_eq!(points[0].x, -69.0);
    assert_eq!(
        changed_keys(&report),
        ["special/LINE1", "special/LINE1/appearance"],
        "{:?}",
        report.changes
    );
    let ppen = ppen.expect("both changes land in the file");
    assert!(ppen.contains("line-width=\"1\""), "{ppen}");
}

#[test]
fn sync_optional_crossing_orientation_changed_in_purple_pen_arrives() {
    let s = s3b_setup();
    let theirs = s.base.replace("orientation=\"30\"", "orientation=\"45\"");
    assert_ne!(theirs, s.base);
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let Some(SpecialObject::OptionalCrossing {
        orientation_deg,
        stretch,
        ..
    }) = special_ref(&project, "OPTCROSS1")
    else {
        panic!("no crossing");
    };
    assert_eq!((*orientation_deg, *stretch), (45.0, Some(1.5)));
    assert_eq!(changed_keys(&report), ["special/OPTCROSS1/orientation"]);
}

#[test]
fn sync_image_changed_in_purple_pen_arrives_without_the_data_in_the_report() {
    let s = s3b_setup();
    let theirs = s.base.replace(">iVBORw0KGgo=<", ">iVBORw0KGgoA<");
    assert_ne!(theirs, s.base);
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let Some(SpecialObject::Image { data_base64, .. }) = special_ref(&project, "IMAGE1") else {
        panic!("no image");
    };
    assert_eq!(data_base64, "iVBORw0KGgoA");
    assert_eq!(changed_keys(&report), ["special/IMAGE1/image"]);
    for c in &report.changes {
        assert!(!c.value.contains("AAECAw"), "{c:?}");
    }
}

#[test]
fn sync_descriptions_columns_changed_in_purple_pen_arrive() {
    let s = s3b_setup();
    let theirs = s.base.replace("columns=\"2\"", "columns=\"3\"");
    assert_ne!(theirs, s.base);
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let Some(SpecialObject::Descriptions { columns, .. }) = special_ref(&project, "DESCRIPTIONS1")
    else {
        panic!("no descriptions box");
    };
    assert_eq!(*columns, Some(3));
    assert_eq!(changed_keys(&report), ["special/DESCRIPTIONS1/columns"]);
}

/// The Lübeck project with a score course "Sc" (time limit 20, penalty 7, a link) over three of its
/// controls, and a base file exported from it.
fn scored() -> (Setup, Vec<String>) {
    let mut s = setup();
    let codes: Vec<String> = match &s.project.courses[0].kind {
        CourseKind::Individual { controls } => {
            controls.iter().take(3).map(|c| c.code.0.clone()).collect()
        }
        other => panic!("{other:?}"),
    };
    let sc = score_course("Sc", &s.project, &codes);
    s.project.courses.push(sc);
    let exported = export_ppen_as(
        &s.project,
        &s.map,
        s.kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    store_ids(&mut s.project, &exported.ids);
    s.base = exported.text;
    (s, codes)
}

fn score_course(name: &str, project: &Event, codes: &[String]) -> Course {
    let mut c = project.courses[0].clone();
    c.name = name.to_owned();
    c.ppen_id = None;
    c.kind = CourseKind::Score {
        time_limit_min: 20,
        penalty_per_min: Some(7),
        controls: codes
            .iter()
            .map(|code| freemapper_courseplan_model::ScoreControl {
                code: ControlCode(code.clone()),
                value: u32::from(
                    freemapper_courseplan::score::code::value_of_code(code).unwrap_or(1),
                ),
            })
            .collect(),
        links: if codes.len() > 1 {
            vec![freemapper_courseplan_model::ScoreLink {
                a: ControlCode(codes[0].clone()),
                b: ControlCode(codes[1].clone()),
            }]
        } else {
            Vec::new()
        },
    };
    c.start_bends.clear();
    c.start_taped = false;
    c.start_flag_part = None;
    c.start_leg_gaps.clear();
    c.finish_circle_gaps.clear();
    c.climb_m = None;
    c.length_override_m = None;
    c.first_control_number = 1;
    c
}

/// What Purple Pen would save after `edit` changed the project, written onto the base file.
fn saved_after(s: &Setup, edit: impl FnOnce(&mut Event)) -> String {
    let mut changed = s.project.clone();
    edit(&mut changed);
    export_ppen_as(
        &changed,
        &s.map,
        s.kind,
        Target {
            base: Some(s.base.as_bytes()),
            linked: true,
            map_path: String::new(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap()
    .text
}

fn score_of<'a>(e: &'a Event, name: &str) -> &'a CourseKind {
    &e.courses.iter().find(|c| c.name == name).unwrap().kind
}

#[test]
fn a_score_course_alone_is_no_change() {
    let (s, _) = scored();
    let (project, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert_eq!(score_of(&project, "Sc"), score_of(&s.project, "Sc"));
}

#[test]
fn a_score_course_edit_in_purple_pen_reaches_the_project() {
    let (s, codes) = scored();
    let theirs = saved_after(&s, |e| {
        let c = e.courses.iter_mut().find(|c| c.name == "Sc").unwrap();
        if let CourseKind::Score { controls, .. } = &mut c.kind {
            controls.remove(1);
        }
    });
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let CourseKind::Score {
        controls,
        time_limit_min,
        penalty_per_min,
        links,
    } = score_of(&project, "Sc")
    else {
        panic!()
    };
    let got: Vec<&str> = controls.iter().map(|c| c.code.0.as_str()).collect();
    assert_eq!(got, [codes[0].as_str(), codes[2].as_str()]);
    // What a .ppen cannot hold stays; the link to the removed control goes with it.
    assert_eq!((*time_limit_min, *penalty_per_min), (20, Some(7)));
    assert!(links.is_empty(), "{links:?}");
}

#[test]
fn a_score_course_added_in_purple_pen_is_taken_over() {
    let (s, codes) = scored();
    let theirs = saved_after(&s, |e| {
        let extra = score_course("Sd", e, &codes[..2]);
        e.courses.push(extra);
    });
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let CourseKind::Score {
        controls,
        time_limit_min,
        ..
    } = score_of(&project, "Sd")
    else {
        panic!()
    };
    assert_eq!(controls.len(), 2);
    assert_eq!(*time_limit_min, 45);
}

#[test]
fn the_score_column_set_in_purple_pen_reaches_the_project() {
    let (s, _) = scored();
    let theirs = saved_after(&s, |e| {
        e.courses
            .iter_mut()
            .find(|c| c.name == "Sc")
            .unwrap()
            .score_column = freemapper_courseplan_model::ScoreColumn::B;
    });
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let got = project.courses.iter().find(|c| c.name == "Sc").unwrap();
    assert_eq!(
        got.score_column,
        freemapper_courseplan_model::ScoreColumn::B
    );
}

#[test]
fn the_score_column_of_the_project_reaches_purple_pen() {
    let (mut s, _) = scored();
    s.project
        .courses
        .iter_mut()
        .find(|c| c.name == "Sc")
        .unwrap()
        .score_column = freemapper_courseplan_model::ScoreColumn::H;
    let (_, ppen, _, _) = ready(s.run(&s.project, &s.base, &[]));
    let text = ppen.expect("the file is patched");
    assert!(text.contains("score-column=\"H\""), "{text}");
}

#[test]
fn a_score_course_with_a_climb_still_syncs() {
    // A `.ppen` holds no climb for a score course, so the field is not part of the merge.
    let (mut s, _) = scored();
    s.project
        .courses
        .iter_mut()
        .find(|c| c.name == "Sc")
        .unwrap()
        .climb_m = Some(40);
    let (_, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
}

// ADR 0129: map exchange stops and the flip.

fn midpoint_after_first_control(e: &Event, course: &str) -> MapPoint {
    let c = e.courses.iter().find(|c| c.name == course).unwrap();
    let CourseKind::Individual { controls } = &c.kind else {
        panic!("not individual")
    };
    let at = |code: &ControlCode| {
        e.controls
            .iter()
            .find(|k| &k.code == code)
            .unwrap()
            .map_mm
            .clone()
    };
    let (a, b) = (at(&controls[0].code), at(&controls[1].code));
    MapPoint {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
    }
}

fn first_stop(e: &Event, course: &str, index: usize) -> CourseControl {
    let c = e.courses.iter().find(|c| c.name == course).unwrap();
    let CourseKind::Individual { controls } = &c.kind else {
        panic!("not individual")
    };
    controls[index].clone()
}

#[test]
fn a_map_exchange_added_in_purple_pen_arrives_as_a_stop() {
    use freemapper_courseplan::edit::{LegStart, add_passage};
    use freemapper_courseplan_model::ControlKind;
    let s = setup();
    let at = midpoint_after_first_control(&s.project, "A");
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            add_passage(
                e,
                None,
                "A",
                LegStart::After(0),
                ControlKind::MapExchange,
                at.clone(),
                true,
            )
            .unwrap();
        },
        false,
    );
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    let exchange = project
        .controls
        .iter()
        .find(|c| c.kind == ControlKind::MapExchange)
        .expect("the exchange control");
    let stop = first_stop(&project, "A", 1);
    assert_eq!(stop.code, exchange.code);
    assert!(stop.flip);
}

#[test]
fn a_mark_and_flip_set_in_purple_pen_merge_into_the_stop() {
    use freemapper_courseplan::edit::set_stop_exchange;
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| set_stop_exchange(e, "A", 0, Some(true)).unwrap(),
        false,
    );
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let stop = first_stop(&project, "A", 0);
    assert!(
        stop.exchange && stop.flip,
        "{:?} {:?}",
        stop,
        report.changes
    );
}

#[test]
fn a_mark_of_the_project_survives_a_sync_that_moves_another_control() {
    use freemapper_courseplan::edit::set_stop_exchange;
    let s = setup();
    let theirs = purple_pen_saves(&s.base, |e| control(e, "34").map_mm.x += 1.0, false);
    let mut ours = s.project.clone();
    set_stop_exchange(&mut ours, "A", 0, Some(true)).unwrap();
    let (project, ppen, _, _) = ready(s.run(&ours, &theirs, &[]));
    let stop = first_stop(&project, "A", 0);
    assert!(stop.exchange && stop.flip);
    assert!(ppen.unwrap().contains("map-exchange=\"true\""));
}

#[test]
fn the_same_mark_on_both_sides_is_no_conflict() {
    use freemapper_courseplan::edit::set_stop_exchange;
    let s = setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| set_stop_exchange(e, "A", 0, Some(true)).unwrap(),
        false,
    );
    let mut ours = s.project.clone();
    set_stop_exchange(&mut ours, "A", 0, Some(true)).unwrap();
    let (project, _, _, _) = ready(s.run(&ours, &theirs, &[]));
    assert!(first_stop(&project, "A", 0).flip);
}

// ---- layer order of special objects (M3 P3, ADR 0130) ----

mod order {
    use super::*;
    use common::{bytes, frame_map, valid_event};
    use freemapper_courseplan::edit::{SpecialOrder, order_special};
    use freemapper_courseplan::map::map_kind;
    use freemapper_courseplan::ppen_import::import_ppen;
    use freemapper_courseplan_model::SpecialObject;

    struct Fx {
        map: MapDocument,
        base: String,
        project: Event,
    }

    fn fx() -> Fx {
        let file = bytes("specials.ppen");
        let map = frame_map(&file);
        let project = valid_event(&import_ppen(&file, &map).unwrap());
        Fx {
            map,
            base: String::from_utf8(file).unwrap(),
            project,
        }
    }

    fn run(f: &Fx, ours: &Event, theirs: &str, take: &[Take]) -> Result<SyncPlan, SyncError> {
        sync_ppen(SyncInput {
            project: ours,
            base: Some(f.base.as_bytes()),
            theirs: theirs.as_bytes(),
            map: &f.map,
            kind: map_kind(&f.map),
            take,
            base_note: None,
        })
    }

    fn layered(e: &Event) -> Vec<String> {
        e.specials
            .iter()
            .filter(|s| {
                !matches!(
                    s,
                    SpecialObject::Start { .. } | SpecialObject::Finish { .. }
                )
            })
            .map(|s| s.id().to_owned())
            .collect()
    }

    /// The element of the special object with Purple Pen id `id`, with its line ending.
    fn element(text: &str, id: u32) -> String {
        let start = text
            .find(&format!("  <special-object id=\"{id}\""))
            .unwrap();
        let close = start + text[start..].find("</special-object>").unwrap();
        let end = close + text[close..].find('\n').unwrap() + 1;
        text[start..end].to_owned()
    }

    /// `text` with element `id` moved behind all the others.
    fn to_the_end(text: &str, id: u32) -> String {
        let block = element(text, id);
        let without = text.replacen(&block, "", 1);
        without.replacen(
            "</course-scribe-event>",
            &format!("{block}</course-scribe-event>"),
            1,
        )
    }

    #[test]
    fn a_reorder_in_purple_pen_arrives_in_the_project() {
        let f = fx();
        let theirs = to_the_end(&f.base, 10);
        let (merged, _, _, _) = ready(run(&f, &f.project, &theirs, &[]));
        let mut expected = layered(&f.project);
        let first = expected.remove(0);
        expected.push(first);
        assert_eq!(layered(&merged), expected);
    }

    #[test]
    fn a_reorder_in_the_project_survives_a_sync_that_changes_something_else() {
        let f = fx();
        let mut ours = f.project.clone();
        let first = layered(&ours)[0].clone();
        order_special(&mut ours, &first, SpecialOrder::Front).unwrap();
        let theirs = f.base.replace("<text>Hello</text>", "<text>Hi</text>");
        let (merged, _, _, _) = ready(run(&f, &ours, &theirs, &[]));
        assert_eq!(layered(&merged), layered(&ours));
        assert!(
            merged
                .specials
                .iter()
                .any(|s| matches!(s, SpecialObject::Text { text, .. } if text == "Hi"))
        );
    }

    #[test]
    fn reorder_on_both_sides_differently_is_one_conflict_special_order() {
        let f = fx();
        let mut ours = f.project.clone();
        let first = layered(&ours)[0].clone();
        order_special(&mut ours, &first, SpecialOrder::Front).unwrap();
        let theirs = to_the_end(&f.base, 11);
        let SyncPlan::Conflicts(report) = run(&f, &ours, &theirs, &[]).unwrap() else {
            panic!("no conflict")
        };
        assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
        assert_eq!(report.conflicts[0].key, "special/order");
    }

    #[test]
    fn reorder_in_the_project_and_a_new_special_in_purple_pen_merge_without_a_conflict() {
        let f = fx();
        let mut ours = f.project.clone();
        let first = layered(&ours)[0].clone();
        order_special(&mut ours, &first, SpecialOrder::Front).unwrap();
        let new = "  <special-object id=\"99\" kind=\"registration-mark\">\n    <location x=\"60\" y=\"50\" />\n    <courses all=\"true\" />\n  </special-object>\n";
        let theirs = f.base.replacen(
            "</course-scribe-event>",
            &format!("{new}</course-scribe-event>"),
            1,
        );
        let (merged, _, _, _) = ready(run(&f, &ours, &theirs, &[]));
        let ids = layered(&merged);
        assert_eq!(ids.len(), layered(&ours).len() + 1);
        assert_eq!(&ids[..ids.len() - 1], layered(&ours).as_slice());
    }

    #[test]
    fn sync_after_import_reports_no_difference() {
        let f = fx();
        let (merged, ppen, _, report) = ready(run(&f, &f.project, &f.base, &[]));
        assert!(report.changes.is_empty(), "{:?}", report.changes);
        assert!(ppen.is_none());
        assert_eq!(layered(&merged), layered(&f.project));
    }
}

// ADR 0131: the map issue point before the start.

/// `base` with a map issue point before the start of its first course, as Purple Pen writes it.
fn lead_in_file(base: &str) -> String {
    let after = |marker: &str| {
        let at = base.find(marker).unwrap() + marker.len();
        base[at..].split('"').next().unwrap().to_owned()
    };
    let first = after("<first course-control=\"");
    let location = {
        let at = base.find("<location ").unwrap();
        base[at..].split("/>").next().unwrap().to_owned()
    };
    let eol = if base.contains("\r\n") { "\r\n" } else { "\n" };
    let control = format!(
        "<control id=\"900\" kind=\"map-issue\">{eol}    {location}/>{eol}    <description box=\"all\" iof-2004-ref=\"13.6\" />{eol}  </control>{eol}  "
    );
    let course_control = format!(
        "<course-control id=\"900\" control=\"900\">{eol}    <next course-control=\"{first}\" />{eol}  </course-control>{eol}  "
    );
    base.replacen(
        &format!("<first course-control=\"{first}\" />"),
        "<first course-control=\"900\" />",
        1,
    )
    .replacen("<course id=", &format!("{control}<course id="), 1)
    .replacen(
        "<course-control id=",
        &format!("{course_control}<course-control id="),
        1,
    )
}

/// The course of the project that has the map issue point before its start.
fn with_lead(e: &Event) -> &Course {
    e.courses
        .iter()
        .find(|c| c.map_issue.is_some())
        .expect("a course with a map issue point")
}

/// The course named like the one of `lead`, to change.
fn lead_course(e: &mut Event) -> &mut Course {
    e.courses
        .iter_mut()
        .find(|c| c.map_issue.is_some())
        .unwrap()
}

/// A project and a base file that both have the map issue point.
fn setup_with_lead() -> Setup {
    let mut s = setup();
    let theirs = lead_in_file(&s.base);
    let (project, _, base, _) = ready(s.run(&s.project, &theirs, &[]));
    s.project = project;
    s.base = base;
    assert!(with_lead(&s.project).map_issue.is_some());
    s
}

#[test]
fn a_map_issue_point_added_in_purple_pen_arrives_before_the_start() {
    let s = setup();
    let theirs = lead_in_file(&s.base);
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert!(report.conflicts.is_empty());
    let course = with_lead(&project);
    let before = s
        .project
        .courses
        .iter()
        .find(|c| c.name == course.name)
        .unwrap();
    assert_eq!(course.start, before.start);
    assert_eq!(course.kind, before.kind);
    let code = &course.map_issue.as_ref().unwrap().code;
    assert!(
        project
            .controls
            .iter()
            .any(|c| &c.code == code && c.kind == ControlKind::MapIssue)
    );
}

#[test]
fn a_synced_map_issue_point_stays_without_changes() {
    let s = setup_with_lead();
    let (project, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert_eq!(project.courses, s.project.courses);
}

#[test]
fn sync_takes_a_moved_map_issue_point_and_its_bends() {
    let s = setup_with_lead();
    let code = with_lead(&s.project).map_issue.clone().unwrap().code;
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            control(e, &code.0).map_mm.x += 1.0;
            let bend = MapPoint {
                x: control(e, &code.0).map_mm.x + 2.0,
                y: control(e, &code.0).map_mm.y,
            };
            lead_course(e).map_issue.as_mut().unwrap().bends = vec![bend];
        },
        false,
    );
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert!(report.conflicts.is_empty());
    let at = |e: &Event| e.controls.iter().find(|c| c.code == code).unwrap().map_mm.x;
    assert!((at(&project) - at(&s.project) - 1.0).abs() < 1e-3);
    let lead = with_lead(&project).map_issue.as_ref().unwrap();
    assert_eq!(lead.bends.len(), 1);
}

#[test]
fn a_map_issue_point_removed_on_either_side_goes() {
    let s = setup_with_lead();
    // In Purple Pen.
    let theirs = purple_pen_saves(&s.base, |e| lead_course(e).map_issue = None, false);
    let (project, _, _, _) = ready(s.run(&s.project, &theirs, &[]));
    assert!(project.courses.iter().all(|c| c.map_issue.is_none()));
    // In the project.
    let mut ours = s.project.clone();
    lead_course(&mut ours).map_issue = None;
    let (_, ppen, _, _) = ready(s.run(&ours, &s.base, &[]));
    let ppen = ppen.expect("the file changes");
    let back = valid_event(&import_ppen_as(ppen.as_bytes(), &s.map, s.kind).unwrap());
    assert!(back.courses.iter().all(|c| c.map_issue.is_none()), "{ppen}");
}

#[test]
fn two_changes_of_the_map_issue_leg_conflict() {
    let s = setup_with_lead();
    let code = with_lead(&s.project).map_issue.clone().unwrap().code;
    let at = s
        .project
        .controls
        .iter()
        .find(|c| c.code == code)
        .unwrap()
        .map_mm
        .clone();
    let bend = |dx: f64| MapPoint {
        x: at.x + dx,
        y: at.y,
    };
    let theirs = purple_pen_saves(
        &s.base,
        |e| lead_course(e).map_issue.as_mut().unwrap().bends = vec![bend(2.0)],
        false,
    );
    let mut ours = s.project.clone();
    lead_course(&mut ours).map_issue.as_mut().unwrap().bends = vec![bend(3.0)];
    let SyncPlan::Conflicts(report) = s.run(&ours, &theirs, &[]).unwrap() else {
        panic!("no conflict")
    };
    assert_eq!(report.conflicts.len(), 1, "{:?}", report.conflicts);
    let c = &report.conflicts[0];
    assert!(c.key.ends_with("/map_issue"), "{}", c.key);
    assert_ne!(c.ours, c.theirs);
}

/// The s3b project plus a rectangle with a dashed look and radius 3 and an unstyled ellipse (ADR 0133),
/// and a base file exported from it.
fn shapes_setup() -> Setup {
    let mut s = s3b_setup();
    s.project.specials.extend([
        SpecialObject::Rectangle {
            id: "RECT1".to_owned(),
            ppen_id: None,
            from: p(-90.0, -20.0),
            to: p(-70.0, -5.0),
            corner_radius_mm: 3.0,
            appearance: Some(LineAppearance {
                kind: LineKind::Dashed,
                color: SpecialColor::Black,
                width_mm: 0.6,
                gap_mm: Some(0.4),
                dash_mm: Some(1.5),
            }),
            courses: vec![],
        },
        SpecialObject::Ellipse {
            id: "ELLIPSE1".to_owned(),
            ppen_id: None,
            from: p(-60.0, -20.0),
            to: p(-40.0, -5.0),
            appearance: None,
            courses: vec![],
        },
    ]);
    let exported = export_ppen_as(
        &s.project,
        &s.map,
        s.kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "en",
            delete: Deletions::default(),
        },
    )
    .unwrap();
    store_ids(&mut s.project, &exported.ids);
    s.base = exported.text;
    s
}

#[test]
fn sync_merges_a_moved_rectangle_with_a_recoloured_one() {
    let s = shapes_setup();
    let mut ours = s.project.clone();
    let SpecialObject::Rectangle { appearance, .. } = special(&mut ours, "RECT1") else {
        panic!("not a rectangle");
    };
    appearance.as_mut().unwrap().width_mm = 1.0;
    // Purple Pen moves the first corner of the rectangle.
    let at = s.base.find("kind=\"rectangle\"").unwrap();
    let loc = at + s.base[at..].find("<location x=\"").unwrap() + "<location x=\"".len();
    let end = loc + s.base[loc..].find('"').unwrap();
    let x: f64 = s.base[loc..end].parse().unwrap();
    let theirs = format!("{}{}{}", &s.base[..loc], x - 1.0, &s.base[end..]);
    let (project, ppen, _, report) = ready(s.run(&ours, &theirs, &[]));
    let SpecialObject::Rectangle {
        from, appearance, ..
    } = special_ref(&project, "RECT1").unwrap()
    else {
        panic!("not a rectangle");
    };
    assert_eq!(appearance.unwrap().width_mm, 1.0);
    assert_eq!(from.x, -91.0);
    assert_eq!(
        changed_keys(&report),
        ["special/RECT1", "special/RECT1/appearance"],
        "{:?}",
        report.changes
    );
    let ppen = ppen.expect("both changes land in the file");
    assert!(ppen.contains("line-width=\"1\""), "{ppen}");
}

#[test]
fn sync_corner_radius_changed_in_purple_pen_arrives_on_its_own_field() {
    let s = shapes_setup();
    let theirs = s.base.replace("corner-radius=\"3\"", "corner-radius=\"4\"");
    assert_ne!(theirs, s.base);
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let Some(SpecialObject::Rectangle {
        corner_radius_mm, ..
    }) = special_ref(&project, "RECT1")
    else {
        panic!("no rectangle");
    };
    assert_eq!(*corner_radius_mm, 4.0);
    assert_eq!(changed_keys(&report), ["special/RECT1/corner_radius"]);
}

#[test]
fn sync_ellipse_moved_by_the_project_reaches_the_file() {
    let s = shapes_setup();
    let mut ours = s.project.clone();
    let SpecialObject::Ellipse { from, to, .. } = special(&mut ours, "ELLIPSE1") else {
        panic!("not an ellipse");
    };
    from.y += 2.0;
    to.y += 2.0;
    let (_, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(changed_keys(&report), ["special/ELLIPSE1"]);
    assert!(ppen.is_some(), "the moved ellipse is written");
}

// ---- Texts of the description sheet (ADR 0134) ----

/// The project and its base file with texts on control 31 and on the first visit of course A.
fn texts_setup() -> Setup {
    setup_with(|e| {
        e.sources.ppen_extras = 1;
        control(e, "31").sheet.text = Some("Flamingo".into());
        control(e, "31").sheet.before = Some("Above".into());
        controls_of(e, "A")[0].sheet_before = Some("Gate".into());
    })
}

#[test]
fn sync_takes_a_text_changed_in_purple_pen_on_its_own_field() {
    let s = texts_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 1;
            control(e, "31").sheet.text = Some("Heron".into());
        },
        false,
    );
    let (mut project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert_eq!(
        control(&mut project, "31").sheet.text.as_deref(),
        Some("Heron")
    );
    assert_eq!(
        control(&mut project, "31").sheet.before.as_deref(),
        Some("Above")
    );
    assert_eq!(changed_keys(&report), ["control/31/sheet/text"]);
    assert!(ppen.is_none(), "nothing goes back to Purple Pen");
}

#[test]
fn sync_merges_a_line_changed_here_with_another_changed_there() {
    let s = texts_setup();
    let mut ours = s.project.clone();
    control(&mut ours, "31").sheet.after = Some("Below".into());
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 1;
            control(e, "31").sheet.before = Some("Higher".into());
            controls_of(e, "A")[0].sheet_after = Some("Fence".into());
        },
        false,
    );
    let (mut project, ppen, _, report) = ready(s.run(&ours, &theirs, &[]));
    let c = &control(&mut project, "31").sheet;
    assert_eq!(c.before.as_deref(), Some("Higher"));
    assert_eq!(c.after.as_deref(), Some("Below"));
    assert_eq!(
        controls_of(&mut project, "A")[0].sheet_after.as_deref(),
        Some("Fence")
    );
    assert_eq!(
        changed_keys(&report),
        [
            "control/31/sheet/before",
            "control/31/sheet/after",
            "course/A/sheet/31/after"
        ]
    );
    let ppen = ppen.expect("the line changed here goes to the file");
    assert!(
        ppen.contains(">Below<") && ppen.contains(">Higher<"),
        "{ppen}"
    );
}

#[test]
fn sync_reports_a_conflict_on_the_same_line() {
    let s = texts_setup();
    let mut ours = s.project.clone();
    controls_of(&mut ours, "A")[0].sheet_before = Some("Mine".into());
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 1;
            controls_of(e, "A")[0].sheet_before = Some("Theirs".into());
        },
        false,
    );
    match s.run(&ours, &theirs, &[]).unwrap() {
        SyncPlan::Conflicts(r) => {
            let keys: Vec<_> = r.conflicts.iter().map(|c| c.key.as_str()).collect();
            assert_eq!(keys, ["course/A/sheet/31/before"]);
        }
        SyncPlan::Ready { .. } => panic!("no conflict"),
    }
}

#[test]
fn a_project_linked_before_keeps_the_files_texts_on_sync() {
    let s = texts_setup();
    let mut old = s.project.clone();
    old.sources.ppen_extras = 0;
    control(&mut old, "31").sheet = Default::default();
    controls_of(&mut old, "A")[0].sheet_before = None;
    let (mut project, ppen, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(ppen.is_none(), "the file keeps its texts as they are");
    assert_eq!(
        control(&mut project, "31").sheet.text.as_deref(),
        Some("Flamingo")
    );
    assert_eq!(
        controls_of(&mut project, "A")[0].sheet_before.as_deref(),
        Some("Gate")
    );
    assert_eq!(project.sources.ppen_extras, 1);
    assert!(
        report
            .notes
            .iter()
            .any(|n| matches!(n, SyncNote::Adoption(ExportNote::SheetTextAdopted { .. }))),
        "{:?}",
        report.notes
    );
    // From now on a cleared line is the user's removal and reaches the file.
    control(&mut project, "31").sheet.before = None;
    let (_, ppen, _, _) = ready(s.run(&project, &s.base, &[]));
    let ppen = ppen.expect("the removal is written");
    assert!(!ppen.contains(">Above<"), "{ppen}");
    assert!(ppen.contains(">Flamingo<"));
}

#[test]
fn sync_without_a_base_takes_the_texts_of_the_linked_file_for_an_old_project() {
    let s = texts_setup();
    let mut old = s.project.clone();
    old.sources.ppen_extras = 0;
    control(&mut old, "31").sheet = Default::default();
    let plan = sync_ppen(SyncInput {
        project: &old,
        base: None,
        theirs: s.base.as_bytes(),
        map: &s.map,
        kind: s.kind,
        take: &[],
        base_note: None,
    });
    let (mut project, ppen, _, _) = ready(plan);
    assert!(ppen.is_none());
    assert_eq!(
        control(&mut project, "31").sheet.text.as_deref(),
        Some("Flamingo")
    );
}

fn symbol(symbol: &str, text: &str) -> freemapper_courseplan_model::CustomSymbolText {
    freemapper_courseplan_model::CustomSymbolText {
        symbol: symbol.to_owned(),
        show_key: false,
        texts: vec![freemapper_courseplan_model::SymbolTextEntry {
            lang: "en".into(),
            plural: false,
            gender: String::new(),
            case: String::new(),
            modified_case: String::new(),
            text: text.to_owned(),
        }],
    }
}

fn with_symbols(e: &mut Event, symbols: Vec<freemapper_courseplan_model::CustomSymbolText>) {
    e.sources.ppen_extras = 1;
    e.descriptions.get_or_insert_with(Default::default).symbols = symbols;
}

#[test]
fn sync_takes_a_symbol_text_and_the_language_from_purple_pen() {
    let s = setup_with(|e| with_symbols(e, vec![symbol("6.2", "garden flamingo")]));
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            with_symbols(
                e,
                vec![symbol("6.2", "garden flamingo"), symbol("5.2", "post")],
            );
            e.descriptions.as_mut().unwrap().language = Some("de".into());
        },
        false,
    );
    let (project, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let d = project.descriptions.expect("settings");
    assert_eq!(d.symbols.len(), 2);
    assert_eq!(d.language.as_deref(), Some("de"));
    let mut keys = changed_keys(&report);
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["event/description-language", "event/symbol-text/5.2"]
    );
    assert!(ppen.is_none());
}

#[test]
fn sync_merges_two_symbols_and_reports_two_texts_for_one() {
    let s = setup_with(|e| with_symbols(e, vec![symbol("6.2", "garden flamingo")]));
    let mut ours = s.project.clone();
    with_symbols(
        &mut ours,
        vec![symbol("6.2", "pink bird"), symbol("9.1", "bush")],
    );
    let theirs = purple_pen_saves(
        &s.base,
        |e| with_symbols(e, vec![symbol("6.2", "plastic bird")]),
        false,
    );
    match s.run(&ours, &theirs, &[]).unwrap() {
        SyncPlan::Conflicts(r) => {
            let keys: Vec<_> = r.conflicts.iter().map(|c| c.key.as_str()).collect();
            assert_eq!(keys, ["event/symbol-text/6.2"]);
        }
        SyncPlan::Ready { .. } => panic!("no conflict"),
    }
    let (project, ppen, _, _) = ready(s.run(
        &ours,
        &theirs,
        &[Take::One("event/symbol-text/6.2".into(), Side::Ours)],
    ));
    assert_eq!(project.descriptions.unwrap().symbols.len(), 2);
    let ppen = ppen.expect("our symbols go to the file");
    assert!(
        ppen.contains("pink bird") && ppen.contains("bush"),
        "{ppen}"
    );
}

// ---- Punch patterns and the punch card (ADR 0135) ----

fn pattern(rows: &str) -> freemapper_courseplan_model::Punch {
    freemapper_courseplan_model::Punch::parse_list(rows).unwrap()
}

/// The project and its base file with a pattern on control 31 and a card.
fn punch_setup() -> Setup {
    setup_with(|e| {
        e.sources.ppen_extras = 2;
        control(e, "31").punch = Some(pattern("100,010,001"));
        control(e, "32").punch = Some(pattern("111,000,111"));
        e.punch_card = Some(freemapper_courseplan_model::PunchCard {
            rows: Some(5),
            columns: Some(4),
            left_to_right: Some(true),
            top_to_bottom: Some(true),
        });
    })
}

#[test]
fn sync_merges_a_pattern_changed_here_with_another_changed_there_and_the_card() {
    let s = punch_setup();
    let mut ours = s.project.clone();
    control(&mut ours, "31").punch = Some(pattern("001,010,100"));
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 2;
            control(e, "32").punch = Some(pattern("000,111,000"));
            e.punch_card.as_mut().unwrap().rows = Some(6);
        },
        false,
    );
    let (mut project, ppen, _, report) = ready(s.run(&ours, &theirs, &[]));
    assert_eq!(
        control(&mut project, "31").punch,
        Some(pattern("001,010,100"))
    );
    assert_eq!(
        control(&mut project, "32").punch,
        Some(pattern("000,111,000"))
    );
    assert_eq!(project.punch_card.as_ref().unwrap().rows, Some(6));
    let mut keys = changed_keys(&report);
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["control/31/punch", "control/32/punch", "event/punch-card"]
    );
    let ppen = ppen.expect("the pattern changed here goes to the file");
    assert!(ppen.contains("001") && ppen.contains("000"), "{ppen}");
}

#[test]
fn sync_reports_a_conflict_on_the_same_pattern() {
    let s = punch_setup();
    let mut ours = s.project.clone();
    control(&mut ours, "31").punch = Some(pattern("111,111,111"));
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 2;
            control(e, "31").punch = Some(pattern("000,000,000"));
        },
        false,
    );
    match s.run(&ours, &theirs, &[]).unwrap() {
        SyncPlan::Conflicts(r) => {
            let keys: Vec<_> = r.conflicts.iter().map(|c| c.key.as_str()).collect();
            assert_eq!(keys, ["control/31/punch"]);
        }
        SyncPlan::Ready { .. } => panic!("no conflict"),
    }
}

#[test]
fn a_project_linked_before_keeps_the_files_punch_on_sync() {
    let s = punch_setup();
    let mut old = s.project.clone();
    old.sources.ppen_extras = 0;
    control(&mut old, "31").punch = None;
    control(&mut old, "32").punch = None;
    old.punch_card = None;
    let (mut project, ppen, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(ppen.is_none(), "the file keeps its punch as it is");
    assert_eq!(
        control(&mut project, "31").punch,
        Some(pattern("100,010,001"))
    );
    assert_eq!(project.punch_card.as_ref().unwrap().rows, Some(5));
    assert_eq!(project.sources.ppen_extras & 2, 2);
    assert!(
        report
            .notes
            .iter()
            .any(|n| matches!(n, SyncNote::Adoption(ExportNote::SheetTextAdopted { what, .. }) if *what == "punch pattern")),
        "{:?}",
        report.notes
    );
    // From now on a cleared pattern is the user's removal and reaches the file.
    control(&mut project, "31").punch = None;
    let (_, ppen, _, _) = ready(s.run(&project, &s.base, &[]));
    let ppen = ppen.expect("the removal is written");
    let raw = freemapper_course::read_ppen_full(ppen.as_bytes()).unwrap();
    let with: usize = raw
        .2
        .controls
        .values()
        .filter(|c| c.punch.is_some())
        .count();
    assert_eq!(with, 1, "only control 32 keeps its pattern");
}

#[test]
fn setting_the_default_card_on_purpose_resets_a_file_that_has_another_card() {
    let s = punch_setup();
    let mut ours = s.project.clone();
    ours.punch_card = Some(freemapper_courseplan_model::PunchCard {
        rows: Some(3),
        columns: Some(8),
        left_to_right: Some(true),
        top_to_bottom: Some(false),
    });
    let (project, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(project.punch_card, ours.punch_card);
    assert_eq!(changed_keys(&report), ["event/punch-card"]);
    let ppen = ppen.expect("the reset goes to the file");
    let card = freemapper_course::read_ppen_full(ppen.as_bytes())
        .unwrap()
        .2
        .event
        .punch_card
        .unwrap();
    assert_eq!((card.rows, card.columns), (Some(3), Some(8)));
    assert_eq!(card.top_to_bottom, Some(false));
}

#[test]
fn the_default_card_of_a_file_and_no_card_stay_the_same_event() {
    // A file with Purple Pen's card and a project that holds explicit defaults: nothing to merge.
    let s = setup_with(|e| {
        e.sources.ppen_extras = 2;
        e.punch_card = Some(freemapper_courseplan_model::PunchCard {
            rows: Some(3),
            columns: Some(8),
            left_to_right: Some(true),
            top_to_bottom: Some(false),
        });
    });
    let (_, ppen, _, report) = ready(s.run(&s.project, &s.base, &[]));
    assert!(ppen.is_none());
    assert!(report.changes.is_empty(), "{:?}", report.changes);
}

// ---- Appearance (ADR 0136) ----

use freemapper_courseplan_model::{Appearance, Blend, ScaleSizes};

fn appearance_setup() -> Setup {
    setup_with(|e| {
        e.sources.ppen_extras = 4;
        e.appearance = Some(Appearance {
            circle_size_ratio: Some(1.5),
            number_font: Some("Roboto".into()),
            blend: Some(Blend::Blend),
            ..Appearance::default()
        });
    })
}

fn appearance_in(ppen: &str) -> Appearance {
    let got =
        freemapper_courseplan::ppen_import::import_ppen(ppen.as_bytes(), &luebeck_map().0).unwrap();
    got.appearance.expect("the file has an appearance")
}

#[test]
fn sync_merges_one_value_changed_here_with_another_changed_there() {
    let s = appearance_setup();
    let mut ours = s.project.clone();
    ours.appearance.as_mut().unwrap().circle_size_ratio = Some(2.5);
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 4;
            e.appearance.as_mut().unwrap().number_font = Some("Arial".into());
            e.appearance.as_mut().unwrap().line_width_ratio = Some(0.5);
        },
        false,
    );
    let (project, ppen, _, report) = ready(s.run(&ours, &theirs, &[]));
    let a = project.appearance.as_ref().unwrap();
    assert_eq!(a.circle_size_ratio, Some(2.5));
    assert_eq!(a.number_font.as_deref(), Some("Arial"));
    assert_eq!(a.line_width_ratio, Some(0.5));
    assert_eq!(a.blend, Some(Blend::Blend));
    let mut keys = changed_keys(&report);
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "event/appearance/circle_size_ratio",
            "event/appearance/line_width_ratio",
            "event/appearance/number_font"
        ]
    );
    let file = appearance_in(&ppen.expect("our value goes to the file"));
    assert_eq!(file.circle_size_ratio, Some(2.5));
    assert_eq!(file.number_font.as_deref(), Some("Arial"));
    assert_eq!(file.line_width_ratio, Some(0.5));
}

#[test]
fn sync_reports_a_conflict_on_the_same_value_and_only_on_it() {
    let s = appearance_setup();
    let mut ours = s.project.clone();
    ours.appearance.as_mut().unwrap().circle_size_ratio = Some(2.0);
    ours.appearance.as_mut().unwrap().number_font = Some("Arial".into());
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 4;
            e.appearance.as_mut().unwrap().circle_size_ratio = Some(3.0);
        },
        false,
    );
    match s.run(&ours, &theirs, &[]).unwrap() {
        SyncPlan::Conflicts(r) => {
            let keys: Vec<_> = r.conflicts.iter().map(|c| c.key.as_str()).collect();
            assert_eq!(keys, ["event/appearance/circle_size_ratio"]);
        }
        SyncPlan::Ready { .. } => panic!("no conflict"),
    }
    let (project, ppen, _, _) = ready(s.run(
        &ours,
        &theirs,
        &[Take::One(
            "event/appearance/circle_size_ratio".into(),
            Side::Theirs,
        )],
    ));
    let a = project.appearance.unwrap();
    assert_eq!(a.circle_size_ratio, Some(3.0));
    assert_eq!(a.number_font.as_deref(), Some("Arial"));
    assert_eq!(
        appearance_in(&ppen.unwrap()).number_font.as_deref(),
        Some("Arial")
    );
}

#[test]
fn sync_takes_a_blend_and_a_purple_from_purple_pen() {
    let s = appearance_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 4;
            let a = e.appearance.as_mut().unwrap();
            a.blend = Some(Blend::Layer { map_layer: 2 });
            a.purple_cmyk = Some([0.2, 0.8, 0.0, 0.1]);
            a.scale_sizes = Some(ScaleSizes::RelativeToMap);
        },
        false,
    );
    let (project, _, _, report) = ready(s.run(&s.project, &theirs, &[]));
    let a = project.appearance.unwrap();
    assert_eq!(a.blend, Some(Blend::Layer { map_layer: 2 }));
    assert_eq!(a.purple_cmyk, Some([0.2, 0.8, 0.0, 0.1]));
    assert_eq!(a.scale_sizes, Some(ScaleSizes::RelativeToMap));
    let mut keys = changed_keys(&report);
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "event/appearance/blend",
            "event/appearance/purple_cmyk",
            "event/appearance/scale_sizes"
        ]
    );
}

#[test]
fn a_project_linked_before_keeps_the_files_appearance_on_sync() {
    let s = appearance_setup();
    let mut old = s.project.clone();
    old.sources.ppen_extras = 0;
    old.appearance = None;
    let (project, ppen, _, report) = ready(s.run(&old, &s.base, &[]));
    assert!(ppen.is_none(), "the file keeps its values as they are");
    assert_eq!(project.appearance, s.project.appearance);
    assert_eq!(project.sources.ppen_extras & 4, 4);
    assert!(
        report
            .notes
            .iter()
            .any(|n| matches!(n, SyncNote::Adoption(ExportNote::SheetTextAdopted { what, .. }) if *what == "appearance")),
        "{:?}",
        report.notes
    );
}

#[test]
fn setting_the_standard_values_on_purpose_overwrites_the_files_values() {
    // 1.0 is Purple Pen's own default for a ratio; set here on purpose, it still replaces another value in the file.
    let s = appearance_setup();
    let mut ours = s.project.clone();
    ours.appearance.as_mut().unwrap().circle_size_ratio = Some(1.0);
    let (project, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(project.appearance.unwrap().circle_size_ratio, Some(1.0));
    assert_eq!(
        changed_keys(&report),
        ["event/appearance/circle_size_ratio"]
    );
    assert_eq!(
        appearance_in(&ppen.expect("the value goes to the file")).circle_size_ratio,
        Some(1.0)
    );
}

#[test]
fn a_new_scaling_changed_here_reaches_the_file_with_the_gaps_in_place() {
    let s = appearance_setup();
    let mut ours = s.project.clone();
    ours.appearance.as_mut().unwrap().scale_sizes = Some(ScaleSizes::RelativeTo15000);
    let (project, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(
        project.appearance.unwrap().scale_sizes,
        Some(ScaleSizes::RelativeTo15000)
    );
    assert_eq!(changed_keys(&report), ["event/appearance/scale_sizes"]);
    let ppen = ppen.expect("the scaling goes to the file");
    assert_eq!(
        appearance_in(&ppen).scale_sizes,
        Some(ScaleSizes::RelativeTo15000)
    );
    // The project and the file agree afterwards: a second sync has nothing to do.
    let mut next = s.project.clone();
    next.appearance = project_after(&ppen);
    let again = Setup {
        base: ppen.clone(),
        ..s
    };
    let (_, ppen2, _, report2) = ready(again.run(&next, &ppen, &[]));
    assert!(ppen2.is_none());
    assert!(report2.changes.is_empty(), "{:?}", report2.changes);

    fn project_after(ppen: &str) -> Option<Appearance> {
        Some(appearance_in(ppen))
    }
}

#[test]
fn setting_a_value_that_equals_purple_pens_default_overwrites_another_value_in_the_file() {
    let s = setup_with(|e| {
        e.sources.ppen_extras = 4;
        e.appearance = Some(Appearance {
            number_font: Some("Arial".into()),
            auto_leg_gap_mm: Some(6.0),
            ..Appearance::default()
        });
    });
    let mut ours = s.project.clone();
    {
        let a = ours.appearance.as_mut().unwrap();
        a.number_font = Some("Roboto".into());
        a.auto_leg_gap_mm = Some(3.5);
    }
    let (project, ppen, _, report) = ready(s.run(&ours, &s.base, &[]));
    assert_eq!(project.appearance, ours.appearance);
    let mut keys = changed_keys(&report);
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "event/appearance/auto_leg_gap_mm",
            "event/appearance/number_font"
        ]
    );
    let file = appearance_in(&ppen.expect("the values go to the file"));
    assert_eq!(file.number_font.as_deref(), Some("Roboto"));
    assert_eq!(file.auto_leg_gap_mm, Some(3.5));
}

#[test]
fn purple_pens_own_defaults_do_not_count_as_a_change_of_a_value_the_project_lacks() {
    let s = appearance_setup();
    let theirs = purple_pen_saves(
        &s.base,
        |e| {
            e.sources.ppen_extras = 4;
            let a = e.appearance.as_mut().unwrap();
            a.number_font = Some("Roboto".into());
            a.auto_leg_gap_mm = Some(3.5);
            a.scale_sizes = Some(ScaleSizes::None);
            a.descriptions_purple = Some(false);
            a.ocad_overprint = Some(false);
        },
        false,
    );
    let (_, ppen, _, report) = ready(s.run(&s.project, &theirs, &[]));
    assert!(report.changes.is_empty(), "{:?}", report.changes);
    assert!(ppen.is_none());
}

#[test]
fn a_first_sync_leaves_the_language_of_the_file_when_the_project_has_none() {
    // No base: the ours view is made from scratch, and its language must not be a made-up default
    // that clashes with the file's own.
    let s = setup();
    assert!(s.project.descriptions.is_none());
    let theirs = export_ppen_as(
        &s.project,
        &s.map,
        s.kind,
        Target {
            base: None,
            linked: true,
            map_path: "../maps/luebeck.omap".to_owned(),
            lang: "de",
            delete: Deletions::default(),
        },
    )
    .unwrap()
    .text;
    let plan = sync_ppen(SyncInput {
        project: &s.project,
        base: None,
        theirs: theirs.as_bytes(),
        map: &s.map,
        kind: s.kind,
        take: &[],
        base_note: None,
    });
    let (_, _, _, report) = ready(plan);
    assert!(report.conflicts.is_empty(), "{:?}", report.conflicts);
    assert!(report.changes.is_empty(), "{:?}", report.changes);
}
