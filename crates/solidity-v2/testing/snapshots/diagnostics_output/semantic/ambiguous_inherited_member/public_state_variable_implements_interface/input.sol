// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external returns (uint);
}

abstract contract A is I {
    // Has no 'override', which is an error before 0.8.8. Until then
    // 'C' does not treat it as an override of 'I.f'.
    uint public f;
}

abstract contract B is I {}

abstract contract C is A, B {}
