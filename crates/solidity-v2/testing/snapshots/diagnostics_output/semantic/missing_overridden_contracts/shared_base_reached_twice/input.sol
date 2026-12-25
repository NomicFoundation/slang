// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B is A {}

contract C is A {}

contract D is B, C {
    // 'A.f' is reached through both bases, but it is one definition.
    function f() public override {}
}
