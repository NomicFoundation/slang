// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {
    function f() public virtual {}
}

contract C is A, B {
    // Overrides 'A.f' and 'B.f' without listing them.
    function f() public override {}
}
