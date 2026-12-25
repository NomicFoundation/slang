// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract C is A {
    // Lists 'A' twice.
    function f() public override(A, A) {}
}
