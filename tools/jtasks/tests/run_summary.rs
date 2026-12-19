use jtasks::controller::dispatch::finish_summary;
use rusqlite::Connection;

fn tasks(states: &[(&str, &str, &str)]) -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("CREATE TABLE tasks(run_id TEXT, id TEXT, state TEXT)")
        .unwrap();
    for (run, id, state) in states {
        conn.execute(
            "INSERT INTO tasks(run_id,id,state) VALUES(?1,?2,?3)",
            [run, id, state],
        )
        .unwrap();
    }
    conn
}

#[test]
fn a_terminal_run_ends_with_one_line_of_state_and_counts_not_the_status_document() {
    let conn = tasks(&[
        ("r", "A", "completed"),
        ("r", "B", "completed"),
        ("r", "C", "needs_intervention"),
        ("other", "X", "pending"),
    ]);
    let line = finish_summary(&conn, "r", "incomplete").unwrap();
    assert_eq!(
        line,
        "jtasks run: run r incomplete (tasks: 2 completed, 1 needs_intervention). Full status: jtasks status --run r"
    );
    assert!(!line.contains('{'));
}

#[test]
fn a_run_without_tasks_says_so() {
    let conn = tasks(&[]);
    assert_eq!(
        finish_summary(&conn, "r", "completed").unwrap(),
        "jtasks run: run r completed (tasks: no tasks). Full status: jtasks status --run r"
    );
}
