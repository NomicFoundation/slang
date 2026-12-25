// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

contract A is I {
    // Has no 'override', which is an error before 0.8.8. Until then
    // 'C' does not treat it as an override of 'I.f'.
    function f() public virtual {}
}

interface J is I {}

contract C is J, A {}
