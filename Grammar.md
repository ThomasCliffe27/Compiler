# Grammar definitions for my language

Currently only basic arithmetic is defined for my language.

Every expression must be fully bracketed for now, for simplicity.
e.g. 1 + 2 \* 3 must be (1 + (2 \* 3))

The grammar is defined below in EBNF.

```EBNF
<digit> ::= '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9'

<number> ::= <digit> { <digit> }

<operator> ::= '+' | '-' | '*' | '/'

<expression> ::= <number> | '(' <expression> <operator> <expression> ')'

<statement> ::= <expression> ';'

<program> ::= { <statement> } EOF
```
