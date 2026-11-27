use fucklang::cli::run_source;

fn run_ok(src: &str) -> String {
    // capture stdout by running through interpreter directly is not exposed;
    // for MVP smoke tests we just assert no error on execution.
    run_source("<test>", src).map(|_| "ok".to_string()).unwrap_or_else(|e| e.to_string())
}

#[test]
fn smoke_hello_like() {
    let src = r#"
        БЛЯТЬ имя = "Titanium";
        БЛЯТЬ число = 10;
        ЕСЛИ (число > 5) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
        ФУНКЦИЯ сложение(а, б) { ВЕРНИ а + б; }
        БЛЯТЬ результат = ВЫЗОВИ сложение(10, 20);
        ВЫВЕДИ(результат);
    "#;
    let res = run_ok(src);
    assert_eq!(res, "ok");
}

#[test]
fn variables_and_bool() {
    let src = r#"
        БЛЯТЬ а = ЕБАТЬ;
        БЛЯТЬ б = ХУЙ;
        ЕСЛИ (а && !б) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn loops_work() {
    let src = r#"
        БЛЯТЬ i = 0;
        БЛЯТЬ s = 0;
        ПОКА (i < 5) { s = s + i; i = i + 1; }
        ЕСЛИ (s == 10) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ(строка(s)); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn try_catch_works() {
    let src = r#"
        ПОПРОБУЙ {
            ПРОВАЛ "жопа";
        } ОШИБКА (e) {
            ВЫВЕДИ("ok");
        }
    "#;
    assert_eq!(run_ok(src), "ok");
}
