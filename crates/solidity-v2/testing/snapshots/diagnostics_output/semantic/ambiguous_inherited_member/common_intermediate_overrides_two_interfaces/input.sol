// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

interface J {
    function f() external;
}

abstract contract IJ is I, J {
    function f() external virtual override(I, J);
}

abstract contract A is IJ {
    function f() external virtual override {}
}

abstract contract B is IJ {}

contract C is A, B {}
