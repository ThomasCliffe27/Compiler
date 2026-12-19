# Grammar definitions for my language

Currently only basic arithmetic is defined for my language.

Every expression must be fully bracketed for now, for simplicity.
e.g. 1 + 2 \* 3 must be (1 + (2 \* 3))

The grammar is defined below in EBNF.

```EBNF
<digit> ::= '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9'

<number> ::= <digit> { <digit> }

<letter> ::= 'a' | 'b' | ... | 'z' | 'A' | 'B' | ... | 'Z'

<identifier> ::= <letter> { <letter> | <digit> | '_' }

<operator> ::= '+' | '-' | '*' | '/'

<datatype> ::= "u8"

<expression> ::= ( <number> | <identifier> ) |
                 '(' <expression> <operator> <expression> ')'

<declaration> ::= <datatype> <identifier> '=' <expression>

<assignment> ::=  <identifier> '=' <expression>

<statement> ::= <declaration> | <assignment> ';'

<program> ::= { <statement> } EOF
```
