// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract Y {}

contract Z {}

contract C is A {
    // Neither 'Z' nor 'Y' is overridden.
    function f() public override(Z, A, Y) {}
}
