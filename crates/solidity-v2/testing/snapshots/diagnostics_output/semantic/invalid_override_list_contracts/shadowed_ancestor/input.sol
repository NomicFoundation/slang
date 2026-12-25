// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B is A {
    function f() public virtual override {}
}

contract C is B {
    // 'B.f' hides 'A.f', so only 'B' is overridden.
    function f() public override(A, B) {}
}
