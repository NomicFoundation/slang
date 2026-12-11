---
"@nomicfoundation/slang": patch
---

Bug fix: introduce local variable declarations after their statement in Solidity `>= 0.5.0` so that references inside a variable's own initializer do not bind to the variable being declared.
