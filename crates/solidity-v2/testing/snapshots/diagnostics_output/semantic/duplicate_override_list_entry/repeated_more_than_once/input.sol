// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    function f() internal virtual returns (uint256);
}

abstract contract B {
    function f() internal virtual returns (uint256);
}

abstract contract C is A, B {
    // Lists 'A' three times and 'B' twice.
    function f() internal virtual override(A, B, A, B, A) returns (uint256);
}
