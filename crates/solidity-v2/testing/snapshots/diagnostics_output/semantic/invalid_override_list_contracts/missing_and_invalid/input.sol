// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    function f() internal virtual returns (uint256);
}

abstract contract B {
    function f() internal virtual returns (uint256);
}

abstract contract C {}

abstract contract D is A, B, C {
    // Leaves out 'B', and 'C' declares no 'f'.
    function f() internal virtual override(A, C) returns (uint256);
}
