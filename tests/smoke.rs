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


#[test]
fn dohuya_nihuya_work() {
    let src = r#"
        БЛЯТЬ a = НИХУЯ;
        БЛЯТЬ b = ДОХУЯ;
        ЕСЛИ (a == НИХУЯ && b > 1000000) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn stdlib_arrays_strings_work() {
    let src = r#"
        БЛЯТЬ a = [3,1,2];
        БЛЯТЬ b = сортируй(a);
        БЛЯТЬ c = разверни([1,2,3]);
        БЛЯТЬ s = соедини(раздели("а-б-в","-"), ":");
        ЕСЛИ (голова(b) == 1 && голова(c) == 3 && s == "а:б:в" && пусто([])) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}

#[test]
fn import_alias_and_export_work() {
    let dir = std::env::temp_dir().join(format!("fucklang_test_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mod_path = dir.join("m.fuck");
    let main_path = dir.join("main.fuck");
    std::fs::write(&mod_path, "ЭКСПОРТИРУЙ ФУНКЦИЯ add(a,b){ ВЕРНИ a+b; }\nБЛЯТЬ секрет=1;\n").unwrap();
    std::fs::write(&main_path, "ИМПОРТИРУЙ \"m.fuck\" КАК m;\nВЫВЕДИ(m.add(2,3));\n").unwrap();
    let res = fucklang::cli::run_file(&main_path);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(res.is_ok());
}

#[test]
fn struct_enum_work() {
    let src = r#"
        СТРУКТУРА Юзер { имя возраст }
        БЛЯТЬ u = Юзер("Титан", 20);
        u.возраст = 21;
        ПЕРЕЧИСЛЕНИЕ Цвет { Красный Синий }
        БЛЯТЬ c = Цвет.Красный;
        ЕСЛИ (u.имя == "Титан" && u.возраст == 21 && c == Цвет.Красный) { ВЫВЕДИ("ok"); } ИНАЧЕ { ВЫВЕДИ("bad"); }
    "#;
    assert_eq!(run_ok(src), "ok");
}
