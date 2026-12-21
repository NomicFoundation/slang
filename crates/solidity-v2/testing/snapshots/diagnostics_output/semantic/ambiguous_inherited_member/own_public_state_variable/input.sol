// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    function f() external view virtual returns (uint);
}

abstract contract B {
    function f() external view virtual returns (uint);
}

contract C is A, B {
    uint public override(A, B) f;
}
