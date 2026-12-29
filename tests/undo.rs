use rewind::{Store, session};

fn play(script: &str) -> String {
    let mut output = Vec::new();
    session(script.as_bytes(), &mut output, &mut Store::default()).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn brings_back_the_old_value() {
    let answers = play("SET theme dark\nSET theme light\nUNDO\nGET theme");
    assert_eq!(answers, "OK\nOK\nOK\ndark\n");
}

#[test]
fn removes_a_new_key() {
    let answers = play("SET theme dark\nUNDO\nGET theme");
    assert_eq!(answers, "OK\nOK\n(nothing)\n");
}
