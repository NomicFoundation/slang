// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B is A {
    function f() public virtual override {}
}

contract X is A {}

contract C is B, X {
    // 'B.f' through 'B', and 'A.f' through 'X'.
    function f() public override(A, B) {}
}
