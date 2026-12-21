// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract Z {}

contract C is A {
    // 'Z' is not a base of 'C'.
    function f() public override(Z) {}
}
