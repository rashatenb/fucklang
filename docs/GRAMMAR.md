# FuckLang Grammar (MVP draft)

This is an initial, pragmatic grammar sketch for the current MVP implementation.
It will evolve as semantics are formalized.

## Lexical
- UTF-8 source.
- Whitespace ignored.
- Comments: `// ...`, `# ...`, `/* ... */`.
- Identifiers: Unicode alphabetic or `_`, followed by Unicode alphanumeric or `_`.
- Keywords are reserved (see README/spec).
- Literals: integers, floats, strings (`"..."` with escapes `\n \r \t \\ \" \0`), booleans `ЕБАТЬ`/`ХУЙ`, nil `НИХУЯ`.

## Program
```ebnf
program      = { statement } EOF ;
```

## Statements (MVP)
```ebnf
statement    = var_decl
             | const_decl
             | assign
             | delete_stmt
             | print_stmt
             | show_stmt
             | printf_stmt
             | ask_stmt
             | if_stmt
             | while_stmt
             | do_until_stmt
             | for_stmt
             | break_stmt
             | continue_stmt
             | func_decl
             | return_stmt
             | try_stmt
             | throw_stmt
             | panic_stmt
             | import_stmt
             | export_stmt
             | struct_decl
             | enum_decl
             | type_alias
             | block
             | expr_stmt ;

var_decl     = "БЛЯТЬ" IDENT "=" expr [ ";" ] ;
const_decl   = "КОНСТАНТА" IDENT "=" expr [ ";" ] ;
assign       = IDENT "=" expr [ ";" ] ;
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
import_stmt  = "ИМПОРТИРУЙ" IDENT [ ";" ] ;           # MVP placeholder
export_stmt  = "ЭКСПОРТИРУЙ" statement ;
struct_decl  = "СТРУКТУРА" IDENT "{" { IDENT [ "," | ";" ] } "}" ;
enum_decl    = "ПЕРЕЧИСЛЕНИЕ" IDENT "{" { IDENT [ "," | ";" ] } "}" ;
type_alias   = "ТИП" IDENT "=" IDENT [ ";" ] ;
block        = "{" { statement } "}" ;
expr_stmt    = expr [ ";" ] ;
```

## Expressions (precedence, low to high)
```ebnf
expr         = or ;
or           = and { "||" and } ;
and          = equality { "&&" equality } ;
equality     = cmp { ("==" | "!=") cmp } ;
cmp          = term { ("<" | "<=" | ">" | ">=") term } ;
term         = factor { ("+" | "-") factor } ;
factor       = unary { ("*" | "/" | "%") unary } ;
unary        = ("!" | "-") unary | call ;
call         = "ВЫЗОВИ" IDENT "(" [ expr { "," expr } ] ")" | primary ;
primary      = INT | FLOAT | STRING | "ЕБАТЬ" | "ХУЙ" | "НИХУЯ" | "ХУЙНЯ" | IDENT | "(" expr ")" ;
```

## Notes
- `ХУЙНЯ` is currently parsed as `НИХУЯ` literal in expression position and as an else-like branch marker in `ЕСЛИ`; this is a temporary MVP compromise and should be formalized.
- `ДЛЯ (x: iter)` currently iterates: integer `n` => `0..n`, string => chars.
- `ДОЕБИСЬ { ... } ПОКА (cond)` executes body, then repeats while `cond` is truthy.
- Function calls are also supported as identifier-call syntax may be added later; currently use `ВЫЗОВИ name(...)`.
