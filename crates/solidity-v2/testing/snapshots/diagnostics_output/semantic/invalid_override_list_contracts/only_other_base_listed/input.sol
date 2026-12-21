// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {}

contract C is A, B {
    // Lists 'B' instead of 'A'. One overridden base needs no list, so 'A' is
    // not missing.
    function f() public override(B) {}
}
