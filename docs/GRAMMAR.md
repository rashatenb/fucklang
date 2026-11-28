# FuckLang Grammar (current)

Pragmatic grammar sketch for the current implementation.

## Lexical
- UTF-8 source.
- Whitespace ignored.
- Comments: `// ...`, `# ...`, `/* ... */`.
- Identifiers: Unicode alphabetic or `_`, followed by Unicode alphanumeric or `_`.
- Keywords are reserved.
- Literals: integers, floats, strings (`"..."` escapes `\n \r \t \\ \" \0`), booleans `ЕБАТЬ`/`ХУЙ`/`ЗАЕБИСЬ`/`ПИЗДАТО`/`ОХУЕННО`/`СУКА`/`ГОВНО`/`НА`, nil `НИХУЯ`/`ХУЙНЯ`/`ПОХУЙ`, `ДОХУЯ` (big int constant, `i64::MAX`).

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
delete_stmt  = ("НАХУЙ" | "ОТЁБАТЬ") IDENT [ ";" ] ;
print_stmt   = "ВЫВЕДИ" "(" expr ")" [ ";" ] ;
show_stmt    = "ПОКАЖИ" "(" expr ")" [ ";" ] ;
printf_stmt  = "НАПЕЧАТАЙ" "(" expr { "," expr } ")" [ ";" ] ;
ask_stmt     = "СПРОСИ" "(" IDENT [ "," expr ] ")" [ ";" ] ;
if_stmt      = "ЕСЛИ" "(" expr ")" [ "ПОШЛО" ] block [ ("ИНАЧЕ" | "ХУЙНЯ") ( if_stmt | [ "ПОШЛО" ] block ) ] ;
while_stmt   = "ПОКА" "(" expr ")" block ;
do_until_stmt= "ДОЕБИСЬ" block "ПОКА" "(" expr ")" [ ";" ] ;
for_stmt     = "ДЛЯ" "(" IDENT ":" expr ")" block ;
break_stmt   = ("ПРЕРВИ" | "ЗАЕБАЛО") [ ";" ] ;
continue_stmt= "ПРОДОЛЖАЙ" [ ";" ] ;
func_decl    = [ "АСИНХРОННО" ] ("ФУНКЦИЯ" | "МАКРОС") IDENT "(" [ IDENT { "," IDENT } ] ")" block ;
return_stmt  = "ВЕРНИ" [ expr ] [ ";" ] ;
try_stmt     = "ПОПРОБУЙ" block ("ОШИБКА" | "ПОЙМАЛ") [ "(" IDENT ")" ] block ;
throw_stmt   = ("ПРОВАЛ" | "БЛЯДСТВО") expr [ ";" ] ;
panic_stmt   = ("ПАНИКА" | "ПИЗДЕЦ" | "ЁБНУТЬ" | "ЕБАНЁШЬСЯ") "(" expr ")" [ ";" ] ;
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
unary        = ("!" | "-") unary | await ;
await        = "ЖДИ" unary | call ;
call         = "ВЫЗОВИ" IDENT { "." IDENT } "(" [ expr { "," expr } ] ")" | postfix ;
postfix      = primary { "(" [ args ] ")" | "[" expr "]" | "." IDENT } ;
primary      = INT | FLOAT | STRING | BOOL_LIT | NIL_LIT | "ДОХУЯ"
             | IDENT | "АРГУМЕНТЫ" | "(" expr ")" | "[" [ expr { "," expr } ] "]" ;
```

## Notes
- `ДЛЯ (x: iter)` iterates: int `n` => `0..n`, string => chars, array => elements.
- `ДОЕБИСЬ { ... } ПОКА (cond)` executes body, then repeats while `cond` is truthy.
- Blocks `{}` create a new scope. `ДЛЯ` iterator is scoped to the loop.
- `ИМПОРТИРУЙ "mod" КАК m` imports as module object; without `КАК` exports are injected into current scope.
- `МАКРОС` is call-by-name: parameter identifiers in the macro body are substituted with argument AST nodes, and the expanded body executes in the caller scope. No hygiene.
- `АСИНХРОННО ФУНКЦИЯ` returns a `фьючерс` (eager/sync execution). `ЖДИ` unwraps a future; on non-future it returns value as-is.
- Integer arithmetic is checked; overflow produces a runtime error.
- Errors are intentionally rude and may include `пиздец ты еблан блять`.
