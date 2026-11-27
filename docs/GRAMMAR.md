# FuckLang Grammar (current)

Pragmatic grammar sketch for the current implementation.

## Lexical
- UTF-8 source.
- Whitespace ignored.
- Comments: `// ...`, `# ...`, `/* ... */`.
- Identifiers: Unicode alphabetic or `_`, followed by Unicode alphanumeric or `_`.
- Keywords are reserved.
- Literals: integers, floats, strings (`"..."` escapes `\n \r \t \\ \" \0`), booleans `ЕБАТЬ`/`ХУЙ`, nil `НИХУЯ`/`ХУЙНЯ`, `ДОХУЯ` (big int constant).

## Statements
```ebnf
program      = { statement } EOF ;
statement    = var_decl | const_decl | assign_or_expr | delete_stmt
             | print_stmt | show_stmt | printf_stmt | ask_stmt
             | if_stmt | while_stmt | do_until_stmt | for_stmt
             | break_stmt | continue_stmt | func_decl | return_stmt
             | try_stmt | throw_stmt | panic_stmt
             | import_stmt | export_stmt | struct_decl | enum_decl | type_alias
             | block ;

var_decl     = "БЛЯТЬ" IDENT "=" expr [ ";" ] ;
const_decl   = "КОНСТАНТА" IDENT "=" expr [ ";" ] ;
delete_stmt  = "НАХУЙ" IDENT [ ";" ] ;
print_stmt   = "ВЫВЕДИ" "(" expr ")" [ ";" ] ;
show_stmt    = "ПОКАЖИ" "(" expr ")" [ ";" ] ;
printf_stmt  = "НАПЕЧАТАЙ" "(" expr { "," expr } ")" [ ";" ] ;
ask_stmt     = "СПРОСИ" "(" IDENT [ "," expr ] ")" [ ";" ] ;
if_stmt      = "ЕСЛИ" "(" expr ")" [ "ПОШЛО" ] block [ ("ИНАЧЕ" | "ХУЙНЯ") ( if_stmt | [ "ПОШЛО" ] block ) ] ;
while_stmt   = "ПОКА" "(" expr ")" block ;
do_until_stmt= "ДОЕБИСЬ" block "ПОКА" "(" expr ")" [ ";" ] ;
for_stmt     = "ДЛЯ" "(" IDENT ":" expr ")" block ;
break_stmt   = "ПРЕРВИ" [ ";" ] ;
continue_stmt= "ПРОДОЛЖАЙ" [ ";" ] ;
func_decl    = "ФУНКЦИЯ" IDENT "(" [ IDENT { "," IDENT } ] ")" block ;
return_stmt  = "ВЕРНИ" [ expr ] [ ";" ] ;
try_stmt     = "ПОПРОБУЙ" block ("ОШИБКА" | "ПОЙМАЛ") [ "(" IDENT ")" ] block ;
throw_stmt   = "ПРОВАЛ" expr [ ";" ] ;
panic_stmt   = ("ПАНИКА" | "ПИЗДЕЦ") "(" expr ")" [ ";" ] ;
import_stmt  = "ИМПОРТИРУЙ" (STRING | IDENT) [ "КАК" IDENT ] [ ";" ] ;
export_stmt  = "ЭКСПОРТИРУЙ" statement ;
struct_decl  = "СТРУКТУРА" IDENT "{" { IDENT [ "," | ";" ] } "}" ;
enum_decl    = "ПЕРЕЧИСЛЕНИЕ" IDENT "{" { IDENT [ "," | ";" ] } "}" ;
type_alias   = "ТИП" IDENT "=" IDENT [ ";" ] ;
block        = "{" { statement } "}" ;
assign_or_expr = expr [ "=" expr ] [ ";" ] ;
```

## Expressions
```ebnf
expr         = or ;
or           = and { "||" and } ;
and          = equality { "&&" equality } ;
equality     = cmp { ("==" | "!=") cmp } ;
cmp          = term { ("<" | "<=" | ">" | ">=") term } ;
term         = factor { ("+" | "-") factor } ;
factor       = unary { ("*" | "/" | "%") unary } ;
unary        = ("!" | "-") unary | call ;
call         = "ВЫЗОВИ" IDENT "(" [ expr { "," expr } ] ")" | postfix ;
postfix      = primary { "(" [ args ] ")" | "[" expr "]" | "." IDENT } ;
primary      = INT | FLOAT | STRING | "ЕБАТЬ" | "ХУЙ" | "НИХУЯ" | "ХУЙНЯ" | "ДОХУЯ"
             | IDENT | "АРГУМЕНТЫ" | "(" expr ")" | "[" [ expr { "," expr } ] "]" ;
```

## Notes
- `ДЛЯ (x: iter)` iterates: int `n` => `0..n`, string => chars, array => elements.
- `ДОЕБИСЬ { ... } ПОКА (cond)` executes body, then repeats while `cond` is truthy.
- `ИМПОРТИРУЙ "mod" КАК m` imports as module object; without `КАК` exports are injected into current scope.
- `ДОХУЯ` is a big numeric constant (`i64::MAX`), `НИХУЯ` is nil.
- Errors are intentionally rude and may include `пиздец ты еблан блять`.
